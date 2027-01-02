//! Validation pipeline: file and project validation.

use std::collections::{HashMap, HashSet};
use std::path::Path;
#[cfg(feature = "filesystem")]
use std::path::PathBuf;
#[cfg(feature = "filesystem")]
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[cfg(feature = "filesystem")]
use rayon::iter::ParallelBridge;
#[cfg(feature = "filesystem")]
use rayon::prelude::*;
use rust_i18n::t;

use crate::config::LintConfig;
use crate::diagnostics::Diagnostic;
#[cfg(feature = "filesystem")]
use crate::diagnostics::{ConfigError, CoreError, LintResult, ValidationError, ValidationOutcome};
use crate::file_types::FileType;
#[cfg(feature = "filesystem")]
use crate::file_utils;
use crate::parsers::frontmatter::normalize_line_endings;
use crate::registry::ValidatorRegistry;
#[cfg(feature = "filesystem")]
use crate::rules::project_level::run_project_level_checks;
#[cfg(feature = "filesystem")]
use crate::schemas;

#[cfg(feature = "filesystem")]
fn panic_payload_message(err: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = err.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = err.downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown panic".to_string()
    }
}

/// Result of validating a project, including diagnostics and metadata.
///
/// All fields are public. Use [`ValidationResult::new`] for convenient construction when only
/// `diagnostics` and `files_checked` are known; struct literal construction is also supported.
/// Note: adding a new public field in the future would be a breaking change for struct literals
/// and exhaustive destructuring patterns. For forward-compatible code, prefer
/// [`ValidationResult::new`] and use `..` in destructure patterns.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// Diagnostics found during validation.
    pub diagnostics: Vec<Diagnostic>,
    /// Number of files that were checked (excludes Unknown file types).
    pub files_checked: usize,
    /// Wall-clock time spent in validation, in milliseconds.
    pub validation_time_ms: Option<u64>,
    /// Number of validator instances registered in the registry (not the count of validators executed).
    /// The field name uses "factories" for backward compatibility; since v0.12.2 this counts
    /// pre-built cached instances rather than factory invocations.
    pub validator_factories_registered: usize,
}

impl ValidationResult {
    /// Create a new `ValidationResult` with the given diagnostics and file count.
    ///
    /// Metadata fields (`validation_time_ms`, `validator_factories_registered`) default to
    /// `None` / `0` and can be set with the builder-style helpers.
    pub fn new(diagnostics: Vec<Diagnostic>, files_checked: usize) -> Self {
        Self {
            diagnostics,
            files_checked,
            validation_time_ms: None,
            validator_factories_registered: 0,
        }
    }

    /// Set the wall-clock validation time (builder pattern).
    pub fn with_timing(mut self, ms: u64) -> Self {
        self.validation_time_ms = Some(ms);
        self
    }

    /// Set the total number of validator factories registered (builder pattern).
    pub fn with_validator_factories_registered(mut self, count: usize) -> Self {
        self.validator_factories_registered = count;
        self
    }
}

/// Pre-compiled file inclusion/exclusion patterns for efficient matching.
///
/// Used internally by `validate_project_with_registry` to avoid re-compiling
/// glob patterns for every file during parallel validation.
#[derive(Default)]
pub(crate) struct CompiledFilesConfig {
    include_as_memory: Vec<glob::Pattern>,
    include_as_generic: Vec<glob::Pattern>,
    exclude: Vec<glob::Pattern>,
}

impl CompiledFilesConfig {
    fn is_empty(&self) -> bool {
        self.include_as_memory.is_empty()
            && self.include_as_generic.is_empty()
            && self.exclude.is_empty()
    }
}

/// Compile glob patterns, collecting any invalid patterns as [`Diagnostic`] warnings
/// instead of printing to stderr.
///
/// Returns the successfully compiled patterns alongside diagnostics for any
/// patterns that failed to compile. Invalid patterns are excluded from the
/// compiled output and reported as Diagnostic warnings instead.
///
/// `config_file` is the path used in the diagnostic `file` field - callers should
/// pass an absolute path (e.g. `root_dir.join(".agnix.toml")`) so that diagnostics
/// are consistent with other config-level diagnostics in the pipeline.
#[cfg(feature = "filesystem")]
fn compile_patterns_with_diagnostics(
    patterns: &[String],
    config_file: &Path,
) -> (Vec<glob::Pattern>, Vec<Diagnostic>) {
    let mut compiled = Vec::with_capacity(patterns.len());
    let mut diagnostics = Vec::new();
    for p in patterns {
        let normalized = p.replace('\\', "/");
        match glob::Pattern::new(&normalized) {
            Ok(pat) => compiled.push(pat),
            Err(e) => {
                diagnostics.push(
                    Diagnostic::warning(
                        config_file.to_path_buf(),
                        1,
                        0,
                        "config::glob",
                        t!(
                            "rules.invalid_glob_pattern",
                            pattern = p,
                            error = e.to_string()
                        ),
                    )
                    .with_suggestion(t!("rules.invalid_glob_pattern_suggestion")),
                );
            }
        }
    }
    (compiled, diagnostics)
}

/// Compile glob patterns leniently, discarding diagnostics for invalid patterns.
///
/// Used in code paths where diagnostics cannot be surfaced (e.g. the public
/// [`resolve_file_type`] API, which must not change its return type). Invalid
/// patterns are silently skipped.
fn compile_patterns_lenient(patterns: &[String]) -> Vec<glob::Pattern> {
    patterns
        .iter()
        .filter_map(|p| {
            let normalized = p.replace('\\', "/");
            glob::Pattern::new(&normalized).ok()
        })
        .collect()
}

fn compile_files_config(files: &crate::config::FilesConfig) -> CompiledFilesConfig {
    CompiledFilesConfig {
        include_as_memory: compile_patterns_lenient(&files.include_as_memory),
        include_as_generic: compile_patterns_lenient(&files.include_as_generic),
        exclude: compile_patterns_lenient(&files.exclude),
    }
}

#[derive(Default)]
pub(crate) struct InlineSuppressions {
    unknown: Vec<(usize, String)>,
    file_all: bool,
    file_rules: HashSet<String>,
    line_all: HashSet<usize>,
    line_rules: HashMap<usize, HashSet<String>>,
}

impl InlineSuppressions {
    /// The markers in `content`, or none when the configuration ignores them.
    pub(crate) fn of(content: &str, path: &Path, config: &LintConfig) -> Self {
        if config.ignore_inline_suppressions() {
            return Self::default();
        }
        collect_inline_suppressions(content, path)
    }

    /// Whether a marker suppresses `rule` on `line`.
    pub(crate) fn cover(&self, rule: &str, line: usize) -> bool {
        self.file_all
            || self.file_rules.contains(rule)
            || self.line_all.contains(&line)
            || self
                .line_rules
                .get(&line)
                .is_some_and(|rules| rules.contains(rule))
    }
}

fn parse_suppression_rules(payload: &str) -> Vec<String> {
    payload
        .trim()
        .trim_start_matches(':')
        .trim()
        .trim_end_matches("-->")
        .trim_end_matches("*/")
        .trim()
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn marker_payload<'a>(line: &'a str, marker: &str, prefixes: &[&str]) -> Option<&'a str> {
    let mut remaining = line;
    while let Some((index, prefix)) = prefixes
        .iter()
        .filter_map(|prefix| remaining.find(prefix).map(|index| (index, *prefix)))
        .min_by_key(|(index, _)| *index)
    {
        let after = &remaining[index + prefix.len()..];
        let closing = match prefix {
            "<!--" => Some("-->"),
            "/*" => Some("*/"),
            _ => None,
        };
        let end = closing.and_then(|closing| after.find(closing));
        let comment = end.map_or(after, |end| &after[..end]).trim_start();
        if let Some(payload) = comment.strip_prefix(marker)
            && (payload.is_empty() || payload.starts_with(|c: char| c.is_whitespace() || c == ':'))
        {
            return Some(payload);
        }
        match (closing, end) {
            (Some(closing), Some(end)) => remaining = &after[end + closing.len()..],
            _ => break,
        }
    }
    None
}

fn mask_string_literals(
    content: &str,
    prefixes: &[&str],
    triple_quotes: bool,
    literal_single_quotes: bool,
) -> String {
    let bytes = content.as_bytes();
    let mut masked = bytes.to_vec();
    let mut index = 0;
    let mut quote: Option<(u8, usize)> = None;
    let mask = |byte: &mut u8| {
        if *byte != b'\n' && *byte != b'\r' {
            *byte = b' ';
        }
    };
    while index < bytes.len() {
        if let Some((delimiter, length)) = quote {
            if (delimiter != b'\'' || !literal_single_quotes) && bytes[index] == b'\\' {
                mask(&mut masked[index]);
                index += 1;
                if index < bytes.len() {
                    mask(&mut masked[index]);
                    index += 1;
                }
                continue;
            }
            if bytes[index..].starts_with(&[delimiter; 3][..length]) {
                for byte in &mut masked[index..index + length] {
                    mask(byte);
                }
                index += length;
                if length == 3 {
                    while index < bytes.len() && bytes[index] == delimiter {
                        mask(&mut masked[index]);
                        index += 1;
                    }
                }
                quote = None;
            } else {
                mask(&mut masked[index]);
                index += 1;
            }
            continue;
        }
        if let Some(prefix) = prefixes
            .iter()
            .find(|prefix| bytes[index..].starts_with(prefix.as_bytes()))
        {
            if *prefix == "/*" {
                index = content[index + 2..]
                    .find("*/")
                    .map_or(bytes.len(), |end| index + 2 + end + 2);
            } else {
                index = content[index..]
                    .find('\n')
                    .map_or(bytes.len(), |end| index + end + 1);
            }
            continue;
        }
        if matches!(bytes[index], b'\'' | b'"' | b'`') {
            let delimiter = bytes[index];
            let length = if triple_quotes && bytes[index..].starts_with(&[delimiter; 3]) {
                3
            } else {
                1
            };
            quote = Some((delimiter, length));
            for byte in &mut masked[index..index + length] {
                mask(byte);
            }
            index += length;
        } else {
            index += 1;
        }
    }
    String::from_utf8(masked).expect("masked strings preserve UTF-8 boundaries")
}

