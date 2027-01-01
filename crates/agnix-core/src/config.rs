//! Linter configuration

use crate::diagnostics::LintResult;
use crate::file_utils::safe_read_file;
use crate::fs::{FileSystem, RealFileSystem};
use crate::schemas::mcp::DEFAULT_MCP_PROTOCOL_VERSION;
use rust_i18n::t;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// Maximum number of file patterns per list (include_as_memory, include_as_generic, exclude).
/// Exceeding this limit produces a configuration warning.
const MAX_FILE_PATTERNS: usize = 100;

mod builder;
mod rule_filter;
mod schema;
pub(crate) use schema::removed_rule_info;

pub use builder::LintConfigBuilder;
pub use rule_filter::PerFileLintConfig;
pub use schema::{ConfigWarning, generate_schema};
/// Tool version pinning for version-aware validation
///
/// When tool versions are pinned, validators can apply version-specific
/// behavior instead of using default assumptions. When not pinned,
/// validators will use sensible defaults and add assumption notes.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolVersions {
    /// Pi version qualified for the native configuration contracts.
    #[serde(default)]
    pub pi: Option<String>,
    /// Antigravity CLI version qualified for its native configuration contracts.
    #[serde(default)]
    pub antigravity: Option<String>,
    /// Grok Build CLI version for release-specific configuration advice.
    #[serde(default)]
    pub grok_code: Option<String>,
    /// Oh My Pi version qualified for its native configuration contracts.
    #[serde(default)]
    pub omp: Option<String>,
    /// Claude Code version (e.g., "1.0.0")
    #[serde(default)]
    #[schemars(description = "Claude Code version for version-aware validation (e.g., \"1.0.0\")")]
    pub claude_code: Option<String>,

    /// Codex CLI version (e.g., "0.1.0")
    #[serde(default)]
    #[schemars(description = "Codex CLI version for version-aware validation (e.g., \"0.1.0\")")]
    pub codex: Option<String>,

    /// Cursor version (e.g., "0.45.0")
    #[serde(default)]
    #[schemars(description = "Cursor version for version-aware validation (e.g., \"0.45.0\")")]
    pub cursor: Option<String>,

    /// GitHub Copilot version (e.g., "1.0.0")
    #[serde(default)]
    #[schemars(
        description = "GitHub Copilot version for version-aware validation (e.g., \"1.0.0\")"
    )]
    pub copilot: Option<String>,

    /// Kiro CLI version (e.g., "2.32.1" or "3.0.0")
    #[serde(default)]
    #[schemars(
        description = "Kiro CLI version for version-aware validation (e.g., \"2.32.1\"). 2.x selects the V2 agent engine and 3.x or later the V3 engine; unpinned, each Kiro file is checked against the engines its own fields target"
    )]
    pub kiro: Option<String>,

    /// OpenCode version (e.g., "1.19.3" or "2.0.32")
    #[serde(default)]
    #[schemars(
        description = "OpenCode version for version-aware validation (e.g., \"2.0.32\"). 1.x selects OpenCode 1 behavior and 2.x or later OpenCode 2; unpinned, each OpenCode file is checked against the line its own fields target"
    )]
    pub opencode: Option<String>,
}

/// Specification revision pinning for version-aware validation
///
/// When spec revisions are pinned, validators can apply revision-specific
/// rules. When not pinned, validators use the latest known revision.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpecRevisions {
    /// MCP protocol version (e.g., "2025-11-25", "2024-11-05")
    #[serde(default)]
    #[schemars(
        description = "MCP protocol version for revision-specific validation (e.g., \"2025-11-25\", \"2024-11-05\")"
    )]
    pub mcp_protocol: Option<String>,

    /// Agent Skills specification revision
    #[serde(default)]
    #[schemars(description = "Agent Skills specification revision")]
    pub agent_skills_spec: Option<String>,

    /// AGENTS.md specification revision
    #[serde(default)]
    #[schemars(description = "AGENTS.md specification revision")]
    pub agents_md_spec: Option<String>,
}

/// File inclusion/exclusion configuration for non-standard agent files.
///
/// By default, agnix only validates files it recognizes (CLAUDE.md, SKILL.md, etc.).
/// Use this section to include additional files in validation or exclude files
/// that would otherwise be validated.
///
/// Patterns use glob syntax (e.g., `"docs/ai-rules/*.md"`).
/// Paths are matched relative to the project root.
///
/// Priority: `exclude` > `include_as_memory` > `include_as_generic` > built-in detection.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilesConfig {
    /// Glob patterns for files to validate as memory/instruction files (ClaudeMd rules).
    ///
    /// Files matching these patterns will be treated as CLAUDE.md-like files,
    /// receiving the full set of memory/instruction validation rules.
    #[serde(default)]
    #[schemars(
        description = "Glob patterns for files to validate as memory/instruction files (ClaudeMd rules)"
    )]
    pub include_as_memory: Vec<String>,

    /// Glob patterns for files to validate as generic markdown (XML, XP, REF rules).
    ///
    /// Files matching these patterns will receive generic markdown validation
    /// (XML balance, import references, cross-platform checks).
    #[serde(default)]
    #[schemars(
        description = "Glob patterns for files to validate as generic markdown (XML, XP, REF rules)"
    )]
    pub include_as_generic: Vec<String>,

    /// Glob patterns for files to exclude from validation.
    ///
    /// Files matching these patterns will be skipped entirely, even if they
    /// would otherwise be recognized by built-in detection.
    #[serde(default)]
    #[schemars(
        description = "Glob patterns for files to exclude from validation. `*` stays within one directory: `*.md` covers the Markdown files in the project root, `**/*.md` all of them. A pattern that matches a directory covers everything below it."
    )]
    pub exclude: Vec<String>,
}

/// Per-file rule suppression override.
///
/// Each `[[overrides]]` block carves a set of rule IDs out of validation for
/// files matching any of its `paths` globs. Multiple blocks stack (set union)
/// on top of the global `rules.disabled_rules`. Absent or empty `overrides`
/// preserves the existing behavior (backwards compatible).
///
/// # Example
///
/// ```toml
/// [[overrides]]
/// paths = [".claude/CLAUDE.md", "docs/agents/**/*.md"]
/// disabled_rules = ["PE-004"]
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OverrideConfig {
    /// Glob patterns for files this override applies to.
    ///
    /// Paths are matched relative to the project root, using the same glob
    /// semantics as `files.exclude`.
    #[serde(default)]
    #[schemars(description = "Glob patterns for files this override applies to")]
    pub paths: Vec<String>,

    /// Rule IDs to disable for the matched files (e.g., `["PE-004"]`).
    ///
    /// Stacks with the global `rules.disabled_rules` for the matched files.
    #[serde(default)]
    #[schemars(
        description = "Rule IDs to disable for files matching `paths` (e.g., [\"PE-004\"])"
    )]
    pub disabled_rules: Vec<String>,
}