fn mask_yaml_scalar_blocks(content: String) -> String {
    let mut masked = content.as_bytes().to_vec();
    let mut block_indent = None;
    let mut offset = 0;
    for line in content.split_inclusive('\n') {
        let indent = line.bytes().take_while(|byte| *byte == b' ').count();
        let trimmed = line.trim();
        if let Some(parent_indent) = block_indent {
            if trimmed.is_empty() || indent > parent_indent {
                for byte in &mut masked[offset..offset + line.len()] {
                    if *byte != b'\n' && *byte != b'\r' {
                        *byte = b' ';
                    }
                }
                offset += line.len();
                continue;
            }
            block_indent = None;
        }
        let value = trimmed.split('#').next().unwrap_or(trimmed).trim_end();
        let indicator = value
            .rsplit_once(':')
            .map(|(_, value)| value.trim())
            .or_else(|| value.strip_prefix('-').map(str::trim))
            .unwrap_or(value);
        if indicator.starts_with(['|', '>'])
            && indicator[1..]
                .chars()
                .all(|c| matches!(c, '+' | '-' | '1'..='9'))
        {
            block_indent = Some(indent);
        }
        offset += line.len();
    }
    String::from_utf8(masked).expect("masked YAML preserves UTF-8 boundaries")
}

fn add_line_suppression(suppressions: &mut InlineSuppressions, line_no: usize, rules: Vec<String>) {
    if rules.is_empty() {
        suppressions.line_all.insert(line_no);
    } else {
        suppressions
            .line_rules
            .entry(line_no)
            .or_default()
            .extend(rules);
    }
}

fn collect_inline_suppressions(content: &str, path: &Path) -> InlineSuppressions {
    let mut suppressions = InlineSuppressions::default();
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let markdown = matches!(extension.as_str(), "md" | "mdc" | "markdown")
        || matches!(
            filename.as_str(),
            ".cursorrules" | ".clinerules" | ".windsurfrules"
        );
    let prefixes: &[&str] = if markdown {
        &["<!--"]
    } else {
        match extension.as_str() {
            "md" | "mdc" | "markdown" | "html" | "xml" => &["<!--"],
            "json" => &[],
            "toml" | "yaml" | "yml" | "py" | "sh" => &["#"],
            _ => &["//", "/*"],
        }
    };
    if prefixes.is_empty() || !content.contains("agnix") {
        return suppressions;
    }
    let masked = if markdown {
        let mut masked = crate::parsers::markdown::mask_code_spans(content).into_bytes();
        let parts = crate::parsers::frontmatter::split_frontmatter(content);
        if parts.has_frontmatter && parts.has_closing {
            for byte in &mut masked[..parts.body_start] {
                if *byte != b'\n' && *byte != b'\r' {
                    *byte = b' ';
                }
            }
        }
        String::from_utf8(masked).expect("masked Markdown preserves UTF-8 boundaries")
    } else {
        let masked = mask_string_literals(
            content,
            prefixes,
            matches!(extension.as_str(), "toml" | "py"),
            matches!(extension.as_str(), "toml" | "yaml" | "yml"),
        );
        if matches!(extension.as_str(), "yaml" | "yml") {
            mask_yaml_scalar_blocks(masked)
        } else {
            masked
        }
    };
    for (idx, line) in masked.lines().enumerate() {
        let line_no = idx + 1;
        for (marker, target) in [
            ("agnix-disable-next-line", Some(line_no + 1)),
            ("agnix: noqa", Some(line_no)),
            ("agnix-disable", None),
        ] {
            let Some(payload) = marker_payload(line, marker, prefixes) else {
                continue;
            };
            let rules = parse_suppression_rules(payload);
            static KNOWN: std::sync::LazyLock<HashSet<&'static str>> =
                std::sync::LazyLock::new(|| {
                    agnix_rules::RULES_DATA.iter().map(|(id, _)| *id).collect()
                });
            for rule in &rules {
                if !KNOWN.contains(rule.as_str()) {
                    suppressions.unknown.push((line_no, rule.clone()));
                }
            }
            if let Some(target) = target {
                add_line_suppression(&mut suppressions, target, rules);
            } else if rules.is_empty() {
                suppressions.file_all = true;
            } else {
                suppressions.file_rules.extend(rules);
            }
        }
    }
    suppressions
}

fn apply_severity_overrides(diagnostics: &mut [Diagnostic], config: &LintConfig) {
    for diag in diagnostics {
        if let Some(level) = config.severity_override(&diag.rule) {
            diag.level = level;
        }
    }
}

fn apply_diagnostic_config(
    mut diagnostics: Vec<Diagnostic>,
    content: &str,
    config: &LintConfig,
    path: &Path,
    registry: &ValidatorRegistry,
    file_type: FileType,
) -> Vec<Diagnostic> {
    let suppressions = InlineSuppressions::of(content, path, config);
    if registry.builtin_checks
        && !suppressions.unknown.is_empty()
        && config.for_path(path).is_rule_enabled("XP-011")
    {
        // Custom validators can declare rules outside the built-in catalog.
        let declared: HashSet<_> = registry
            .validators_for(file_type)
            .iter()
            .flat_map(|v| v.metadata().rule_ids.iter().copied())
            .collect();
        let emitted: HashSet<_> = diagnostics.iter().map(|d| d.rule.clone()).collect();
        for (line, id) in &suppressions.unknown {
            if declared.contains(id.as_str()) || emitted.contains(id) {
                continue;
            }
            let diagnostic =
                if let Some((version, replacements)) = crate::config::removed_rule_info(id) {
                    let message = if replacements.is_empty() {
                        t!(
                            "rules.xp_011.removed",
                            rule = id.as_str(),
                            version = version
                        )
                    } else {
                        t!(
                            "rules.xp_011.replaced",
                            rule = id.as_str(),
                            version = version,
                            replacements = replacements.join(", ")
                        )
                    };
                    Diagnostic::warning(path.to_owned(), *line, 1, "XP-011", message)
                        .with_suggestion(t!("rules.xp_011.suggestion", rule = id.as_str()))
                } else {
                    Diagnostic::warning(
                        path.to_owned(),
                        *line,
                        1,
                        "XP-011",
                        t!("rules.xp_011.message", rule = id.as_str()),
                    )
                };
            diagnostics.push(diagnostic);
        }
    }
    apply_severity_overrides(&mut diagnostics, config);
    diagnostics.retain(|diag| !suppressions.cover(&diag.rule, diag.line));
    diagnostics
}

/// Compile `[files]` config patterns, surfacing invalid patterns as diagnostics.
///
/// Used by [`validate_project_with_registry`] where diagnostics can be
/// propagated to the caller. Returns both the compiled config and any
/// diagnostics for malformed glob patterns.
///
/// `config_file` is forwarded to [`compile_patterns_with_diagnostics`] for the
/// diagnostic `file` field.
#[cfg(feature = "filesystem")]
fn compile_files_config_with_diagnostics(
    files: &crate::config::FilesConfig,
    config_file: &Path,
) -> (CompiledFilesConfig, Vec<Diagnostic>) {
    let mut all_diagnostics = Vec::new();

    let (include_as_memory, diags) =
        compile_patterns_with_diagnostics(&files.include_as_memory, config_file);
    all_diagnostics.extend(diags);

    let (include_as_generic, diags) =
        compile_patterns_with_diagnostics(&files.include_as_generic, config_file);
    all_diagnostics.extend(diags);

    let (exclude, diags) = compile_patterns_with_diagnostics(&files.exclude, config_file);
    all_diagnostics.extend(diags);

    (
        CompiledFilesConfig {
            include_as_memory,
            include_as_generic,
            exclude,
        },
        all_diagnostics,
    )
}

/// Match options for file inclusion/exclusion glob patterns.
///
/// `require_literal_separator` is `true` so that `*` only matches within a
/// single path component. Users must use `**` for recursive matching (e.g.
/// `dir/**/*.md` instead of `dir/*.md` to match nested files).
pub(crate) const FILES_MATCH_OPTIONS: glob::MatchOptions = glob::MatchOptions {
    case_sensitive: true,
    require_literal_separator: true,
    require_literal_leading_dot: false,
};

/// Built-in detection for a real file: [`detect_file_type`](crate::detect_file_type) (path-only, with
/// generic folder names read below the project root) plus the sibling-file
/// refinement of `file_types::refine_file_type` (for
/// example a Gemini CLI extension's `hooks/hooks.json` next to
/// `gemini-extension.json`). Not used for `[files]` override results.
fn detect_with_siblings(path: &Path, config: &LintConfig, project_root: Option<&Path>) -> FileType {
    let detected = crate::file_types::refine_file_type(
        path,
        config.detect_file_type(path),
        config.fs().as_ref(),
    );
    let detected = crate::file_types::native::refine(path, detected, config, project_root);
    // A skill reference can have an otherwise excluded name (README.md).
    if detected == FileType::Unknown
        && crate::rules::imports::is_bundled_markdown(path, config.fs().as_ref())
    {
        return FileType::GenericMarkdown;
    }
    // REVIEW.md is review instructions only where a reviewer reads it: any
    // REVIEW.md where Claude Code is in use, the root one where only Kiro is.
    // Elsewhere it stays an ordinary Markdown file.
    if crate::file_types::is_review_md_candidate(path, detected)
        && crate::rules::review_md::is_review_instructions(path, config, project_root)
    {
        return FileType::ReviewMd;
    }
    detected
}

fn resolve_with_compiled(
    path: &Path,
    root_dir: Option<&Path>,
    compiled: &CompiledFilesConfig,
    config: &LintConfig,
) -> FileType {
    configured_type(path, root_dir, compiled, config)
        .unwrap_or_else(|| detect_with_siblings(path, config, root_dir))
}

fn configured_type(
    path: &Path,
    root_dir: Option<&Path>,
    compiled: &CompiledFilesConfig,
    config: &LintConfig,
) -> Option<FileType> {
    if compiled.is_empty() {
        return None;
    }

    let rel_path = if let Some(root) = config.pattern_root().or(root_dir) {
        normalize_rel_path(path, root)
    } else {
        // No root_dir: use filename only
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string()
    };

    // Priority: exclude > include_as_memory > include_as_generic > detect
    for pattern in &compiled.exclude {
        if pattern.matches_with(&rel_path, FILES_MATCH_OPTIONS) {
            return Some(FileType::Unknown);
        }
    }
    for pattern in &compiled.include_as_memory {
        if pattern.matches_with(&rel_path, FILES_MATCH_OPTIONS) {
            return Some(FileType::ClaudeMd);
        }
    }
    for pattern in &compiled.include_as_generic {
        if pattern.matches_with(&rel_path, FILES_MATCH_OPTIONS) {
            return Some(FileType::GenericMarkdown);
        }
    }

    None
}

/// Resolve file type with config-based overrides.
///
/// Applies `[files]` config patterns on top of [`detect_file_type`](crate::detect_file_type):
/// - `files.exclude` patterns map to [`FileType::Unknown`] (skip validation)
/// - `files.include_as_memory` patterns map to [`FileType::ClaudeMd`]
/// - `files.include_as_generic` patterns map to [`FileType::GenericMarkdown`]
/// - Otherwise falls through to [`detect_file_type`](crate::detect_file_type)
///
/// Priority: exclude > include_as_memory > include_as_generic > built-in detection.
///
/// When no `[files]` patterns are configured, this is
/// `detect_file_type(path)` plus the sibling-file refinement (through
/// `config.fs()`) that tells layouts such as a Gemini CLI extension's
/// `hooks/hooks.json` apart from Claude Code plugin hooks.
pub fn resolve_file_type(path: &Path, config: &LintConfig) -> FileType {
    let files = config.files_config();
    if files.include_as_memory.is_empty()
        && files.include_as_generic.is_empty()
        && files.exclude.is_empty()
    {
        return detect_with_siblings(path, config, config.root_dir().map(|root| root.as_path()));
    }

    // Compile patterns on-demand for single-file validation. Invalid patterns
    // are silently skipped (no diagnostics) because this public API returns only
    // a FileType. Use validate_project() for diagnostic surfacing, or
    // LintConfigBuilder::build() / LintConfig::validate() at config load time
    // for strict validation.
    let compiled = compile_files_config(files);
    resolve_with_compiled(
        path,
        config.root_dir().map(|p| p.as_path()),
        &compiled,
        config,
    )
}

/// Validate a single file.
///
/// Returns [`ValidationOutcome::Success`] with diagnostics when validation runs,
/// [`ValidationOutcome::IoError`] when the file cannot be read, or
/// [`ValidationOutcome::Skipped`] when the file type is unknown.
///
/// The `Err` path is reserved for config-level errors only (e.g. those that
/// occur during `LintConfig` construction).
///
/// Note: This function creates a new [`ValidatorRegistry`] on every call. For
/// bulk validation of multiple files, use
/// [`validate_file_with_registry()`] with a pre-built shared registry for
/// significantly better performance. Unlike [`validate_file_with_registry()`],
/// this function applies `config.rules().disabled_validators` to the
/// freshly-created registry at construction time.
#[cfg(feature = "filesystem")]
pub fn validate_file(path: &Path, config: &LintConfig) -> LintResult<ValidationOutcome> {
    let mut registry = ValidatorRegistry::with_defaults();
    for name in &config.rules().disabled_validators {
        registry.disable_validator_owned(name);
    }
    validate_file_with_registry(path, config, &registry)
}

/// Validate a single file with a custom validator registry.
///
/// Returns [`ValidationOutcome::Success`] with diagnostics when validation runs,
/// [`ValidationOutcome::IoError`] when the file cannot be read, or
/// [`ValidationOutcome::Skipped`] when the file type is unknown.
///
/// The `Err` path is reserved for config-level errors only.
///
/// `config.rules().disabled_validators` is applied at runtime, so callers
/// may share a single `ValidatorRegistry` across configs that differ only
/// in their disabled-validator sets (e.g. the LSP path). This is consistent
/// with [`validate_content()`].
#[cfg(feature = "filesystem")]
pub fn validate_file_with_registry(
    path: &Path,
    config: &LintConfig,
    registry: &ValidatorRegistry,
) -> LintResult<ValidationOutcome> {
    let run = config
        .skill_version_cache()
        .is_none()
        .then(|| config.for_validation_run());
    let config = run.as_ref().unwrap_or(config);
    let file_type = resolve_file_type(path, config);
    validate_file_with_type(path, file_type, config, registry)
}

/// Validate a single file with a pre-resolved [`FileType`].
///
/// This avoids re-compiling `[files]` glob patterns when the file type has
/// already been determined (e.g. in `validate_project_with_registry` where
/// patterns are pre-compiled for the entire walk).
#[cfg(feature = "filesystem")]
fn validate_file_with_type(
    path: &Path,
    file_type: FileType,
    config: &LintConfig,
    registry: &ValidatorRegistry,
) -> LintResult<ValidationOutcome> {
    if file_type == FileType::Unknown {
        return Ok(ValidationOutcome::Skipped);
    }

    let raw_content = match file_utils::safe_read_file(path) {
        Ok(content) => content,
        Err(CoreError::File(file_error)) => {
            return Ok(ValidationOutcome::IoError(file_error));
        }
        Err(other) => return Err(other),
    };
    let content = normalize_line_endings(&raw_content);

    Ok(ValidationOutcome::Success(validate_resolved(
        path, &content, file_type, config, registry,
    )))
}

/// Validate in-memory content for a given path.
///
/// This function performs no filesystem I/O -- the content is provided directly.
/// File type is resolved from the path using [`resolve_file_type`], then all
/// matching validators are run against the content.
///
/// Returns an empty `Vec` if the file type is unknown.
pub fn validate_content(
    path: &Path,
    content: &str,
    config: &LintConfig,
    registry: &ValidatorRegistry,
) -> Vec<Diagnostic> {
    let mut document_config = config.clone();
    document_config.set_fs(std::sync::Arc::new(crate::fs::DocumentFileSystem {
        base: std::sync::Arc::clone(config.fs()),
        path: path.to_path_buf(),
        content: content.to_owned(),
    }));
    let document_config = document_config.for_validation_run();
    let config = &document_config;
    let mut file_type = resolve_file_type(path, config);
    if matches!(file_type, FileType::Unknown | FileType::Plugin) {
        let rel = config
            .root_dir()
            .map(|root| normalize_rel_path(path, root))
            .unwrap_or_else(|| {
                path.file_name()
                    .and_then(|p| p.to_str())
                    .unwrap_or("")
                    .to_string()
            });
        let excluded = config
            .files_config()
            .exclude
            .iter()
            .filter_map(|pattern| glob::Pattern::new(pattern).ok())
            .any(|pattern| pattern.matches_with(&rel, FILES_MATCH_OPTIONS));
        if !excluded {
            file_type = crate::file_types::native::refine_content(path, content, file_type);
        }
    }
    if file_type == FileType::Unknown {
        return vec![];
    }

    let content = normalize_line_endings(content);

    validate_resolved(path, &content, file_type, config, registry)
}