// =============================================================================
// Internal Composition Types (Facade Pattern)
// =============================================================================
//
// LintConfig uses internal composition to separate concerns while maintaining
// a stable public API. These types are private implementation details:
//
// - RuntimeContext: Groups non-serialized runtime state (root_dir, import_cache, fs)
// - DefaultRuleFilter: Encapsulates rule filtering logic (~100 lines)
//
// This pattern provides:
// 1. Better code organization without breaking changes
// 2. Easier testing of individual components
// 3. Clear separation between serialized config and runtime state
// =============================================================================

/// Errors that can occur when building or validating a `LintConfig`.
///
/// These are hard errors (not warnings) that indicate the configuration
/// cannot be used as-is. For soft issues, see [`ConfigWarning`].
///
/// This enum is `#[non_exhaustive]`: match with a wildcard arm to handle
/// future variants without breaking changes.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ConfigError {
    /// A glob pattern in the configuration is syntactically invalid.
    InvalidGlobPattern {
        /// The invalid glob pattern string.
        pattern: String,
        /// Description of the parse error.
        error: String,
    },
    /// A glob pattern attempts path traversal (e.g. `../escape`).
    PathTraversal {
        /// The pattern containing path traversal.
        pattern: String,
    },
    /// A glob pattern uses an absolute path (e.g. `/etc/passwd` or `C:/Windows/**`).
    AbsolutePathPattern {
        /// The absolute-path pattern.
        pattern: String,
    },
    /// Validation produced warnings that were promoted to errors.
    ValidationFailed(Vec<ConfigWarning>),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::InvalidGlobPattern { pattern, error } => {
                write!(f, "invalid glob pattern '{}': {}", pattern, error)
            }
            ConfigError::PathTraversal { pattern } => {
                write!(f, "path traversal in pattern '{}'", pattern)
            }
            ConfigError::AbsolutePathPattern { pattern } => {
                write!(
                    f,
                    "absolute path in pattern '{}': use relative paths only",
                    pattern
                )
            }
            ConfigError::ValidationFailed(warnings) => {
                if warnings.is_empty() {
                    write!(f, "configuration validation failed with 0 warning(s)")
                } else {
                    write!(
                        f,
                        "configuration validation failed with {} warning(s): {}",
                        warnings.len(),
                        warnings[0].message
                    )
                }
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// Runtime context for validation operations (not serialized).
///
/// Groups non-serialized state that is set up at runtime and shared during
/// validation. This includes the project root, import cache, and filesystem
/// abstraction.
///
/// # Thread Safety
///
/// `RuntimeContext` is `Send + Sync` because:
/// - `PathBuf` and `Option<T>` are `Send + Sync`
/// - `ImportCache` uses interior mutability with thread-safe types
/// - `Arc<dyn FileSystem>` shares the filesystem without deep-cloning
///
/// # Clone Behavior
///
/// When cloned, the `Arc<dyn FileSystem>` is shared (not deep-cloned),
/// maintaining the same filesystem instance across clones.
#[derive(Clone)]
struct RuntimeContext {
    /// Project root directory for validation.
    ///
    /// When set, validators can use this to resolve relative paths and
    /// detect project-escape attempts in import validation.
    root_dir: Option<PathBuf>,
    /// Whether `root_dir` holds a project marker, found out on first use.
    root_is_project: OnceLock<bool>,
    config_path: Option<PathBuf>,
    /// Where config patterns start, when that is not `root_dir`.
    pattern_root: Option<PathBuf>,
    /// The folder each file passed by name was named from.
    named_from: Arc<std::collections::HashMap<PathBuf, PathBuf>>,

    /// Shared import cache for project-level validation.
    ///
    /// When set, validators can use this cache to share parsed import data
    /// across files, avoiding redundant parsing during import chain traversal.
    import_cache: Option<crate::parsers::ImportCache>,
    /// Subagent names per search root, fresh for one filesystem validation
    /// run (CC-SK-005).
    agent_names_cache: Option<Arc<crate::rules::skill::AgentNamesCache>>,
    /// A fresh package selection cache for one filesystem validation run.
    skill_version_cache: Option<Arc<crate::file_types::native::SkillVersionCache>>,
    /// Whether a repository root has a Kiro project below it, found out once
    /// per validation run (the REVIEW.md and REVIEW_RULES.yaml checks).
    kiro_project_cache: Option<Arc<crate::rules::review_md::KiroProjectCache>>,

    /// File system abstraction for testability.
    ///
    /// Validators use this to perform file system operations. Defaults to
    /// `RealFileSystem` which delegates to `std::fs` and `file_utils`.
    fs: Arc<dyn FileSystem>,

    /// Pre-compiled glob patterns for `[[overrides]]`.
    ///
    /// Built once when the config is loaded (via `Deserialize` or
    /// `LintConfigBuilder::build_inner`) and consulted by `for_path` to
    /// compute the per-file disabled-rule set. Indices align with
    /// `ConfigData::overrides`. Wrapped in `Arc` for cheap `Clone`.
    compiled_overrides: Arc<Vec<CompiledOverride>>,
}

/// Pre-compiled form of an `OverrideConfig` for fast per-file matching.
///
/// Holds only the compiled glob patterns; the matching `disabled_rules`
/// list is read from the parallel `OverrideConfig` at lookup time
/// (indices align with `ConfigData::overrides`).
#[derive(Debug, Clone)]
pub(in crate::config) struct CompiledOverride {
    /// Compiled glob patterns (mirrors `OverrideConfig::paths`).
    pub patterns: Vec<glob::Pattern>,
}

/// Compile `[[overrides]]` glob patterns leniently.
///
/// Invalid globs are silently dropped, mirroring `compile_patterns_lenient`
/// in the pipeline. Builder-path callers run `validate_patterns` first so
/// bad globs surface as errors; deserialize-path callers tolerate them.
pub(in crate::config) fn compile_overrides(overrides: &[OverrideConfig]) -> Vec<CompiledOverride> {
    overrides
        .iter()
        .map(|ov| {
            let patterns = ov
                .paths
                .iter()
                .filter_map(|p| {
                    let normalized = p.replace('\\', "/");
                    glob::Pattern::new(&normalized).ok()
                })
                .collect();
            CompiledOverride { patterns }
        })
        .collect()
}

impl Default for RuntimeContext {
    fn default() -> Self {
        Self {
            root_dir: None,
            root_is_project: OnceLock::new(),
            config_path: None,
            pattern_root: None,
            named_from: Arc::default(),
            import_cache: None,
            agent_names_cache: None,
            skill_version_cache: None,
            kiro_project_cache: None,
            fs: Arc::new(RealFileSystem),
            compiled_overrides: Arc::new(Vec::new()),
        }
    }
}

impl std::fmt::Debug for RuntimeContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeContext")
            .field("root_dir", &self.root_dir)
            .field(
                "import_cache",
                &self.import_cache.as_ref().map(|_| "ImportCache(...)"),
            )
            .field("fs", &"Arc<dyn FileSystem>")
            .field(
                "compiled_overrides",
                &format!("[{} compiled]", self.compiled_overrides.len()),
            )
            .finish()
    }
}