fn validate_resolved(
    path: &Path,
    content: &str,
    file_type: FileType,
    config: &LintConfig,
    registry: &ValidatorRegistry,
) -> Vec<Diagnostic> {
    let bundled = crate::rules::imports::is_bundled_markdown(path, config.fs().as_ref());
    let bundle_only = file_type == FileType::GenericMarkdown
        && bundled
        && config.detect_file_type(path) == FileType::Unknown
        && configured_type(
            path,
            config.root_dir().map(|r| r.as_path()),
            &compile_files_config(config.files_config()),
            config,
        )
        .is_none();
    let validators = registry.validators_for(file_type);
    let disabled = &config.rules().disabled_validators;
    let mut diagnostics = Vec::new();
    let view = config.for_path(path);

    // Runtime disabled_validators check: honours per-config disabled_validators
    // without requiring them to be pre-applied to the registry. The LSP creates
    // a single shared registry via with_defaults() and relies on this check to
    // respect per-workspace disabled_validators from the user's LintConfig.
    let disabled_set: HashSet<&str> = disabled.iter().map(|s| s.as_str()).collect();
    for validator in validators {
        if disabled_set.contains(validator.name()) {
            continue;
        }
        if bundle_only {
            // Do not follow @imports or run XML and portability checks in
            // documents that were otherwise excluded from validation.
            if validator.name() == "ImportsValidator"
                && crate::rules::imports::is_skill_reference(path, config.fs().as_ref())
                && view.rules().imports
                && view.rules().import_references
            {
                crate::rules::imports::validate_markdown_links(
                    path,
                    content,
                    &view,
                    &mut diagnostics,
                    config.fs().as_ref(),
                );
            }
        } else {
            diagnostics.extend(validator.validate_per_file(path, content, &view));
        }
    }
    if registry.builtin_checks
        && !disabled_set.contains("SkillValidator")
        && view.is_rule_enabled("AS-028")
        && (file_type == FileType::Skill || bundled)
        && registry
            .validators_for(FileType::Skill)
            .iter()
            .any(|v| v.name() == "SkillValidator")
    {
        use crate::schemas::agents_md::{MarkdownIssueType, check_markdown_validity};
        let parts = crate::parsers::frontmatter::split_frontmatter(content);
        let offset = if parts.has_frontmatter && parts.has_closing {
            parts.body_start
        } else {
            0
        };
        for issue in check_markdown_validity(&content[offset..]) {
            if matches!(issue.issue_type, MarkdownIssueType::UnclosedCodeBlock) {
                let line = issue.line + content[..offset].matches('\n').count();
                diagnostics.push(Diagnostic::warning(
                    path.to_owned(),
                    line,
                    issue.column,
                    "AS-028",
                    t!("rules.agm_001.unclosed_fence", line = line),
                ));
            }
        }
    }
    if registry.builtin_checks
        && !content.is_empty()
        && !content.ends_with('\n')
        && path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| {
                ["md", "mdc", "markdown"]
                    .iter()
                    .any(|t| ext.eq_ignore_ascii_case(t))
            })
        && view.is_rule_enabled("XP-010")
    {
        let last = content.rsplit('\n').next().unwrap_or_default();
        diagnostics.push(
            Diagnostic::info(
                path.to_owned(),
                content.lines().count(),
                last.chars().count() + 1,
                "XP-010",
                t!("rules.xp_010.message"),
            )
            .with_fix(crate::diagnostics::Fix::insert(
                content.len(),
                "\n",
                "Append a final newline",
                true,
            )),
        );
    }
    apply_diagnostic_config(diagnostics, content, config, path, registry, file_type)
}

/// Main entry point for validating a project
#[cfg(feature = "filesystem")]
pub fn validate_project(path: &Path, config: &LintConfig) -> LintResult<ValidationResult> {
    let mut registry = ValidatorRegistry::with_defaults();
    for name in &config.rules().disabled_validators {
        registry.disable_validator_owned(name);
    }
    validate_project_with_registry(path, config, &registry)
}

pub(crate) struct ExcludePattern {
    pattern: glob::Pattern,
    options: glob::MatchOptions,
    dir_only_prefix: Option<String>,
    allow_probe: bool,
}

impl ExcludePattern {
    fn matches(&self, rel_path: &str) -> bool {
        self.pattern.matches_with(rel_path, self.options)
    }
}

/// Match options for the top-level `exclude` list, where `*` also matches `/`.
/// `[files].exclude` is read with [`FILES_MATCH_OPTIONS`], as documented.
const TOP_LEVEL_EXCLUDE_MATCH_OPTIONS: glob::MatchOptions = glob::MatchOptions {
    case_sensitive: true,
    require_literal_separator: false,
    require_literal_leading_dot: false,
};

pub(crate) fn normalize_rel_path(entry_path: &Path, root: &Path) -> String {
    let rel_path = entry_path.strip_prefix(root).unwrap_or(entry_path);
    let path_str = rel_path.to_string_lossy().replace('\\', "/");
    match path_str.strip_prefix("./") {
        Some(stripped) => stripped.to_string(),
        None => path_str,
    }
}

fn compile_single_exclude_pattern(
    pattern: &str,
    options: glob::MatchOptions,
) -> Result<ExcludePattern, String> {
    let normalized = pattern.replace('\\', "/");
    let (glob_str, dir_only_prefix) = if let Some(prefix) = normalized.strip_suffix('/') {
        (format!("{}/**", prefix), Some(prefix.to_string()))
    } else {
        (normalized.clone(), None)
    };
    // Only these endings match every name below a directory. `**/_*` does not:
    // it would match the probe name and nothing else in the directory.
    let allow_probe = glob_str.ends_with("/**") || glob_str.ends_with("/**/*");
    let compiled = glob::Pattern::new(&glob_str).map_err(|e| e.to_string())?;
    Ok(ExcludePattern {
        pattern: compiled,
        options,
        dir_only_prefix,
        allow_probe,
    })
}

#[cfg(feature = "filesystem")]
fn compile_exclude_patterns(excludes: &[String]) -> LintResult<Vec<ExcludePattern>> {
    excludes
        .iter()
        .map(|pattern| {
            compile_single_exclude_pattern(pattern, TOP_LEVEL_EXCLUDE_MATCH_OPTIONS).map_err(
                |message| {
                    CoreError::Config(ConfigError::InvalidExcludePattern {
                        pattern: pattern.clone(),
                        message,
                    })
                },
            )
        })
        .collect()
}

/// Compile `[files].exclude` patterns into the walker's `ExcludePattern` form,
/// silently skipping invalid patterns.
///
/// Top-level `exclude` entries fail loudly on bad patterns (see
/// [`compile_exclude_patterns`]). `[files]` patterns are compiled leniently
/// to match the rest of `[files]` handling - invalid patterns are surfaced as
/// Warning diagnostics by [`compile_files_config_with_diagnostics`], which runs
/// alongside this function, so emitting the same warning here would double it.
fn compile_files_exclude_for_walker(excludes: &[String]) -> Vec<ExcludePattern> {
    excludes
        .iter()
        .filter_map(|p| compile_single_exclude_pattern(p, FILES_MATCH_OPTIONS).ok())
        .collect()
}

/// Top-level `exclude` and `[files].exclude` as the walker reads them, for
/// rules that list files themselves. Invalid patterns are skipped: the project
/// walk reports them.
pub(crate) fn compile_excludes_lenient(config: &LintConfig) -> Vec<ExcludePattern> {
    let mut patterns: Vec<_> = config
        .exclude()
        .iter()
        .filter_map(|p| compile_single_exclude_pattern(p, TOP_LEVEL_EXCLUDE_MATCH_OPTIONS).ok())
        .collect();
    patterns.extend(compile_files_exclude_for_walker(
        &config.files_config().exclude,
    ));
    patterns
}

pub(crate) fn should_prune_dir(rel_dir: &str, exclude_patterns: &[ExcludePattern]) -> bool {
    if rel_dir.is_empty() {
        return false;
    }
    // Probe path used to detect patterns that match all files in a directory.
    // Only apply it for patterns that match any name there (e.g. dir/**).
    let probe = format!("{}/__agnix_probe__", rel_dir.trim_end_matches('/'));
    exclude_patterns
        .iter()
        .any(|p| p.matches(rel_dir) || (p.allow_probe && p.matches(&probe)))
}

pub(crate) fn is_excluded_file(path_str: &str, exclude_patterns: &[ExcludePattern]) -> bool {
    exclude_patterns
        .iter()
        .any(|p| p.matches(path_str) && p.dir_only_prefix.as_deref() != Some(path_str))
}

/// The exclude patterns of a project walk.
///
/// They are relative to the root, and to the config file's folder where that is
/// above the root. A match from either one excludes.
#[cfg(feature = "filesystem")]
struct ExcludeFilter {
    bases: Vec<PathBuf>,
    patterns: Vec<ExcludePattern>,
}

#[cfg(feature = "filesystem")]
impl ExcludeFilter {
    fn new(
        config: &LintConfig,
        root: &Path,
        patterns: Vec<ExcludePattern>,
    ) -> std::sync::Arc<Self> {
        let config_dir = config.pattern_root().filter(|dir| *dir != root);
        let bases = [Some(root), config_dir].into_iter().flatten();
        std::sync::Arc::new(Self {
            bases: bases.map(Path::to_path_buf).collect(),
            patterns,
        })
    }

    fn matches(&self, path: &Path, covers: fn(&str, &[ExcludePattern]) -> bool) -> bool {
        self.bases
            .iter()
            .any(|base| covers(&normalize_rel_path(path, base), &self.patterns))
    }

    fn dir(&self, path: &Path) -> bool {
        self.matches(path, should_prune_dir)
    }

    fn file(&self, path: &Path) -> bool {
        self.matches(path, is_excluded_file)
    }
}