/// Shared, immutable configuration data wrapped in `Arc` for cheap cloning.
///
/// All serializable fields of `LintConfig` live here. When `LintConfig` is
/// cloned (e.g., in `validate_project` / `validate_project_with_registry`),
/// only the `Arc` refcount is bumped - no heap-allocated `Vec<String>` or
/// nested structs are deep-copied. Mutation through setters uses
/// `Arc::make_mut` for copy-on-write semantics.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub(in crate::config) struct ConfigData {
    /// Base configuration files to extend before applying this config.
    ///
    /// Paths are resolved relative to the current config file by `LintConfig::load`.
    /// Direct TOML deserialization keeps this field as data but does not load
    /// parent files because there is no source path available.
    #[serde(default)]
    #[schemars(
        description = "Base configuration file paths to extend before applying this config"
    )]
    extend: Vec<String>,

    /// Severity level threshold
    #[schemars(description = "Minimum severity level to report (Error, Warning, Info)")]
    severity: SeverityLevel,

    /// Rules to enable/disable
    #[schemars(description = "Configuration for enabling/disabling validation rules by category")]
    rules: RuleConfig,

    /// Paths to exclude
    #[schemars(
        description = "Glob patterns for paths to exclude from validation (e.g., [\"node_modules/**\", \"dist/**\"]). `*` also crosses directories: `*.md` covers every Markdown file. A pattern that matches a directory covers everything below it."
    )]
    exclude: Vec<String>,

    /// Target tool for validation.
    /// In configuration files, use PascalCase enum names
    /// (`ClaudeCode`, `Cursor`, `Codex`, `Kiro`, `Generic`).
    /// Deprecated: Use `tools` array instead for multi-tool support.
    #[schemars(
        description = "Target tool for validation. In config files, use PascalCase enum names (e.g., ClaudeCode, Cursor, Codex, Kiro, Generic). Deprecated: use 'tools' array instead."
    )]
    target: TargetTool,

    /// Tools to validate for (e.g., ["claude-code", "cursor"])
    /// When specified, agnix automatically enables rules for these tools
    /// and disables rules for tools not in the list.
    /// Valid values: "claude-code", "cursor", "codex", "kiro", "copilot",
    /// "github-copilot", "cline", "opencode", "gemini-cli", "amp",
    /// "windsurf", "generic"
    #[serde(default)]
    #[schemars(
        description = "Tools to validate for. Valid values: \"claude-code\", \"cursor\", \"codex\", \"kiro\", \"copilot\", \"github-copilot\", \"cline\", \"opencode\", \"gemini-cli\", \"amp\", \"windsurf\", \"generic\""
    )]
    tools: Vec<String>,

    /// Expected MCP protocol version for validation (MCP-008)
    /// Deprecated: Use spec_revisions.mcp_protocol instead
    #[schemars(
        description = "Expected MCP protocol version (deprecated: use spec_revisions.mcp_protocol instead)"
    )]
    mcp_protocol_version: Option<String>,

    /// Tool version pinning for version-aware validation
    #[serde(default)]
    #[schemars(description = "Pin specific tool versions for version-aware validation")]
    tool_versions: ToolVersions,

    /// Specification revision pinning for version-aware validation
    #[serde(default)]
    #[schemars(description = "Pin specific specification revisions for revision-aware validation")]
    spec_revisions: SpecRevisions,

    /// File inclusion/exclusion configuration for non-standard agent files
    #[serde(default)]
    #[schemars(
        description = "File inclusion/exclusion configuration for non-standard agent files"
    )]
    files: FilesConfig,

    /// Ignore inline suppression comments during validation.
    #[serde(default)]
    ignore_inline_suppressions: bool,

    /// Per-file rule suppression overrides
    #[serde(default)]
    #[schemars(
        description = "Per-file rule suppression overrides (rules disabled for matching paths only)"
    )]
    overrides: Vec<OverrideConfig>,

    /// Output locale for translated messages (e.g., "en", "es", "zh-CN").
    /// When not set, the CLI locale detection is used.
    #[serde(default)]
    #[schemars(
        description = "Output locale for translated messages (e.g., \"en\", \"es\", \"zh-CN\")"
    )]
    locale: Option<String>,

    /// Maximum number of files to validate before stopping.
    ///
    /// This is a security feature to prevent DoS attacks via projects with
    /// millions of small files. When the limit is reached, validation stops
    /// with a `TooManyFiles` error.
    ///
    /// Default: 10,000 files. Set to `None` to disable the limit (not recommended).
    #[serde(default = "default_max_files")]
    max_files_to_validate: Option<usize>,
}

impl Default for ConfigData {
    fn default() -> Self {
        Self {
            extend: Vec::new(),
            severity: SeverityLevel::Warning,
            rules: RuleConfig::default(),
            exclude: vec![
                "node_modules/**".to_string(),
                ".git/**".to_string(),
                "target/**".to_string(),
            ],
            target: TargetTool::Generic,
            tools: Vec::new(),
            mcp_protocol_version: None,
            tool_versions: ToolVersions::default(),
            spec_revisions: SpecRevisions::default(),
            files: FilesConfig::default(),
            overrides: Vec::new(),
            ignore_inline_suppressions: false,
            locale: None,
            max_files_to_validate: Some(DEFAULT_MAX_FILES),
        }
    }
}