/// `paths`, which have to be absolute, without the files that top-level
/// `exclude` or `[files].exclude` covers, so that naming a file gives the same
/// answer as a project walk.
///
/// A file is covered when a pattern matches it or a directory above it, below
/// the folder the patterns are relative to. Without one, patterns see the file
/// name only.
/// Directories are kept: [`validate_paths_with_registry`] applies the patterns
/// while it walks them.
///
/// Returns an error for an invalid top-level `exclude` pattern, as the walk does.
#[cfg(feature = "filesystem")]
pub fn without_excluded_files(paths: &[PathBuf], config: &LintConfig) -> LintResult<Vec<PathBuf>> {
    let mut patterns = compile_exclude_patterns(config.exclude())?;
    patterns.extend(compile_files_exclude_for_walker(
        &config.files_config().exclude,
    ));
    let below_root = |path: &Path| match config.pattern_root() {
        None => path.file_name().map(PathBuf::from),
        Some(root) => match path.strip_prefix(root) {
            Ok(below) => Some(below.to_path_buf()),
            // A link above the root spells the same file differently.
            Err(_) => {
                let parent = std::fs::canonicalize(path.parent()?).ok()?;
                let resolved = parent.join(path.file_name()?);
                Some(resolved.strip_prefix(root).ok()?.to_path_buf())
            }
        },
    };
    let excluded = |path: &Path| {
        let Some(below) = below_root(path) else {
            return false;
        };
        let rel_path = normalize_rel_path(&below, Path::new(""));
        is_excluded_file(&rel_path, &patterns)
            || rel_path
                .match_indices('/')
                .any(|(end, _)| should_prune_dir(&rel_path[..end], &patterns))
    };
    Ok(paths
        .iter()
        .filter(|path| path.is_dir() || !excluded(path))
        .cloned()
        .collect())
}

/// Run only project-level validation checks without per-file validation.
///
/// This is a lightweight alternative to [`validate_project`] that only runs
/// cross-file analysis rules (AGM-006, XP-004/005/006, VER-001). It does
/// not validate individual file contents.
///
/// Designed for the LSP server to provide project-level diagnostics that
/// require workspace-wide analysis, without the overhead of full per-file
/// validation (which the LSP handles incrementally via `did_open`/`did_change`).
/// The walk is limited to `root`; a configured workspace root remains the base
/// for relative configuration patterns and project-level checks.
#[cfg(feature = "filesystem")]
pub fn validate_project_rules(root: &Path, config: &LintConfig) -> LintResult<Vec<Diagnostic>> {
    use ignore::WalkBuilder;
    use std::sync::Arc;

    let root_dir = resolve_validation_root(root)?;
    let root_dir = match config.root_dir() {
        Some(workspace_root) => resolve_validation_root(workspace_root)?,
        None => root_dir,
    };
    let mut config = config.clone();
    config.set_root_dir(root_dir.clone());

    // Pre-compile exclude patterns once (Arc for filter_entry 'static bound).
    // `[files].exclude` joins the walker-level filter alongside top-level `exclude`
    // so cross-file project-level rules (AGM-006, XP-004/005/006) don't collect
    // vendored paths the user asked to ignore.
    let mut exclude_patterns = compile_exclude_patterns(config.exclude())?;
    exclude_patterns.extend(compile_files_exclude_for_walker(
        &config.files_config().exclude,
    ));

    // Surface Warning diagnostics for invalid `[files]` patterns. This mirrors
    // what `validate_project_with_registry` does via the same function; the
    // compiled include patterns are discarded because this lightweight path
    // does no per-file type resolution.
    let config_file = config
        .config_path()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root_dir.join(".agnix.toml"));
    let (_, files_config_diags) =
        compile_files_config_with_diagnostics(config.files_config(), &config_file);

    let walk_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let root_path = root_dir.clone();
    let excluded = ExcludeFilter::new(&config, &root_dir, exclude_patterns);

    let mut agents_md_paths: Vec<PathBuf> = Vec::new();
    let mut instruction_file_paths: Vec<PathBuf> = Vec::new();
    let max_files = config.max_files_to_validate();

    // Walk directory tree collecting only paths relevant to project-level checks.
    // No per-file validation is performed -- this walk is lightweight.
    // Respects the same max_files_to_validate limit as validate_project_with_registry
    // to prevent unbounded directory traversal in large workspaces.
    for (files_seen, entry) in WalkBuilder::new(&walk_root)
        .hidden(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(false)
        .filter_entry({
            let excluded = Arc::clone(&excluded);
            let root_path = root_path.clone();
            move |entry| {
                let entry_path = entry.path();
                if entry_path == root_path {
                    return true;
                }
                !(entry.file_type().is_some_and(|ft| ft.is_dir()) && excluded.dir(entry_path))
            }
        })
        .build()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_file())
        .enumerate()
    {
        // Enforce file count limit to prevent unbounded traversal
        if let Some(limit) = max_files {
            if files_seen >= limit {
                return Err(CoreError::Validation(ValidationError::TooManyFiles {
                    count: files_seen,
                    limit,
                }));
            }
        }
        let file_path = entry.path().to_path_buf();

        if excluded.file(&file_path) {
            continue;
        }

        // Collect AGENTS.md, legacy AGENT.md and SKILL.md paths for the
        // project-level AGM-008/AGM-009 and AS-025 checks
        if matches!(
            file_path.file_name().and_then(|n| n.to_str()),
            Some("AGENTS.md" | "AGENT.md" | "SKILL.md")
        ) {
            agents_md_paths.push(file_path.clone());
        }

        // Collect instruction file paths for XP-004/005/006 checks
        if schemas::cross_platform::is_instruction_file(&file_path) {
            instruction_file_paths.push(file_path);
        }
    }

    // Sort for deterministic ordering
    agents_md_paths.sort();
    instruction_file_paths.sort();

    let mut diagnostics = files_config_diags;
    diagnostics.extend(run_project_level_checks_with_panic_guard(&root_dir, || {
        run_project_level_checks(
            &agents_md_paths,
            &instruction_file_paths,
            &config,
            &root_dir,
        )
    }));
    apply_severity_overrides(&mut diagnostics, &config);
    Ok(diagnostics)
}

/// Main entry point for validating a project with a custom validator registry
///
/// The walk is limited to `path`. When configured, the workspace root remains
/// the base for imports, relative configuration patterns and project checks.
#[cfg(feature = "filesystem")]
pub fn validate_project_with_registry(
    path: &Path,
    config: &LintConfig,
    registry: &ValidatorRegistry,
) -> LintResult<ValidationResult> {
    validate_paths_with_registry(&[path.to_path_buf()], config, registry)
}