const MAX_CONFIG_EXTENDS_DEPTH: usize = 8;

fn load_config_value_with_extends(
    path: &Path,
    depth: usize,
    read_file: &mut dyn FnMut(&Path) -> LintResult<String>,
) -> anyhow::Result<toml::Value> {
    if depth > MAX_CONFIG_EXTENDS_DEPTH {
        anyhow::bail!(
            "config extend depth exceeded {} while loading {}",
            MAX_CONFIG_EXTENDS_DEPTH,
            path.display()
        );
    }

    let content = read_file(path)?;
    let mut current: toml::Value = toml::from_str(&content)?;
    let extend_paths = extract_extend_paths(&current)?;
    if extend_paths.is_empty() {
        return Ok(current);
    }

    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut merged = toml::Value::Table(toml::map::Map::new());
    for extend_path in extend_paths {
        let base_path = base_dir.join(&extend_path);
        let base_value = load_config_value_with_extends(&base_path, depth + 1, read_file)?;
        merge_toml_values(&mut merged, base_value);
    }
    remove_extend_key(&mut current);
    merge_toml_values(&mut merged, current);
    Ok(merged)
}

fn extract_extend_paths(value: &toml::Value) -> anyhow::Result<Vec<String>> {
    let Some(extend) = value.get("extend") else {
        return Ok(Vec::new());
    };
    match extend {
        toml::Value::String(path) => Ok(vec![path.clone()]),
        toml::Value::Array(items) => items
            .iter()
            .map(|item| match item {
                toml::Value::String(path) => Ok(path.clone()),
                _ => anyhow::bail!("config extend entries must be strings"),
            })
            .collect(),
        _ => anyhow::bail!("config extend must be a string or an array of strings"),
    }
}

fn remove_extend_key(value: &mut toml::Value) {
    if let Some(table) = value.as_table_mut() {
        table.remove("extend");
    }
}

fn merge_toml_values(target: &mut toml::Value, source: toml::Value) {
    match (target, source) {
        (toml::Value::Table(target_table), toml::Value::Table(source_table)) => {
            for (key, value) in source_table {
                match target_table.get_mut(&key) {
                    Some(existing) => merge_toml_values(existing, value),
                    None => {
                        target_table.insert(key, value);
                    }
                }
            }
        }
        (target_slot, source_value) => {
            *target_slot = source_value;
        }
    }
}

/// Configuration for the linter
///
/// # Cheap Cloning via `Arc<ConfigData>`
///
/// All serializable fields are stored in a shared `Arc<ConfigData>`.
/// Cloning a `LintConfig` bumps the `Arc` refcount and shallow-copies the
/// lightweight `RuntimeContext` - no heap-allocated `Vec<String>` or nested
/// structs are deep-copied. Setters use `Arc::make_mut` for copy-on-write
/// semantics, so mutations only allocate when the `Arc` is shared.
#[derive(Clone)]
pub struct LintConfig {
    /// Shared serializable configuration data.
    ///
    /// Accessible within the config module for direct field access in
    /// submodules (rule_filter, schema, builder, tests).
    pub(in crate::config) data: Arc<ConfigData>,

    /// Internal runtime context for validation operations (not serialized).
    ///
    /// Groups the filesystem abstraction, project root directory, and import
    /// cache. These are non-serialized runtime state set up before validation.
    runtime: RuntimeContext,
}

// ---------------------------------------------------------------------------
// Serde, Debug, and JsonSchema implementations for LintConfig
// ---------------------------------------------------------------------------
//
// Because LintConfig wraps its serializable fields in Arc<ConfigData>, we
// implement Serialize/Deserialize/Debug/JsonSchema manually so that the
// external representation is flat (identical to the old struct layout).
// ---------------------------------------------------------------------------

impl std::fmt::Debug for LintConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LintConfig")
            .field("severity", &self.data.severity)
            .field("extend", &self.data.extend)
            .field("rules", &self.data.rules)
            .field("exclude", &self.data.exclude)
            .field("target", &self.data.target)
            .field("tools", &self.data.tools)
            .field("mcp_protocol_version", &self.data.mcp_protocol_version)
            .field("tool_versions", &self.data.tool_versions)
            .field("spec_revisions", &self.data.spec_revisions)
            .field("files", &self.data.files)
            .field("overrides", &self.data.overrides)
            .field("locale", &self.data.locale)
            .field("max_files_to_validate", &self.data.max_files_to_validate)
            .field("runtime", &self.runtime)
            .finish()
    }
}

impl Serialize for LintConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Delegate to ConfigData - produces the same flat fields as before.
        self.data.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for LintConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let data = ConfigData::deserialize(deserializer)?;
        let runtime = RuntimeContext {
            compiled_overrides: Arc::new(compile_overrides(&data.overrides)),
            ..RuntimeContext::default()
        };
        Ok(Self {
            data: Arc::new(data),
            runtime,
        })
    }
}

impl JsonSchema for LintConfig {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("LintConfig")
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        // Match ConfigData's schema_id so the generator treats them as the same
        // schema and avoids registering two distinct definitions.
        ConfigData::schema_id()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        // Delegate to ConfigData so the schema is identical to the old flat layout.
        ConfigData::json_schema(generator)
    }
}

/// Default maximum files to validate (security limit)
///
/// **Design Decision**: 10,000 files was chosen as a balance between:
/// - Large enough for realistic projects (Linux kernel has ~70k files, but most are not validated)
/// - Small enough to prevent DoS from projects with millions of tiny files
/// - Completes validation in reasonable time (seconds to low minutes on typical hardware)
/// - Atomic counter with SeqCst ordering provides thread-safe counting during parallel validation
///
/// Users can override with `--max-files N` or disable with `--max-files 0` (not recommended).
/// Set to `None` to disable the limit entirely (use with caution).
pub const DEFAULT_MAX_FILES: usize = 10_000;

/// Helper function for serde default
fn default_max_files() -> Option<usize> {
    Some(DEFAULT_MAX_FILES)
}