/// Validate the union of paths, running workspace checks once over the union.
#[cfg(feature = "filesystem")]
pub fn validate_paths_with_registry(
    paths: &[PathBuf],
    config: &LintConfig,
    registry: &ValidatorRegistry,
) -> LintResult<ValidationResult> {
    use ignore::WalkBuilder;
    use std::sync::Arc;
    use std::time::Instant;

    let validation_start = Instant::now();

    for path in paths {
        resolve_validation_root(path)?;
    }
    let root_dir = resolve_validation_root(
        paths
            .first()
            .map(PathBuf::as_path)
            .unwrap_or(Path::new(".")),
    )?;
    // A subtree walk still uses the configured workspace for imports and
    // relative config patterns. Only the walker is rooted at `path`.
    let root_dir = match config.root_dir() {
        Some(workspace_root) => resolve_validation_root(workspace_root)?,
        None => root_dir,
    };
    let mut config = config.for_validation_run();
    config.set_root_dir(root_dir.clone());

    // Initialize shared import cache for project-level validation (if not already set).
    // This cache is shared across all file validations, allowing the ImportsValidator
    // to avoid redundant parsing when traversing import chains that reference the same files.
    if config.get_import_cache().is_none() {
        let import_cache: crate::parsers::ImportCache =
            std::sync::Arc::new(std::sync::RwLock::new(HashMap::new()));
        config.set_import_cache(import_cache);
    }

    // Pre-compile exclude patterns once (avoids N+1 pattern compilation).
    // Top-level `exclude` and `[files].exclude` both feed the walker filter so
    // the two filters share a single "don't look at this path" semantic - per-file
    // rules AND project-level rules see the same excluded set.
    let mut exclude_patterns = compile_exclude_patterns(config.exclude())?;
    let config_file = config
        .config_path()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root_dir.join(".agnix.toml"));
    exclude_patterns.extend(compile_files_exclude_for_walker(
        &config.files_config().exclude,
    ));

    // Pre-compile files config patterns once for the parallel walk.
    // Invalid `[files]` patterns (including `[files].exclude`) surface as
    // Warning diagnostics here; `compile_files_exclude_for_walker` stays silent
    // on its own so invalid-pattern warnings aren't doubled.
    let (compiled_files_inner, config_diags) =
        compile_files_config_with_diagnostics(config.files_config(), &config_file);
    let compiled_files = Arc::new(compiled_files_inner);

    let root_path = root_dir.clone();
    let excluded = ExcludeFilter::new(&config, &root_dir, exclude_patterns);

    let walk_paths = paths
        .iter()
        .map(|path| {
            if path.is_dir() {
                std::fs::canonicalize(path).unwrap_or_else(|_| path.clone())
            } else if path.is_absolute() {
                path.clone()
            } else {
                std::env::current_dir().unwrap_or_default().join(path)
            }
        })
        .collect::<Vec<_>>();
    let mut walker = WalkBuilder::new(
        walk_paths
            .first()
            .map(PathBuf::as_path)
            .unwrap_or(&root_dir),
    );
    for path in walk_paths.iter().skip(1) {
        walker.add(path);
    }
    let mut seen = HashSet::new();

    // Shared atomic state for file-limit enforcement across parallel workers.
    // These must remain atomic (not fold/reduce) because the limit check must
    // be visible immediately to all threads to stop work promptly.
    let files_checked = Arc::new(AtomicUsize::new(0));
    let limit_exceeded = Arc::new(AtomicBool::new(false));

    // Get the file limit from config (None means no limit)
    let max_files = config.max_files_to_validate();

    // Stream file walk directly into parallel validation (no intermediate Vec)
    // Note: hidden(false) includes .github, .codex, .claude, .cursor directories
    // Note: git_global(false) and git_exclude(false) prevent core.excludesFile
    //       and .git/info/exclude from hiding agent configs (e.g. .mcp.json,
    //       .codex/, .claude/) that users locally keep untracked in Git.
    //       Trade-off: this may surface files the user intentionally excluded locally,
    //       but security is still enforced via symlink rejection (file_utils::safe_read)
    //       and file size limits, so the exposure is limited to lint noise, not unsafe I/O.
    //
    // Uses fold/reduce instead of Mutex-protected Vecs to accumulate paths and
    // diagnostics thread-locally, eliminating lock contention in the hot loop.
    let (mut diagnostics, mut agents_md_paths, mut instruction_file_paths) = walker
        .hidden(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(false)
        .filter_entry({
            let excluded = Arc::clone(&excluded);
            let root_path = root_path.clone();
            move |entry| {
                let entry_path = entry.path();
                if entry_path == root_path {
                    return true;
                }
                !(entry.file_type().is_some_and(|ft| ft.is_dir()) && excluded.dir(entry_path))
            }
        })
        .build()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_file())
        .filter(|entry| !excluded.file(entry.path()))
        .map(|entry| entry.path().to_path_buf())
        .filter(|path| {
            let key = path
                .parent()
                .and_then(|parent| std::fs::canonicalize(parent).ok())
                .zip(path.file_name())
                .map(|(parent, name)| parent.join(name))
                .unwrap_or_else(|| path.clone());
            seen.insert(key)
        })
        .par_bridge()
        .fold(
            || {
                (
                    Vec::<Diagnostic>::new(),
                    Vec::<PathBuf>::new(),
                    Vec::<PathBuf>::new(),
                )
            },
            |(mut diags, mut agents, mut instructions), file_path| {
                // Security: Check if file limit has been exceeded
                // Once exceeded, skip processing additional files
                // Use SeqCst ordering for consistency with store operations
                if limit_exceeded.load(Ordering::SeqCst) {
                    return (diags, agents, instructions);
                }

                // Count recognized files. Resolution is path-based; only
                // sibling refinement (hooks.json, agents/*.md) stats a file.
                let file_type =
                    resolve_with_compiled(&file_path, Some(&root_path), &compiled_files, &config);
                if file_type != FileType::Unknown {
                    let count = files_checked.fetch_add(1, Ordering::SeqCst) + 1;
                    // Security: Enforce file count limit to prevent DoS
                    if let Some(limit) = max_files {
                        if count > limit {
                            limit_exceeded.store(true, Ordering::SeqCst);
                            return (diags, agents, instructions);
                        }
                    }
                }

                // Collect AGENTS.md, legacy AGENT.md and SKILL.md paths for the
                // project-level AGM-008/AGM-009 and AS-025 checks (thread-local,
                // no lock).
                if matches!(
                    file_path.file_name().and_then(|n| n.to_str()),
                    Some("AGENTS.md" | "AGENT.md" | "SKILL.md")
                ) {
                    agents.push(file_path.clone());
                }

                // Collect instruction file paths for XP-004/005/006 checks (thread-local, no lock).
                if schemas::cross_platform::is_instruction_file(&file_path) {
                    instructions.push(file_path.clone());
                }

                // Validate the file using the pre-resolved file_type to avoid
                // re-compiling [files] glob patterns for every file.
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    validate_file_with_type(&file_path, file_type, &config, registry)
                })) {
                    Err(err) => {
                        let panic_message = panic_payload_message(err.as_ref());
                        let panic_diag = Diagnostic::error(
                            file_path,
                            0,
                            0,
                            "file::panic",
                            t!("rules.file_panic_error", error = panic_message),
                        )
                        .with_suggestion(t!("rules.file_panic_error_suggestion"));
                        diags.push(panic_diag);
                    }
                    Ok(result) => match result {
                        Ok(ValidationOutcome::Success(file_diagnostics)) => {
                            diags.extend(file_diagnostics);
                        }
                        Ok(ValidationOutcome::IoError(file_error)) => {
                            diags.push(
                                Diagnostic::error(
                                    file_path,
                                    0,
                                    0,
                                    "file::read",
                                    t!("rules.file_read_error", error = file_error.to_string()),
                                )
                                .with_suggestion(t!("rules.file_read_error_suggestion")),
                            );
                        }
                        Ok(ValidationOutcome::Skipped) => {
                            // File type unknown - no validation needed
                        }
                        Err(e) => {
                            diags.push(
                                Diagnostic::error(
                                    file_path,
                                    0,
                                    0,
                                    "file::read",
                                    t!("rules.file_read_error", error = e.to_string()),
                                )
                                .with_suggestion(t!("rules.file_read_error_suggestion")),
                            );
                        }
                    },
                }

                (diags, agents, instructions)
            },
        )
        .reduce(
            || (Vec::new(), Vec::new(), Vec::new()),
            |(mut d1, mut a1, mut i1), (d2, a2, i2)| {
                d1.extend(d2);
                a1.extend(a2);
                i1.extend(i2);
                (d1, a1, i1)
            },
        );

    // Surface config-level diagnostics (e.g. invalid glob patterns in [files])
    // before the TooManyFiles check so they are included on successful validation.
    diagnostics.extend(config_diags);

    // Check if limit was exceeded and return error
    if limit_exceeded.load(Ordering::Relaxed) {
        if let Some(limit) = max_files {
            return Err(CoreError::Validation(ValidationError::TooManyFiles {
                count: files_checked.load(Ordering::Relaxed),
                limit,
            }));
        }
    }

    // Run project-level checks (AGM-008/009, AS-025, XP-004/005/006, VER-001)
    diagnostics.extend(run_project_level_checks_with_panic_guard(&root_dir, || {
        agents_md_paths.sort();
        instruction_file_paths.sort();

        run_project_level_checks(
            &agents_md_paths,
            &instruction_file_paths,
            &config,
            &root_dir,
        )
    }));

    apply_severity_overrides(&mut diagnostics, &config);
    sort_diagnostics(&mut diagnostics);

    // Extract final count from atomic counter
    let files_checked = files_checked.load(Ordering::Relaxed);

    // as_millis() returns u128; clamp to u64 for the public API contract.
    let elapsed_ms = validation_start.elapsed().as_millis().min(u64::MAX as u128) as u64;
    let validator_factories_registered = registry.total_validator_count();

    Ok(ValidationResult::new(diagnostics, files_checked)
        .with_timing(elapsed_ms)
        .with_validator_factories_registered(validator_factories_registered))
}

#[cfg(feature = "filesystem")]
fn sort_diagnostics(diagnostics: &mut [Diagnostic]) {
    diagnostics.sort_by(|a, b| {
        a.level
            .cmp(&b.level)
            .then_with(|| a.file.cmp(&b.file))
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.column.cmp(&b.column))
            .then_with(|| a.rule.cmp(&b.rule))
            .then_with(|| a.message.cmp(&b.message))
            .then_with(|| a.suggestion.cmp(&b.suggestion))
            .then_with(|| a.fixes.len().cmp(&b.fixes.len()))
    });
}

#[cfg(feature = "filesystem")]
fn run_project_level_checks_with_panic_guard<F>(root_dir: &Path, checks: F) -> Vec<Diagnostic>
where
    F: FnOnce() -> Vec<Diagnostic>,
{
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(checks)) {
        Ok(diagnostics) => diagnostics,
        Err(err) => {
            let panic_message = panic_payload_message(err.as_ref());
            vec![
                Diagnostic::error(
                    root_dir.to_path_buf(),
                    0,
                    0,
                    "project::panic",
                    t!("rules.file_panic_error", error = panic_message),
                )
                .with_suggestion(t!("rules.file_panic_error_suggestion")),
            ]
        }
    }
}

#[cfg(feature = "filesystem")]
fn resolve_validation_root(path: &Path) -> LintResult<PathBuf> {
    let metadata = match path.metadata() {
        Ok(m) => m,
        Err(_) => {
            // Any I/O failure (not found, permission denied, etc.) is treated
            // uniformly as RootNotFound. For a local linter running as the
            // invoking user, the distinction is not actionable at this level.
            return Err(CoreError::Validation(ValidationError::RootNotFound {
                path: path.to_path_buf(),
            }));
        }
    };
    let candidate = if metadata.is_file() {
        path.parent().unwrap_or(Path::new("."))
    } else {
        path
    };
    Ok(std::fs::canonicalize(candidate).unwrap_or_else(|_| candidate.to_path_buf()))
}

#[cfg(test)]
mod validate_content_tests {
    use super::*;
    use crate::config::LintConfig;
    use crate::registry::ValidatorRegistry;

    #[test]
    fn returns_diagnostics_for_known_file_type() {
        let config = LintConfig::default();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("CLAUDE.md");
        let content = "<unclosed>";
        let diags = validate_content(path, content, &config, &registry);
        assert!(
            !diags.is_empty(),
            "Should find diagnostics for unclosed XML tag"
        );
    }

    #[test]
    fn returns_empty_for_unknown_file_type() {
        let config = LintConfig::default();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("main.rs");
        let diags = validate_content(path, "", &config, &registry);
        assert!(
            diags.is_empty(),
            "Unknown file type should produce no diagnostics"
        );
    }