/// Check if a normalized (forward-slash) path pattern contains path traversal.
///
/// Catches `../`, `..` at the start, `/..` at the end, and standalone `..`.
fn has_path_traversal(normalized: &str) -> bool {
    normalized == ".."
        || normalized.starts_with("../")
        || normalized.contains("/../")
        || normalized.ends_with("/..")
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            data: Arc::new(ConfigData::default()),
            runtime: RuntimeContext::default(),
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[schemars(description = "Severity level for filtering diagnostics")]
pub enum SeverityLevel {
    /// Only show errors
    Error,
    /// Show errors and warnings
    Warning,
    /// Show all diagnostics including info
    Info,
}

impl SeverityLevel {
    /// Convert config severity values to diagnostic levels.
    pub fn to_diagnostic_level(self) -> crate::diagnostics::DiagnosticLevel {
        match self {
            SeverityLevel::Error => crate::diagnostics::DiagnosticLevel::Error,
            SeverityLevel::Warning => crate::diagnostics::DiagnosticLevel::Warning,
            SeverityLevel::Info => crate::diagnostics::DiagnosticLevel::Info,
        }
    }
}

/// Helper function for serde default
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(description = "Configuration for enabling/disabling validation rules by category")]
pub struct RuleConfig {
    /// Enable skills validation (AS-*, CC-SK-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Agent Skills validation rules (AS-*, CC-SK-*)")]
    pub skills: bool,

    /// Enable hooks validation (CC-HK-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Claude Code hooks validation rules (CC-HK-*)")]
    pub hooks: bool,

    /// Enable agents validation (CC-AG-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Claude Code agents validation rules (CC-AG-*)")]
    pub agents: bool,

    /// Enable memory validation (CC-MEM-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Claude Code memory validation rules (CC-MEM-*)")]
    pub memory: bool,

    /// Enable output-styles validation (CC-OS-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Claude Code output-style validation rules (CC-OS-*)")]
    pub output_styles: bool,

    /// Enable plugins validation (CC-PL-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Claude Code plugins validation rules (CC-PL-*)")]
    pub plugins: bool,

    /// Enable XML balance checking (XML-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable XML tag balance validation rules (XML-*)")]
    pub xml: bool,

    /// Enable MCP validation (MCP-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Model Context Protocol validation rules (MCP-*)")]
    pub mcp: bool,

    /// Enable import reference validation (REF-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable import reference validation rules (REF-*)")]
    pub imports: bool,

    /// Enable cross-platform validation (XP-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable cross-platform validation rules (XP-*)")]
    pub cross_platform: bool,

    /// Enable AGENTS.md validation (AGM-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable AGENTS.md validation rules (AGM-*)")]
    pub agents_md: bool,

    /// Enable GitHub Copilot validation (COP-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable GitHub Copilot validation rules (COP-*)")]
    pub copilot: bool,

    /// Enable Cursor project rules validation (CUR-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Cursor project rules validation (CUR-*)")]
    pub cursor: bool,

    /// Enable Cline rules validation (CLN-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Cline rules validation (CLN-*)")]
    pub cline: bool,

    /// Enable OpenCode validation (OC-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable OpenCode validation rules (OC-*)")]
    pub opencode: bool,

    /// Enable Gemini CLI validation (GM-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Gemini CLI validation rules (GM-*)")]
    pub gemini_md: bool,

    /// Enable Codex CLI validation (CDX-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Codex CLI validation rules (CDX-*)")]
    pub codex: bool,

    /// Enable Pi native configuration rules (PI-*).
    #[serde(default = "default_true")]
    pub pi: bool,
    /// Enable Antigravity CLI native configuration rules (AGY-*).
    #[serde(default = "default_true")]
    pub antigravity: bool,
    /// Enable Grok Build native configuration rules (GRK-*).
    #[serde(default = "default_true")]
    pub grok_code: bool,

    /// Enable Oh My Pi (OMP) native configuration rules (OMP-*).
    #[serde(default = "default_true")]
    pub omp: bool,

    /// Deprecated no-op retained so older configs still parse: Roo Code
    /// support was removed (discontinued 2026-05-15).
    #[serde(default = "default_true")]
    #[schemars(
        description = "Deprecated no-op retained for older configs: Roo Code support was removed (discontinued 2026-05-15)"
    )]
    pub roo_code: bool,

    /// Enable Windsurf validation (WS-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Windsurf validation rules (WS-*)")]
    pub windsurf: bool,

    /// Enable Kiro rules other than agent-profile and skill rules
    #[serde(default = "default_true")]
    #[schemars(
        description = "Enable Kiro rules other than agent-profile and skill rules: steering (KIRO-*), hook files (KR-HK-* except KR-HK-005/006), MCP (KR-MCP-*), powers (KR-PW-*), CLI settings (KR-SET-*), permissions (KR-PM-*), workflows (KR-WF-*), ignore files (KR-IGN-*) and reviewer rule files (KR-RV-*)"
    )]
    pub kiro_steering: bool,

    /// Enable Kiro agent profile rules (KR-AG-*, KR-HK-005, KR-HK-006)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Kiro agent profile rules (KR-AG-*, KR-HK-005, KR-HK-006)")]
    pub kiro_agents: bool,

    /// Enable Amp checks validation (AMP-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable Amp checks validation rules (AMP-*)")]
    pub amp_checks: bool,

    /// Enable prompt engineering validation (PE-*)
    #[serde(default = "default_true")]
    #[schemars(description = "Enable prompt engineering validation rules (PE-*)")]
    pub prompt_engineering: bool,

    /// Deprecated no-op retained so older configs still parse.
    #[serde(default = "default_true")]
    #[schemars(description = "Deprecated no-op retained for older configs")]
    pub tool_names: bool,

    /// Deprecated no-op retained so older configs still parse.
    #[serde(default = "default_true")]
    #[schemars(description = "Deprecated no-op retained for older configs")]
    pub required_fields: bool,

    /// Detect generic instructions in CLAUDE.md
    #[serde(default = "default_true")]
    #[schemars(description = "Detect generic placeholder instructions in CLAUDE.md")]
    pub generic_instructions: bool,

    /// Validate YAML frontmatter
    #[serde(default = "default_true")]
    #[schemars(description = "Validate YAML frontmatter in skill files")]
    pub frontmatter_validation: bool,

    /// Check XML tag balance (legacy - use xml instead)
    #[serde(default = "default_true")]
    #[schemars(description = "Check XML tag balance (legacy: use 'xml' instead)")]
    pub xml_balance: bool,

    /// Validate @import references (legacy - use imports instead)
    #[serde(default = "default_true")]
    #[schemars(description = "Validate @import references (legacy: use 'imports' instead)")]
    pub import_references: bool,

    /// Explicitly disabled rules by ID (e.g., ["CC-AG-001", "AS-005"])
    #[serde(default)]
    #[schemars(
        description = "List of rule IDs to explicitly disable (e.g., [\"CC-AG-001\", \"AS-005\"])"
    )]
    pub disabled_rules: Vec<String>,

    /// Explicitly disabled validators by name (e.g., ["XmlValidator", "PromptValidator"])
    #[serde(default)]
    #[schemars(
        description = "List of validator names to disable (e.g., [\"XmlValidator\", \"PromptValidator\"])"
    )]
    pub disabled_validators: Vec<String>,

    /// Per-rule severity overrides, keyed by rule ID (e.g., `{ "MCP-008" = "Error" }`).
    ///
    /// In TOML this is usually written as:
    ///
    /// ```toml
    /// [rules.severity]
    /// MCP-008 = "Error"
    /// ```
    #[serde(default)]
    #[schemars(
        description = "Per-rule severity overrides keyed by rule ID (e.g., MCP-008 = \"Error\")"
    )]
    pub severity: BTreeMap<String, SeverityLevel>,
}

impl Default for RuleConfig {
    fn default() -> Self {
        Self {
            skills: true,
            hooks: true,
            agents: true,
            memory: true,
            output_styles: true,
            plugins: true,
            xml: true,
            mcp: true,
            imports: true,
            cross_platform: true,
            agents_md: true,
            copilot: true,
            cursor: true,
            cline: true,
            opencode: true,
            gemini_md: true,
            codex: true,
            pi: true,
            antigravity: true,
            grok_code: true,
            omp: true,
            roo_code: true,
            windsurf: true,
            kiro_steering: true,
            kiro_agents: true,
            amp_checks: true,
            prompt_engineering: true,
            tool_names: true,
            required_fields: true,
            generic_instructions: true,
            frontmatter_validation: true,
            xml_balance: true,
            import_references: true,
            disabled_rules: Vec::new(),
            disabled_validators: Vec::new(),
            severity: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(
    description = "Target tool for validation (deprecated: use 'tools' array for multi-tool support)"
)]
pub enum TargetTool {
    /// Pi coding agent.
    Pi,
    /// Antigravity CLI.
    Antigravity,
    /// Grok Build coding agent.
    GrokCode,
    /// Oh My Pi (OMP) coding agent.
    Omp,
    /// Generic Agent Skills standard
    Generic,
    /// Claude Code specific
    ClaudeCode,
    /// Cursor specific
    Cursor,
    /// Codex specific
    Codex,
    /// Kiro specific
    Kiro,
}

impl TargetTool {
    /// The tool name this target selects, as used in the `tools` array, or
    /// `None` for `Generic`, which selects every rule.
    pub fn tool_name(self) -> Option<&'static str> {
        match self {
            TargetTool::Pi => Some("pi"),
            TargetTool::Antigravity => Some("antigravity"),
            TargetTool::GrokCode => Some("grok-code"),
            TargetTool::Omp => Some("omp"),
            TargetTool::Generic => None,
            TargetTool::ClaudeCode => Some("claude-code"),
            TargetTool::Cursor => Some("cursor"),
            TargetTool::Codex => Some("codex"),
            TargetTool::Kiro => Some("kiro"),
        }
    }
}

impl LintConfig {
    /// Load config from file
    pub fn load<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        Self::load_from(path.as_ref(), &mut safe_read_file)
    }

    /// Load config from file for a client that may only see `workspace`.
    ///
    /// Works like [`load`](Self::load), and `extend` may name a file outside
    /// `workspace`. A parse error quotes the file it is about, so an error
    /// after such a file was read only names that file.
    pub fn load_within<P: AsRef<Path>>(path: P, workspace: &Path) -> anyhow::Result<Self> {
        let workspace = std::fs::canonicalize(workspace)?;
        let mut outside = None;
        let mut read_file = |path: &Path| {
            let inside = std::fs::canonicalize(path).is_ok_and(|p| p.starts_with(&workspace));
            if !inside && outside.is_none() {
                outside = Some(path.to_path_buf());
            }
            safe_read_file(path)
        };
        let loaded = Self::load_from(path.as_ref(), &mut read_file);
        loaded.map_err(|error| match outside {
            Some(path) => anyhow::anyhow!(
                "it uses {}, which is missing or outside the workspace, so the reason is not \
                 shown here. Run agnix on the command line to see it",
                path.display()
            ),
            None => error,
        })
    }

    fn load_from(
        path: &Path,
        read_file: &mut dyn FnMut(&Path) -> LintResult<String>,
    ) -> anyhow::Result<Self> {
        let merged = load_config_value_with_extends(path, 0, read_file)?;
        let mut config: Self = merged.try_into()?;
        config.runtime.config_path = Some(std::fs::canonicalize(path)?);
        Ok(config)
    }

    /// Load config or use default, returning any parse warning
    ///
    /// Returns a tuple of (config, optional_warning). If a config path is provided
    /// but the file cannot be loaded or parsed, returns the default config with a
    /// warning message describing the error. This prevents silent fallback to
    /// defaults on config typos or missing/unreadable config files.
    pub fn load_or_default(path: Option<&PathBuf>) -> (Self, Option<String>) {
        match path {
            Some(p) => match Self::load(p) {
                Ok(config) => (config, None),
                Err(e) => {
                    let warning = t!(
                        "core.config.load_warning",
                        path = p.display().to_string(),
                        error = e.to_string()
                    );
                    (Self::default(), Some(warning.to_string()))
                }
            },
            None => (Self::default(), None),
        }
    }

    // =========================================================================
    // Runtime Context Accessors
    // =========================================================================
    //
    // These methods delegate to RuntimeContext, maintaining the same public API.
    // =========================================================================

    /// Get the runtime validation root directory, if set.
    #[inline]
    pub fn root_dir(&self) -> Option<&PathBuf> {
        self.runtime.root_dir.as_ref()
    }

    /// Path of the loaded configuration, if loaded from disk.
    pub fn config_path(&self) -> Option<&Path> {
        self.runtime.config_path.as_deref()
    }

    /// Whether inline suppression comments are ignored.
    pub fn ignore_inline_suppressions(&self) -> bool {
        self.data.ignore_inline_suppressions
    }