    #[test]
    fn returns_empty_for_empty_content_with_known_type() {
        let config = LintConfig::default();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("CLAUDE.md");
        let diags = validate_content(path, "", &config, &registry);
        // Empty CLAUDE.md is valid (no content to violate rules).
        assert!(
            diags.is_empty(),
            "Empty content for a known file type should not produce diagnostics"
        );
    }

    #[test]
    fn respects_tool_filter() {
        let config = LintConfig::builder()
            .tools(vec!["cursor".to_string()])
            .build()
            .unwrap();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("CLAUDE.md");
        let content = "# Project\n\nSome instructions.";
        // Should not panic with tool filter
        let _ = validate_content(path, content, &config, &registry);
    }

    #[test]
    fn sort_diagnostics_uses_column_and_message_tiebreakers() {
        let file = PathBuf::from("same.md");
        let mut diagnostics = vec![
            Diagnostic::error(file.clone(), 1, 2, "XML-001", "b message"),
            Diagnostic::error(file.clone(), 1, 1, "XML-001", "z message"),
            Diagnostic::error(file, 1, 1, "XML-001", "a message"),
        ];

        sort_diagnostics(&mut diagnostics);

        let ordered: Vec<_> = diagnostics
            .iter()
            .map(|d| (d.column, d.message.as_str()))
            .collect();
        assert_eq!(
            ordered,
            vec![(1, "a message"), (1, "z message"), (2, "b message")]
        );
    }

    #[test]
    fn crlf_content_produces_same_diagnostics_as_lf() {
        let config = LintConfig::default();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("skill.md");

        let lf_content =
            "---\nname: test-skill\ndescription: A test\n---\n\n# Instructions\n\n<unclosed>\n";
        let crlf_content = "---\r\nname: test-skill\r\ndescription: A test\r\n---\r\n\r\n# Instructions\r\n\r\n<unclosed>\r\n";

        let lf_diags = validate_content(path, lf_content, &config, &registry);
        let crlf_diags = validate_content(path, crlf_content, &config, &registry);

        assert_eq!(
            lf_diags.len(),
            crlf_diags.len(),
            "CRLF and LF content should produce the same number of diagnostics.\nLF: {:?}\nCRLF: {:?}",
            lf_diags
                .iter()
                .map(|d| (&d.rule, d.line, d.column))
                .collect::<Vec<_>>(),
            crlf_diags
                .iter()
                .map(|d| (&d.rule, d.line, d.column))
                .collect::<Vec<_>>(),
        );

        for (lf_d, crlf_d) in lf_diags.iter().zip(crlf_diags.iter()) {
            assert_eq!(
                lf_d.rule, crlf_d.rule,
                "Same rules should fire for LF and CRLF content"
            );
            assert_eq!(
                lf_d.line, crlf_d.line,
                "Line numbers should match between LF and CRLF for rule {}",
                lf_d.rule
            );
            assert_eq!(
                lf_d.column, crlf_d.column,
                "Column numbers should match between LF and CRLF for rule {}",
                lf_d.rule
            );
        }
    }

    #[test]
    fn lf_validation_is_stable() {
        let config = LintConfig::default();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("CLAUDE.md");

        // Already-normalized content should produce the same result on repeated calls.
        let content = "# Project\n\nInstructions here.\n";
        let diags1 = validate_content(path, content, &config, &registry);
        let diags2 = validate_content(path, content, &config, &registry);

        assert_eq!(
            diags1.len(),
            diags2.len(),
            "Repeated validation of LF content should be stable"
        );
    }

    #[test]
    fn crlf_validation_is_idempotent() {
        let config = LintConfig::default();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("skill.md");

        // Validating CRLF content twice should produce identical diagnostics each time.
        let crlf_content =
            "---\r\nname: test-skill\r\ndescription: A test\r\n---\r\n\r\n# Instructions\r\n";
        let diags1 = validate_content(path, crlf_content, &config, &registry);
        let diags2 = validate_content(path, crlf_content, &config, &registry);

        assert_eq!(
            diags1.len(),
            diags2.len(),
            "Repeated validation of CRLF content should be stable"
        );
        for (d1, d2) in diags1.iter().zip(diags2.iter()) {
            assert_eq!(d1.rule, d2.rule);
            assert_eq!(d1.line, d2.line);
            assert_eq!(d1.column, d2.column);
        }
    }

    #[test]
    fn lone_cr_content_produces_same_diagnostics_as_lf() {
        // Lone CR (\r without following \n) is the old Mac line ending format.
        // normalize_line_endings handles it in its single-pass char iterator,
        // which converts any bare \r (not followed by \n) to \n.
        let config = LintConfig::default();
        let registry = ValidatorRegistry::with_defaults();
        let path = Path::new("skill.md");

        let lf_content = "---\nname: test-skill\ndescription: A test\n---\n\n# Instructions\n";
        // Same content with lone CR instead of LF
        let cr_content = "---\rname: test-skill\rdescription: A test\r---\r\r# Instructions\r";

        let lf_diags = validate_content(path, lf_content, &config, &registry);
        let cr_diags = validate_content(path, cr_content, &config, &registry);

        assert_eq!(
            lf_diags.len(),
            cr_diags.len(),
            "Lone-CR and LF content should produce the same number of diagnostics.\nLF: {:?}\nCR: {:?}",
            lf_diags
                .iter()
                .map(|d| (&d.rule, d.line, d.column))
                .collect::<Vec<_>>(),
            cr_diags
                .iter()
                .map(|d| (&d.rule, d.line, d.column))
                .collect::<Vec<_>>(),
        );
        for (lf_d, cr_d) in lf_diags.iter().zip(cr_diags.iter()) {
            assert_eq!(lf_d.rule, cr_d.rule);
            assert_eq!(lf_d.line, cr_d.line);
            assert_eq!(lf_d.column, cr_d.column);
        }
    }
}

#[cfg(all(test, feature = "filesystem"))]
mod tests {
    use super::*;

    #[test]
    fn test_should_prune_dir_with_globbed_patterns() {
        let patterns =
            compile_exclude_patterns(&vec!["target/**".to_string(), "**/target/**".to_string()])
                .unwrap();
        assert!(
            should_prune_dir("target", &patterns),
            "Expected target/** to prune target directory"
        );
        assert!(
            should_prune_dir("sub/target", &patterns),
            "Expected **/target/** to prune nested target directory"
        );
    }

    #[test]
    fn test_should_prune_dir_for_bare_pattern() {
        let patterns = compile_exclude_patterns(&vec!["target".to_string()]).unwrap();
        assert!(
            should_prune_dir("target", &patterns),
            "Bare pattern should prune directory"
        );
        assert!(
            !should_prune_dir("sub/target", &patterns),
            "Bare pattern should not prune nested directories"
        );
    }

    #[test]
    fn test_should_prune_dir_for_trailing_slash_pattern() {
        let patterns = compile_exclude_patterns(&vec!["target/".to_string()]).unwrap();
        assert!(
            should_prune_dir("target", &patterns),
            "Trailing slash pattern should prune directory"
        );
    }

    #[test]
    fn test_should_not_prune_root_dir() {
        let patterns = compile_exclude_patterns(&vec!["target/**".to_string()]).unwrap();
        assert!(
            !should_prune_dir("", &patterns),
            "Root directory should never be pruned"
        );
    }

    #[test]
    fn test_should_not_prune_dir_for_single_level_glob() {
        let patterns = compile_exclude_patterns(&vec!["target/*".to_string()]).unwrap();
        assert!(
            !should_prune_dir("target", &patterns),
            "Single-level glob should not prune directory"
        );
    }

    #[test]
    fn test_should_prune_dir_only_when_the_pattern_covers_it() {
        for (pattern, dir, pruned) in [
            ("vendor/**/*", "vendor", true),
            ("**/vendor/**/*", "team/vendor", true),
            ("**/_*", "_drafts", true),
            ("**/_*", "team", false),
            ("**/*_*", "team", false),
            ("docs/**/*.md", "docs", false),
        ] {
            let patterns = [pattern.to_string()];
            assert_eq!(
                should_prune_dir(dir, &compile_exclude_patterns(&patterns).unwrap()),
                pruned,
                "exclude {pattern} on {dir}"
            );
            assert_eq!(
                should_prune_dir(dir, &compile_files_exclude_for_walker(&patterns)),
                pruned,
                "[files].exclude {pattern} on {dir}"
            );
        }
    }

    #[test]
    fn test_dir_only_pattern_does_not_exclude_file_named_dir() {
        let patterns = compile_exclude_patterns(&vec!["target/".to_string()]).unwrap();
        assert!(
            !is_excluded_file("target", &patterns),
            "Directory-only pattern should not exclude a file named target"
        );
    }

    #[test]
    fn test_dir_only_pattern_excludes_files_under_dir() {
        let patterns = compile_exclude_patterns(&vec!["target/".to_string()]).unwrap();
        assert!(
            is_excluded_file("target/file.txt", &patterns),
            "Directory-only pattern should exclude files under target/"
        );
    }

    #[test]
    fn test_compile_exclude_patterns_invalid_pattern_returns_error() {
        let result = compile_exclude_patterns(&vec!["[".to_string()]);
        assert!(matches!(
            result,
            Err(CoreError::Config(ConfigError::InvalidExcludePattern { .. }))
        ));
    }