    /// Control whether inline suppression comments are ignored.
    pub fn set_ignore_inline_suppressions(&mut self, ignore: bool) {
        Arc::make_mut(&mut self.data).ignore_inline_suppressions = ignore;
    }

    /// Alias for `root_dir()` for consistency with other accessors.
    #[inline]
    pub fn get_root_dir(&self) -> Option<&PathBuf> {
        self.root_dir()
    }

    /// Set the runtime validation root directory (not persisted).
    pub fn set_root_dir(&mut self, root_dir: PathBuf) {
        self.runtime.root_dir = Some(root_dir);
        self.runtime.root_is_project = OnceLock::new();
    }

    /// The root directory when it is known to be a project root, because it
    /// holds `.git` or `.agnix.toml`. A plain directory passed to agnix, such
    /// as `plugin/agents`, may be a part of a project.
    pub(crate) fn project_root(&self) -> Option<&Path> {
        let root = self.runtime.root_dir.as_deref()?;
        let is_project = *self.runtime.root_is_project.get_or_init(|| {
            [".git", ".agnix.toml"]
                .iter()
                .any(|marker| self.runtime.fs.exists(&root.join(marker)))
        });
        is_project.then_some(root)
    }

    /// The type of a file as the pipeline sees it before `[files]` overrides
    /// and sibling files. Rules use this instead of `detect_file_type`, which
    /// does not know the project root.
    pub(crate) fn detect_file_type(&self, path: &Path) -> crate::FileType {
        let project = self
            .project_root()
            .or_else(|| self.runtime.named_from.get(path).map(PathBuf::as_path));
        crate::file_types::detect_file_type_in_project(path, project)
    }

    /// The folder that `exclude`, `[files]` and `[[overrides]]` patterns are
    /// relative to: the root, unless [`set_pattern_root`](Self::set_pattern_root)
    /// says otherwise.
    pub(crate) fn pattern_root(&self) -> Option<&Path> {
        let runtime = &self.runtime;
        runtime
            .pattern_root
            .as_deref()
            .or(runtime.root_dir.as_deref())
    }

    /// Match config patterns from `dir` instead of the root directory.
    ///
    /// For a config file above the root, which is what a nested repository or a
    /// submodule has when agnix runs in the outer one.
    pub fn set_pattern_root(&mut self, dir: PathBuf) {
        self.runtime.pattern_root = Some(dir);
    }

    /// Set the folder that each file passed by name was named from.
    ///
    /// Where nothing marks a project, folder names such as `docs/` count for
    /// these files below that folder only: `guide.md` says nothing about the
    /// folder it was typed in.
    pub fn set_named_from(&mut self, folders: std::collections::HashMap<PathBuf, PathBuf>) {
        self.runtime.named_from = Arc::new(folders);
    }

    /// Set the shared import cache for project-level validation (not persisted).
    ///
    /// When set, the ImportsValidator will use this cache to share parsed
    /// import data across files, improving performance by avoiding redundant
    /// parsing during import chain traversal.
    pub fn set_import_cache(&mut self, cache: crate::parsers::ImportCache) {
        self.runtime.import_cache = Some(cache);
    }

    /// Get the shared import cache, if one has been set.
    ///
    /// Returns `None` for single-file validation or when the cache hasn't
    /// been initialized. Returns `Some(&ImportCache)` during project-level
    /// validation where import results are shared across files.
    #[inline]
    pub fn import_cache(&self) -> Option<&crate::parsers::ImportCache> {
        self.runtime.import_cache.as_ref()
    }

    /// Alias for `import_cache()` for consistency with other accessors.
    #[inline]
    pub fn get_import_cache(&self) -> Option<&crate::parsers::ImportCache> {
        self.import_cache()
    }

    /// Clone the configuration for one batch of file validations. The clone
    /// shares skill-discovery results among those files, and whether a
    /// repository has a Kiro project below its root. Start a fresh batch
    /// after changing the filesystem. Ordinary validation calls do so automatically.
    #[must_use]
    pub fn for_validation_run(&self) -> Self {
        let mut config = self.clone();
        config.runtime.root_is_project = OnceLock::new();
        config.runtime.agent_names_cache = Some(Arc::default());
        config.runtime.skill_version_cache = Some(Arc::default());
        config.runtime.kiro_project_cache = Some(Arc::default());
        config
    }

    pub(crate) fn kiro_project_cache(&self) -> Option<&crate::rules::review_md::KiroProjectCache> {
        self.runtime.kiro_project_cache.as_deref()
    }

    pub(crate) fn skill_version_cache(
        &self,
    ) -> Option<&crate::file_types::native::SkillVersionCache> {
        self.runtime.skill_version_cache.as_deref()
    }

    pub(crate) fn agent_names_cache(&self) -> Option<&crate::rules::skill::AgentNamesCache> {
        self.runtime.agent_names_cache.as_deref()
    }

    /// Get the file system abstraction.
    ///
    /// Validators should use this for file system operations instead of
    /// directly calling `std::fs` functions. This enables unit testing
    /// with `MockFileSystem`.
    pub fn fs(&self) -> &Arc<dyn FileSystem> {
        &self.runtime.fs
    }

    /// Set the file system abstraction (not persisted).
    ///
    /// This is primarily used for testing with `MockFileSystem`.
    ///
    /// # Important
    ///
    /// This should only be called during configuration setup, before validation
    /// begins. Changing the filesystem during validation may cause inconsistent
    /// results if validators have already cached file state.
    pub fn set_fs(&mut self, fs: Arc<dyn FileSystem>) {
        self.runtime.fs = fs;
        self.runtime.root_is_project = OnceLock::new();
        self.runtime.agent_names_cache = None;
        self.runtime.skill_version_cache = None;
        self.runtime.kiro_project_cache = None;
    }

    // =========================================================================
    // Serializable Field Getters
    // =========================================================================

    /// Get the severity level threshold.
    #[inline]
    pub fn severity(&self) -> SeverityLevel {
        self.data.severity
    }

    /// Get config files extended by this config.
    #[inline]
    pub fn extend(&self) -> &[String] {
        &self.data.extend
    }

    /// Get the rules configuration.
    #[inline]
    pub fn rules(&self) -> &RuleConfig {
        &self.data.rules
    }

    /// Get the diagnostic level override for a rule, if configured.
    #[inline]
    pub fn severity_override(&self, rule_id: &str) -> Option<crate::diagnostics::DiagnosticLevel> {
        self.data
            .rules
            .severity
            .get(rule_id)
            .copied()
            .map(SeverityLevel::to_diagnostic_level)
    }