    #[test]
    fn test_without_excluded_files_matches_the_walk() {
        let temp = tempfile::TempDir::new().unwrap();
        let root = std::fs::canonicalize(temp.path()).unwrap();
        let names = ["CLAUDE.md", "team/CLAUDE.md", "team/api/CLAUDE.md"];
        for name in names {
            std::fs::create_dir_all(root.join(name).parent().unwrap()).unwrap();
            std::fs::write(root.join(name), "# Project\n\n<unclosed>\n").unwrap();
        }

        for pattern in [
            "team",
            "team/",
            "team/**",
            "team/*",
            "team/*.md",
            "*.md",
            "**/api",
            "**/_*",
            "other",
        ] {
            for top_level in [true, false] {
                let mut config = LintConfig::default();
                config.set_root_dir(root.clone());
                let patterns = vec![pattern.to_string()];
                if top_level {
                    config.set_exclude(patterns);
                } else {
                    config.files_mut().exclude = patterns;
                }

                let mut walked: Vec<_> = validate_project(&root, &config)
                    .unwrap()
                    .diagnostics
                    .into_iter()
                    .filter(|diag| diag.rule == "XML-001")
                    .map(|diag| diag.file)
                    .collect();
                walked.sort();
                let named: Vec<_> = names.iter().map(|name| root.join(name)).collect();
                assert_eq!(
                    without_excluded_files(&named, &config).unwrap(),
                    walked,
                    "{pattern}, top level: {top_level}"
                );
                assert_eq!(
                    without_excluded_files(&[root.join("team")], &config).unwrap(),
                    [root.join("team")],
                    "a directory is kept"
                );
            }
        }
    }

    // ===== compile_patterns_with_diagnostics tests =====

    #[test]
    fn compile_patterns_with_diagnostics_all_valid() {
        let patterns = vec!["*.md".to_string(), "src/**/*.rs".to_string()];
        let config_file = Path::new(".agnix.toml");
        let (compiled, diags) = compile_patterns_with_diagnostics(&patterns, config_file);
        assert_eq!(compiled.len(), 2, "All valid patterns should compile");
        assert!(
            diags.is_empty(),
            "No diagnostics expected for valid patterns, got: {diags:?}"
        );
    }

    #[test]
    fn compile_patterns_with_diagnostics_invalid_pattern() {
        let patterns = vec!["[invalid".to_string()];
        let config_file = Path::new(".agnix.toml");
        let (compiled, diags) = compile_patterns_with_diagnostics(&patterns, config_file);
        assert!(
            compiled.is_empty(),
            "Invalid pattern should not produce a compiled pattern"
        );
        assert_eq!(
            diags.len(),
            1,
            "Expected exactly one diagnostic for the invalid pattern"
        );
        assert_eq!(
            diags[0].level,
            crate::DiagnosticLevel::Warning,
            "Invalid glob diagnostic should be Warning level"
        );
        assert_eq!(
            diags[0].rule, "config::glob",
            "Invalid glob diagnostic should use rule config::glob"
        );
        assert!(
            diags[0].suggestion.is_some(),
            "Diagnostic should include a suggestion"
        );
        assert!(
            diags[0].message.contains("[invalid"),
            "diagnostic message should include the pattern"
        );
    }

    #[test]
    fn compile_patterns_with_diagnostics_mixed_valid_and_invalid() {
        let patterns = vec![
            "*.md".to_string(),
            "[bad".to_string(),
            "src/**/*.rs".to_string(),
            "[also-bad".to_string(),
        ];
        let config_file = Path::new(".agnix.toml");
        let (compiled, diags) = compile_patterns_with_diagnostics(&patterns, config_file);
        assert_eq!(
            compiled.len(),
            2,
            "Only valid patterns should compile, got {}",
            compiled.len()
        );
        assert_eq!(
            diags.len(),
            2,
            "Expected 2 diagnostics for 2 invalid patterns, got {}",
            diags.len()
        );
        for d in &diags {
            assert_eq!(d.rule, "config::glob");
            assert_eq!(d.level, crate::DiagnosticLevel::Warning);
        }
    }

    #[test]
    fn compile_patterns_with_diagnostics_empty_input() {
        let patterns: Vec<String> = vec![];
        let config_file = Path::new(".agnix.toml");
        let (compiled, diags) = compile_patterns_with_diagnostics(&patterns, config_file);
        assert!(compiled.is_empty());
        assert!(diags.is_empty());
    }

    #[test]
    fn compile_files_config_with_diagnostics_aggregates_all_lists() {
        use crate::config::FilesConfig;

        let files = FilesConfig {
            include_as_memory: vec!["*.md".to_string(), "[bad-memory".to_string()],
            include_as_generic: vec!["[bad-generic".to_string()],
            exclude: vec!["valid/**".to_string(), "[bad-exclude".to_string()],
        };
        let config_file = Path::new(".agnix.toml");
        let (compiled, diags) = compile_files_config_with_diagnostics(&files, config_file);
        // Valid patterns: *.md (memory), valid/** (exclude) = 2 compiled total
        assert_eq!(compiled.include_as_memory.len(), 1);
        assert_eq!(compiled.include_as_generic.len(), 0);
        assert_eq!(compiled.exclude.len(), 1);
        // Invalid patterns: [bad-memory, [bad-generic, [bad-exclude = 3 diagnostics
        assert_eq!(
            diags.len(),
            3,
            "Expected 3 diagnostics from all 3 pattern lists, got: {diags:?}"
        );
        for d in &diags {
            assert_eq!(d.rule, "config::glob");
        }
    }

    #[test]
    fn crlf_file_on_disk_produces_same_diagnostics_as_lf() {
        // validate_file() reads from disk and normalizes CRLF in validate_file_with_type.
        // Verify the on-disk path produces the same diagnostics as the in-memory path.
        use crate::diagnostics::ValidationOutcome;

        let temp = tempfile::TempDir::new().unwrap();
        let lf_path = temp.path().join("skill_lf.md");
        let crlf_path = temp.path().join("skill_crlf.md");

        let lf_content =
            "---\nname: test-skill\ndescription: A test\n---\n\n# Instructions\n\n<unclosed>\n";
        let crlf_content = "---\r\nname: test-skill\r\ndescription: A test\r\n---\r\n\r\n# Instructions\r\n\r\n<unclosed>\r\n";

        std::fs::write(&lf_path, lf_content).unwrap();
        std::fs::write(&crlf_path, crlf_content).unwrap();

        let config = LintConfig::default();

        let lf_outcome = validate_file(&lf_path, &config).unwrap();
        let crlf_outcome = validate_file(&crlf_path, &config).unwrap();

        let lf_diags = match lf_outcome {
            ValidationOutcome::Success(d) => d,
            other => panic!("Expected Success, got {other:?}"),
        };
        let crlf_diags = match crlf_outcome {
            ValidationOutcome::Success(d) => d,
            other => panic!("Expected Success, got {other:?}"),
        };

        assert_eq!(
            lf_diags.len(),
            crlf_diags.len(),
            "On-disk CRLF file should produce same diagnostic count as LF file.\nLF: {:?}\nCRLF: {:?}",
            lf_diags
                .iter()
                .map(|d| (&d.rule, d.line, d.column))
                .collect::<Vec<_>>(),
            crlf_diags
                .iter()
                .map(|d| (&d.rule, d.line, d.column))
                .collect::<Vec<_>>(),
        );
        for (lf_d, crlf_d) in lf_diags.iter().zip(crlf_diags.iter()) {
            assert_eq!(lf_d.rule, crlf_d.rule, "Same rules should fire");
            assert_eq!(
                lf_d.line, crlf_d.line,
                "Line numbers should match for rule {}",
                lf_d.rule
            );
            assert_eq!(
                lf_d.column, crlf_d.column,
                "Column numbers should match for rule {}",
                lf_d.rule
            );
        }
    }

    #[test]
    fn validate_project_converts_file_panic_to_diagnostic() {
        use crate::config::PerFileLintConfig;
        use crate::rules::Validator;

        struct PanickingValidator;

        impl Validator for PanickingValidator {
            fn validate_per_file(
                &self,
                _path: &Path,
                _content: &str,
                _config: &PerFileLintConfig<'_>,
            ) -> Vec<Diagnostic> {
                panic!("intentional validator panic");
            }
        }

        let temp = tempfile::TempDir::new().unwrap();
        let skill_path = temp.path().join("SKILL.md");
        std::fs::write(&skill_path, "---\nname: test\n---\nBody").unwrap();
        let expected_path = std::fs::canonicalize(&skill_path).unwrap_or(skill_path.clone());

        let mut registry = ValidatorRegistry::new();
        registry.register(FileType::Skill, || Box::new(PanickingValidator));

        let result = validate_project_with_registry(temp.path(), &LintConfig::default(), &registry)
            .expect("panicking per-file validator should become a diagnostic");

        assert_eq!(result.files_checked, 1);
        assert!(
            result.diagnostics.iter().any(|diag| {
                diag.rule == "file::panic"
                    && diag.file == expected_path
                    && diag.message.contains("intentional validator panic")
            }),
            "expected file::panic diagnostic, got {:?}",
            result.diagnostics
        );
    }

    #[test]
    fn project_level_panic_becomes_diagnostic() {
        let temp = tempfile::TempDir::new().unwrap();

        let diagnostics = run_project_level_checks_with_panic_guard(temp.path(), || {
            panic!("intentional project panic")
        });

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "project::panic");
        assert_eq!(diagnostics[0].file, temp.path());
        assert!(
            diagnostics[0].message.contains("intentional project panic"),
            "expected panic payload in diagnostic: {:?}",
            diagnostics[0]
        );
    }
}