    /// Get the exclude patterns.
    #[inline]
    pub fn exclude(&self) -> &[String] {
        &self.data.exclude
    }

    /// Get the target tool.
    #[inline]
    pub fn target(&self) -> TargetTool {
        self.data.target
    }

    /// Get the tools list.
    #[inline]
    pub fn tools(&self) -> &[String] {
        &self.data.tools
    }

    /// Get the tool versions configuration.
    #[inline]
    pub fn tool_versions(&self) -> &ToolVersions {
        &self.data.tool_versions
    }

    /// Get the spec revisions configuration.
    #[inline]
    pub fn spec_revisions(&self) -> &SpecRevisions {
        &self.data.spec_revisions
    }

    /// Get the files configuration.
    #[inline]
    pub fn files_config(&self) -> &FilesConfig {
        &self.data.files
    }

    /// Get the per-file rule suppression overrides.
    ///
    /// Returns the raw, source-order list of `[[overrides]]` blocks as parsed
    /// from the configuration. Per-file filtering logic lives elsewhere in the
    /// pipeline; this accessor only exposes the schema.
    #[inline]
    pub fn overrides(&self) -> &[OverrideConfig] {
        &self.data.overrides
    }

    /// Get the locale, if set.
    #[inline]
    pub fn locale(&self) -> Option<&str> {
        self.data.locale.as_deref()
    }

    /// Get the maximum number of files to validate.
    #[inline]
    pub fn max_files_to_validate(&self) -> Option<usize> {
        self.data.max_files_to_validate
    }

    /// Get the raw `mcp_protocol_version` field value (without fallback logic).
    ///
    /// For the resolved version with fallback, use [`get_mcp_protocol_version()`](Self::get_mcp_protocol_version).
    #[inline]
    pub fn mcp_protocol_version_raw(&self) -> Option<&str> {
        self.data.mcp_protocol_version.as_deref()
    }

    // =========================================================================
    // Serializable Field Setters
    // =========================================================================
    //
    // All setters use `Arc::make_mut` for copy-on-write semantics. When the
    // Arc is uniquely owned (refcount == 1), the data is mutated in place
    // with no allocation. When shared, a clone is made first.
    // =========================================================================

    /// Set the severity level threshold.
    pub fn set_severity(&mut self, severity: SeverityLevel) {
        Arc::make_mut(&mut self.data).severity = severity;
    }

    /// Set the target tool.
    pub fn set_target(&mut self, target: TargetTool) {
        Arc::make_mut(&mut self.data).target = target;
    }

    /// Set the tools list.
    pub fn set_tools(&mut self, tools: Vec<String>) {
        Arc::make_mut(&mut self.data).tools = tools;
    }

    /// Get a mutable reference to the tools list.
    pub fn tools_mut(&mut self) -> &mut Vec<String> {
        &mut Arc::make_mut(&mut self.data).tools
    }

    /// Set the exclude patterns.
    ///
    /// Note: This does not validate the patterns. Call [`validate()`](Self::validate)
    /// after using this if validation is needed.
    pub fn set_exclude(&mut self, exclude: Vec<String>) {
        Arc::make_mut(&mut self.data).exclude = exclude;
    }

    /// Set the locale.
    pub fn set_locale(&mut self, locale: Option<String>) {
        Arc::make_mut(&mut self.data).locale = locale;
    }

    /// Set the maximum number of files to validate.
    pub fn set_max_files_to_validate(&mut self, max: Option<usize>) {
        Arc::make_mut(&mut self.data).max_files_to_validate = max;
    }

    /// Set the MCP protocol version (deprecated field).
    pub fn set_mcp_protocol_version(&mut self, version: Option<String>) {
        Arc::make_mut(&mut self.data).mcp_protocol_version = version;
    }

    /// Get a mutable reference to the rules configuration.
    pub fn rules_mut(&mut self) -> &mut RuleConfig {
        &mut Arc::make_mut(&mut self.data).rules
    }

    /// Get a mutable reference to the tool versions configuration.
    pub fn tool_versions_mut(&mut self) -> &mut ToolVersions {
        &mut Arc::make_mut(&mut self.data).tool_versions
    }

    /// Get a mutable reference to the spec revisions configuration.
    pub fn spec_revisions_mut(&mut self) -> &mut SpecRevisions {
        &mut Arc::make_mut(&mut self.data).spec_revisions
    }

    /// Get a mutable reference to the files configuration.
    ///
    /// Note: Mutations bypass builder validation. Call [`validate()`](Self::validate)
    /// after modifying if validation is needed.
    pub fn files_mut(&mut self) -> &mut FilesConfig {
        &mut Arc::make_mut(&mut self.data).files
    }

    // =========================================================================
    // Derived / Computed Accessors
    // =========================================================================

    /// Get the expected MCP protocol version
    ///
    /// Priority: spec_revisions.mcp_protocol > mcp_protocol_version > default
    #[inline]
    pub fn get_mcp_protocol_version(&self) -> &str {
        self.data
            .spec_revisions
            .mcp_protocol
            .as_deref()
            .or(self.data.mcp_protocol_version.as_deref())
            .unwrap_or(DEFAULT_MCP_PROTOCOL_VERSION)
    }

    /// Check if MCP protocol revision is explicitly pinned
    #[inline]
    pub fn is_mcp_revision_pinned(&self) -> bool {
        self.data.spec_revisions.mcp_protocol.is_some() || self.data.mcp_protocol_version.is_some()
    }

    /// Check if Claude Code version is explicitly pinned
    #[inline]
    pub fn is_claude_code_version_pinned(&self) -> bool {
        self.data.tool_versions.claude_code.is_some()
    }

    /// Get the pinned Claude Code version, if any
    #[inline]
    pub fn get_claude_code_version(&self) -> Option<&str> {
        self.data.tool_versions.claude_code.as_deref()
    }

    /// Get the pinned Kiro CLI version, if any
    #[inline]
    pub fn get_kiro_version(&self) -> Option<&str> {
        self.data.tool_versions.kiro.as_deref()
    }

    /// Get the pinned OpenCode version, if any
    #[inline]
    pub fn get_opencode_version(&self) -> Option<&str> {
        self.data.tool_versions.opencode.as_deref()
    }
}

#[cfg(test)]
mod tests;
