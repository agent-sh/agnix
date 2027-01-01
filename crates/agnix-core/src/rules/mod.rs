//! Validation rules

pub mod agent;
pub mod agents_md;
pub mod amp;
pub(crate) mod amp_mcp;
pub(crate) mod amp_settings;
pub mod amp_skill;
pub mod antigravity;
pub mod claude_json_spans;
pub mod claude_marketplace;
pub mod claude_mcp;
pub mod claude_md;
pub mod claude_rules;
pub mod claude_settings;
pub mod cline;
pub mod codex;
pub mod codex_agent;
#[cfg(feature = "filesystem")]
pub(crate) mod codex_chain;
pub mod codex_files;
pub mod codex_hooks;
pub mod codex_plugin;
pub mod codex_requirements;
pub(crate) mod config_json;
pub(crate) mod config_span;
pub mod copilot;
pub mod copilot_hooks;
pub mod cross_platform;
pub mod cursor;
pub mod cursor_cli;
pub mod cursor_hooks;
pub mod cursor_plugin;
pub mod gemini_agent;
pub mod gemini_command;
pub mod gemini_extension;
pub mod gemini_hooks;
pub mod gemini_ignore;
pub(crate) mod gemini_mcp;
pub mod gemini_md;
pub mod gemini_policy;
pub mod gemini_settings;
pub mod grok;
mod grok_workflow;
pub mod hooks;
pub mod imports;
pub mod kiro_agent;
pub(crate) mod kiro_engine;
pub mod kiro_hook;
pub mod kiro_hook_v3;
pub mod kiro_ignore;
pub mod kiro_mcp;
pub mod kiro_not_loaded;
pub mod kiro_permissions;
pub mod kiro_power;
pub mod kiro_review_rules;
pub mod kiro_settings;
pub mod kiro_steering;
pub mod kiro_workflow;
pub mod mcp;
pub mod mcp_servers;
pub mod omp;
pub mod opencode;
pub(crate) mod opencode_common;
pub mod opencode_files;
pub(crate) mod opencode_version;
pub mod output_style;
pub mod per_client_skill;
pub mod pi;
pub mod plugin;
pub mod project_level;
pub mod prompt;
pub mod review_md;
pub mod skill;
pub(crate) mod tool_contract;
pub(crate) mod version_pin;
pub mod windsurf;
pub mod windsurf_hooks;
pub mod xml;

use crate::{
    config::{LintConfig, PerFileLintConfig},
    diagnostics::Diagnostic,
};
use std::path::Path;

/// Shared secret-detection helper used by kiro_steering, kiro_power, kiro_mcp,
/// and kiro_hook validators. Determines whether a captured value looks like a
/// plaintext secret rather than a template/variable reference.
///
/// Returns `false` for empty values, template expressions (`${...}`, `$(...)`,
/// `{{...}}`, `<...>`), variable references (`$NAME`, `%NAME%`), placeholders
/// (`YOUR_API_KEY`, `your-token-here`, an upper-case variable name such as
/// `OPENAI_API_KEY`, `xxxxxxxx`), file paths, and values shorter than 8
/// characters (too short to be a real secret).
pub(crate) fn seems_plaintext_secret(value: &str) -> bool {
    let trimmed = value.trim_matches(|ch| ch == '"' || ch == '\'').trim();
    !trimmed.is_empty()
        && !trimmed.starts_with("${")
        && !trimmed.starts_with("$(")
        && !trimmed.starts_with("{{")
        && !trimmed.starts_with('<')
        && !trimmed.starts_with("env:")
        && trimmed.len() >= 8
        && !is_variable_reference(trimmed)
        && !is_secret_placeholder(trimmed)
        && !is_file_path(trimmed)
}

/// `$NAME...` or `%NAME%` (a shell or Windows environment variable).
fn is_variable_reference(value: &str) -> bool {
    let shell = value
        .strip_prefix('$')
        .and_then(|rest| rest.chars().next())
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    let windows = value.len() > 2
        && value.starts_with('%')
        && value[1..].find('%').is_some_and(|end| {
            end > 0
                && value[1..1 + end]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
    shell || windows
}

/// Documentation placeholders rather than real credentials.
fn is_secret_placeholder(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    let starts = [
        "your_",
        "your-",
        "your ",
        "replace",
        "change_me",
        "changeme",
        "change-me",
        "insert",
        "enter_",
        "enter-",
        "enter ",
        "put_your",
        "add_your",
        "placeholder",
        "example",
    ];
    if starts.iter().any(|p| lower.starts_with(p))
        || lower.contains("your_")
        || lower.contains("your-")
        || lower.ends_with("_here")
        || lower.ends_with("-here")
    {
        return true;
    }
    // An upper-case identifier such as OPENAI_API_KEY names a variable.
    let env_name = value.contains('_')
        && value
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    // A run of one repeated filler character: xxxxxxxx, ********, ........
    let mut chars = value.chars();
    let filler = chars.next().is_some_and(|first| {
        matches!(first, 'x' | 'X' | '*' | '.' | '#' | '0') && chars.all(|c| c == first)
    });
    env_name || filler
}

/// Absolute, home-relative or explicitly relative file paths.
fn is_file_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    value.starts_with('/')
        || value.starts_with("~/")
        || value.starts_with("./")
        || value.starts_with("../")
        || (bytes.len() > 2
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'\\' | b'/'))
}

/// Compute 1-based (line, column) from a byte offset in `content`.
///
/// Shared by kiro_steering and kiro_agent validators.
pub(crate) fn line_col_at_offset(content: &str, offset: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;

    // A byte order mark is not part of the text.
    let start = crate::span_utils::bom_len(content);
    for (idx, ch) in content[start..].char_indices() {
        if start + idx >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }

    (line, col)
}

/// Extract the short (unqualified) type name from `std::any::type_name`.
///
/// Given a fully-qualified path like `"agnix_core::rules::skill::SkillValidator"`,
/// returns `"SkillValidator"`. For generic types like `"Wrapper<foo::Bar>"`,
/// strips the generic suffix first, yielding `"Wrapper"`.
/// Falls back to the full name when no `::` separator is found.
fn short_type_name<T: ?Sized + 'static>() -> &'static str {
    let full = std::any::type_name::<T>();
    // Strip generic suffix (e.g., "Wrapper<foo::Bar>" -> "Wrapper")
    let base = full.split('<').next().unwrap_or(full);
    base.rsplit("::").next().unwrap_or(base)
}

/// Metadata for a validator, providing introspection capabilities.
///
/// Returned by [`Validator::metadata`] to expose the validator's name and
/// the set of rule IDs it can emit during validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidatorMetadata {
    /// Human-readable validator name (e.g. `"SkillValidator"`).
    pub name: &'static str,
    /// Rule IDs this validator can emit (e.g. `&["AS-001", "AS-002"]`).
    pub rule_ids: &'static [&'static str],
}

/// Trait for file validators.
///
/// Implementors define validation logic for specific file types. Each validator
/// is created by a [`ValidatorFactory`](crate::ValidatorFactory) registered in
/// the [`ValidatorRegistry`](crate::ValidatorRegistry).
///
/// The [`name()`](Validator::name) method returns a human-readable identifier
/// used for filtering via `disabled_validators` configuration. The default
/// implementation derives the name from the concrete struct name (e.g.,
/// `"SkillValidator"`).
///
/// Implementations must be `Send + Sync + 'static` - validators are cached in
/// [`ValidatorRegistry`](crate::ValidatorRegistry) and shared across threads
/// (e.g., via `Arc<ValidatorRegistry>` in the LSP server). Implementations
/// must not hold non-static references or non-thread-safe interior mutability.
pub trait Validator: Send + Sync + 'static {
    /// Validate the given file content with a per-file config view applied.
    ///
    /// New implementors should prefer overriding this method. The `config`
    /// is a [`PerFileLintConfig`] view bound to `path`, so
    /// `config.is_rule_enabled(rule_id)` returns `false` for rules
    /// disabled by any matching `[[overrides]]` block. All other
    /// [`LintConfig`] accessors are available unchanged via `Deref`.
    ///
    /// The default implementation falls back to
    /// [`validate`](Validator::validate) with the underlying
    /// `&LintConfig` (no per-file override layer). This preserves
    /// backwards compatibility for pre-existing implementors that only
    /// override `validate`: they keep compiling and running unchanged,
    /// but do not honor `[[overrides]]`. Override `validate_per_file`
    /// to opt in.
    ///
    /// **Note**: implementors must override **at least one** of
    /// [`validate`](Validator::validate) or
    /// [`validate_per_file`](Validator::validate_per_file). Overriding
    /// neither produces infinite recursion at runtime.
    fn validate_per_file(
        &self,
        path: &Path,
        content: &str,
        config: &PerFileLintConfig<'_>,
    ) -> Vec<Diagnostic> {
        // Deref coercion: &PerFileLintConfig<'_> → &LintConfig.
        self.validate(path, content, config)
    }

    /// Validate using a [`LintConfig`] directly.
    ///
    /// Default implementation: builds a [`PerFileLintConfig`] view via
    /// [`LintConfig::for_path`] and dispatches to
    /// [`validate_per_file`](Validator::validate_per_file). Production
    /// dispatch (`pipeline::validate_file*`) calls
    /// [`validate_per_file`](Validator::validate_per_file) directly so
    /// the view is constructed once per file and shared across validators.
    ///
    /// Pre-existing implementors that override this method keep working;
    /// the recommended migration is to move the body to
    /// [`validate_per_file`](Validator::validate_per_file) so the
    /// validator honors `[[overrides]]`.
    fn validate(&self, path: &Path, content: &str, config: &LintConfig) -> Vec<Diagnostic> {
        let view = config.for_path(path);
        self.validate_per_file(path, content, &view)
    }

    /// Return a short, human-readable name for this validator.
    ///
    /// Used by [`ValidatorRegistry`](crate::ValidatorRegistry) to support
    /// `disabled_validators` filtering. The default implementation extracts
    /// the unqualified struct name (e.g., `"SkillValidator"`).
    ///
    /// Override this if the auto-derived name is unsuitable (e.g., for
    /// dynamically-generated validators from plugins).
    fn name(&self) -> &'static str {
        short_type_name::<Self>()
    }

    /// Returns metadata describing this validator.
    ///
    /// The default implementation returns the validator's [`name`](Validator::name)
    /// with an empty `rule_ids` slice. Built-in validators override this to
    /// advertise the full set of rule IDs they can emit from their
    /// [`validate`](Validator::validate) method.
    ///
    /// Note: `rule_ids` covers only rules emitted directly by the validator.
    /// Project-level cross-file rules (e.g. `AGM-006`, `XP-004`..`XP-006`,
    /// `VER-001`) live in `rules::project_level` and are not attributed to any validator.
    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: self.name(),
            rule_ids: &[],
        }
    }
}

/// Trait for frontmatter types that support value range finding.
/// Both ParsedFrontmatter (copilot) and ParsedMdcFrontmatter (cursor) implement this.
pub(crate) trait FrontmatterRanges {
    fn raw_content(&self) -> &str;
    /// Return the 1-based line number of the opening `---` delimiter in the full file.
    ///
    /// This anchors frontmatter-relative line indices to absolute file positions:
    /// `find_yaml_value_range` computes `start_line() + 1 + idx` to locate the
    /// absolute line of each frontmatter key.
    fn start_line(&self) -> usize;
}

/// Return the human-readable JSON type name for a `serde_json::Value`.
pub(crate) fn json_type_name(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "boolean",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}

/// Find the byte range of a line in content (1-indexed line numbers).
/// Returns (start_byte, end_byte) including the newline character.
pub(crate) fn line_byte_range(content: &str, line_number: usize) -> Option<(usize, usize)> {
    if line_number == 0 {
        return None;
    }

    let mut current_line = 1usize;
    let mut line_start = 0usize;

    for (idx, ch) in content.char_indices() {
        if current_line == line_number && ch == '\n' {
            return Some((line_start, idx + 1));
        }
        if ch == '\n' {
            current_line += 1;
            line_start = idx + 1;
        }
    }

    if current_line == line_number {
        Some((line_start, content.len()))
    } else {
        None
    }
}

/// Compute the byte offset where frontmatter content begins - after the opening
/// `---` delimiter and its line ending. This is the correct insertion point for
/// new frontmatter keys.
///
/// Since `split_frontmatter` already advances `frontmatter_start` past the
/// newline following `---`, this function simply returns the value as-is.
/// The signature is kept for backward compatibility.
pub(crate) fn frontmatter_content_offset(_content: &str, frontmatter_start: usize) -> usize {
    frontmatter_start
}

/// True when replacing `start..end` of `content` with `replacement` leaves a
/// closed frontmatter block that parses to the original mapping with the
/// top-level `key` holding `value`, and nothing else changed (the body
/// included).
///
/// The scalar locators (`find_yaml_value_range` and the agent and skill
/// `frontmatter_value_byte_range` helpers) scan lines. They can land on a
/// nested key of the same name, on text inside a block scalar, or on the first
/// line of a value that continues on the following lines. Checking the edit
/// against the parser keeps such a fix from being offered.
pub(crate) fn frontmatter_edit_sets_key(
    content: &str,
    start: usize,
    end: usize,
    replacement: &str,
    key: &str,
    value: serde_yaml::Value,
) -> bool {
    let parts = crate::parsers::frontmatter::split_frontmatter(content);
    if !parts.has_frontmatter || !parts.has_closing {
        return false;
    }
    let Ok(mut expected) = serde_yaml::from_str::<serde_yaml::Value>(&parts.frontmatter) else {
        return false;
    };
    // An empty block parses as null; a key can still be added to it.
    if expected.is_null() {
        expected = serde_yaml::Value::Mapping(serde_yaml::Mapping::new());
    }
    let Some(mapping) = expected.as_mapping_mut() else {
        return false;
    };
    let key = serde_yaml::Value::String(key.to_string());
    // A sequence or a mapping is not one scalar to swap: replacing it whole
    // would drop its other entries.
    if mapping
        .get(&key)
        .is_some_and(|current| current.is_sequence() || current.is_mapping())
    {
        return false;
    }
    mapping.insert(key, value);
    kiro_steering::frontmatter_edit_yields(content, start, end, replacement, &expected)
}

/// The scalar value of the top-level frontmatter `key` as written on its key
/// line, quotes included: its byte range in `content`. The key is taken
/// from the top-level entries (also of a block whose keys are all indented
/// alike), so a nested key of the same name or a line inside a block scalar
/// is never it. `None` when the key is not there exactly once or its value
/// is not one scalar on the key line.
pub(crate) fn frontmatter_top_level_scalar(content: &str, key: &str) -> Option<(usize, usize)> {
    let parts = crate::parsers::frontmatter::split_frontmatter(content);
    if !parts.has_frontmatter || !parts.has_closing {
        return None;
    }
    let entries = kiro_steering::yaml_top_level_entries_indented(&parts.frontmatter);
    let mut matching = entries.iter().filter(|entry| entry.key == key);
    let entry = matching.next()?;
    if matching.next().is_some() {
        return None;
    }
    let scalar = kiro_steering::single_line_scalar_text(&parts.frontmatter, entry)?;
    let start = parts.frontmatter_start + entry.value_start;
    Some((start, start + scalar.len()))
}

/// The line of the top-level frontmatter `key`: the offset of the start of
/// the line in `content` and the indentation of the line. `None` when the
/// key is not there exactly once.
pub(crate) fn frontmatter_top_level_key_line(content: &str, key: &str) -> Option<(usize, String)> {
    let parts = crate::parsers::frontmatter::split_frontmatter(content);
    if !parts.has_frontmatter || !parts.has_closing {
        return None;
    }
    let entries = kiro_steering::yaml_top_level_entries_indented(&parts.frontmatter);
    let mut matching = entries.iter().filter(|entry| entry.key == key);
    let entry = matching.next()?;
    if matching.next().is_some() {
        return None;
    }
    let line = parts.frontmatter.get(entry.start..entry.line_end)?;
    let indent = &line[..line.len() - line.trim_start().len()];
    Some((parts.frontmatter_start + entry.start, indent.to_string()))
}

/// The edit that sets the top-level frontmatter `key` to `value`, written
/// as `text`: `(start, end, replacement)`. Every candidate is checked with
/// [`frontmatter_edit_sets_key`], so the edit changes that key and nothing
/// else.
///
/// `scanned` is the edit a line-scan locator proposes. It is used when the
/// check accepts it, so a file the scan reads correctly gets the edit it
/// always got. When the scan landed elsewhere (a nested key of the same
/// name, text in a block scalar, the key's own letters), the value is
/// located with [`frontmatter_top_level_scalar`] instead and replaced whole,
/// in the quotes it had. A string that YAML would read as another type when
/// unquoted (`123`, `true`) is written in double quotes.
pub(crate) fn frontmatter_scalar_fix(
    content: &str,
    key: &str,
    text: &str,
    value: &serde_yaml::Value,
    scanned: Option<(usize, usize, String)>,
) -> Option<(usize, usize, String)> {
    if let Some((start, end, replacement)) = scanned
        && frontmatter_edit_sets_key(content, start, end, &replacement, key, value.clone())
    {
        return Some((start, end, replacement));
    }
    let (start, end) = frontmatter_top_level_scalar(content, key)?;
    let candidates = if value.is_string() {
        match content.get(start..end)?.chars().next() {
            Some('"') => vec![format!("\"{text}\"")],
            Some('\'') => vec![format!("'{text}'")],
            _ => vec![text.to_string(), format!("\"{text}\"")],
        }
    } else {
        vec![text.to_string()]
    };
    candidates
        .into_iter()
        .find(|replacement| {
            frontmatter_edit_sets_key(content, start, end, replacement, key, value.clone())
        })
        .map(|replacement| (start, end, replacement))
}

/// The edit that adds `key: text` as the first line of the frontmatter: the
/// offset to insert at and the line, indented like the first existing key
/// (a frontmatter whose keys are all indented needs the same indentation on
/// the new line, or the block no longer parses).
///
/// `None` unless re-parsing the edited file shows the original mapping with
/// `key` holding `value` added and nothing else changed. So no line is
/// offered for a key that is already there with an empty value (a second
/// key of the same name is a YAML error), for a frontmatter in flow style,
/// or for a `text` that YAML reads as something other than `value`.
pub(crate) fn frontmatter_key_insertion(
    content: &str,
    key: &str,
    text: &str,
    value: serde_yaml::Value,
) -> Option<(usize, String)> {
    let parts = crate::parsers::frontmatter::split_frontmatter(content);
    if !parts.has_frontmatter || !parts.has_closing {
        return None;
    }
    let indent = parts
        .frontmatter
        .lines()
        .find(|line| {
            let text = line.trim_start();
            !text.is_empty() && !text.starts_with('#')
        })
        .map_or("", |line| &line[..line.len() - line.trim_start().len()]);
    let line = format!("{indent}{key}: {text}\n");
    // The splitter stops right after `---` when spaces follow it on the
    // opening line (Gemini skills allow them). The new line goes below the
    // opening line, never on it.
    let mut at = parts.frontmatter_start;
    if !content.get(..at)?.ends_with('\n') {
        let rest = content.get(at..)?;
        let line_break = rest.find('\n')?;
        if !rest[..line_break].trim().is_empty() {
            return None;
        }
        at += line_break + 1;
    }
    frontmatter_edit_sets_key(content, at, at, &line, key, value).then_some((at, line))
}

/// Find the byte range of a YAML value for a given key in frontmatter.
/// Returns the range including quotes if the value is quoted.
/// Handles `#` comments correctly (ignores them inside quotes).
pub(crate) fn find_yaml_value_range<T: FrontmatterRanges>(
    full_content: &str,
    parsed: &T,
    key: &str,
    include_quotes: bool,
) -> Option<(usize, usize)> {
    for (idx, line) in parsed.raw_content().lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(key) {
            if let Some(after_colon) = rest.trim_start().strip_prefix(':') {
                let after_colon_trimmed = after_colon.trim();

                // Handle quoted values (# inside quotes is literal, not a comment)
                let value_str = if let Some(inner) = after_colon_trimmed.strip_prefix('"') {
                    if let Some(end_quote_idx) = inner.find('"') {
                        let quoted = &after_colon_trimmed[..end_quote_idx + 2];
                        if include_quotes {
                            quoted
                        } else {
                            &quoted[1..quoted.len() - 1]
                        }
                    } else {
                        after_colon_trimmed
                    }
                } else if let Some(inner) = after_colon_trimmed.strip_prefix('\'') {
                    if let Some(end_quote_idx) = inner.find('\'') {
                        let quoted = &after_colon_trimmed[..end_quote_idx + 2];
                        if include_quotes {
                            quoted
                        } else {
                            &quoted[1..quoted.len() - 1]
                        }
                    } else {
                        after_colon_trimmed
                    }
                } else {
                    // Unquoted value: strip comments
                    after_colon_trimmed.split('#').next().unwrap_or("").trim()
                };

                if value_str.is_empty() {
                    continue;
                }
                let line_num = parsed.start_line() + 1 + idx;
                let (line_start, _) = line_byte_range(full_content, line_num)?;
                let line_content = &full_content[line_start..];
                let val_offset = line_content.find(value_str)?;
                let abs_start = line_start + val_offset;
                let abs_end = abs_start + value_str.len();
                return Some((abs_start, abs_end));
            }
        }
    }
    None
}

/// Find the byte span of a JSON string value for a unique key/value pair.
/// Returns byte positions of the inner string (without quotes).
/// Returns None if the key/value pair is not found or appears more than once (uniqueness guard).
pub(crate) fn find_unique_json_string_value_span(
    content: &str,
    key: &str,
    current_value: &str,
) -> Option<(usize, usize)> {
    crate::span_utils::find_unique_json_string_inner(content, key, current_value)
}

/// Find the closest valid value for an invalid input.
/// Returns an exact case-insensitive match first, then a substring match,
/// or None if no plausible match is found.
///
/// Uses ASCII case folding — all valid values in agnix are ASCII identifiers
/// (agent names, scope names, transport types). The 3-byte minimum for
/// substring matching uses byte length, which equals char count for ASCII.
pub(crate) fn find_closest_value<'a>(invalid: &str, valid_values: &[&'a str]) -> Option<&'a str> {
    if invalid.is_empty() {
        return None;
    }
    // Case-insensitive exact match (no allocation)
    for &v in valid_values {
        if v.eq_ignore_ascii_case(invalid) {
            return Some(v);
        }
    }
    // Substring match — require minimum 3 chars to avoid spurious matches
    if invalid.len() < 3 {
        return None;
    }
    let lower = invalid.to_ascii_lowercase();
    valid_values
        .iter()
        .find(|&&v| {
            contains_ignore_ascii_case(v.as_bytes(), lower.as_bytes())
                || contains_ignore_ascii_case(lower.as_bytes(), v.as_bytes())
        })
        .copied()
}

/// Check if `haystack` contains `needle` using ASCII case-insensitive comparison.
/// Zero allocations — operates directly on byte slices.
fn contains_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seems_plaintext_secret_ignores_references_placeholders_and_paths() {
        for value in [
            "$CONFLUENCE_API_TOKEN",
            "%GITHUB_TOKEN%",
            "${GITHUB_TOKEN}",
            "YOUR_ANTHROPIC_API_KEY",
            "your-datadog-api-key",
            "xoxb-your-token-here",
            "OPENAI_API_KEY_HERE",
            "POSTGRES_CONNECTION_STRING_ENV_VAR",
            "changeme123",
            "xxxxxxxxxx",
            "**********",
            "/Users/3fn/Documents/tokens",
            "~/.config/token",
            "./secrets/token.txt",
            "C:\\Users\\me\\token",
            "short",
        ] {
            assert!(!seems_plaintext_secret(value), "{value}");
        }
        for value in [
            "\"DeployTest!2025\"",
            "q8Zt3vWx9LmN2pRs7KdYb4Hc",
            "x7Rf2kLp9QwZ3mTn",
            "hardcoded-secret",
            "Abcdefgh_12345",
        ] {
            assert!(seems_plaintext_secret(value), "{value}");
        }
    }

    #[test]
    fn test_find_closest_value_exact_case_insensitive() {
        assert_eq!(
            find_closest_value("Stdio", &["stdio", "http", "sse"]),
            Some("stdio")
        );
        assert_eq!(
            find_closest_value("HTTP", &["stdio", "http", "sse"]),
            Some("http")
        );
    }

    #[test]
    fn test_find_closest_value_substring_match() {
        assert_eq!(
            find_closest_value("code", &["code-review", "coding-agent"]),
            Some("code-review")
        );
        assert_eq!(
            find_closest_value("coding-agent-v2", &["code-review", "coding-agent"]),
            Some("coding-agent")
        );
    }

    #[test]
    fn test_find_closest_value_no_match() {
        assert_eq!(
            find_closest_value("nonsense", &["stdio", "http", "sse"]),
            None
        );
        assert_eq!(
            find_closest_value("xyz", &["code-review", "coding-agent"]),
            None
        );
    }

    #[test]
    fn test_find_closest_value_empty_input() {
        assert_eq!(find_closest_value("", &["stdio", "http", "sse"]), None);
    }

    #[test]
    fn test_find_closest_value_exact_preferred_over_substring() {
        // "user" matches exactly, not as substring of "user-project"
        assert_eq!(
            find_closest_value("User", &["user", "project", "local"]),
            Some("user")
        );
    }

    #[test]
    fn test_find_closest_value_short_input_no_substring() {
        // Inputs shorter than 3 chars should only match exactly, not as substrings
        assert_eq!(
            find_closest_value("ss", &["stdio", "http", "sse"]),
            None,
            "2-char input should not substring-match"
        );
        assert_eq!(
            find_closest_value("a", &["coding-agent", "code-review"]),
            None,
            "1-char input should not substring-match"
        );
        // But short exact matches still work
        assert_eq!(
            find_closest_value("SS", &["stdio", "http", "ss"]),
            Some("ss"),
            "2-char exact match (case-insensitive) should still work"
        );
    }

    #[test]
    fn test_validator_metadata_default_has_empty_rule_ids() {
        struct DummyValidator;
        impl Validator for DummyValidator {
            fn validate_per_file(
                &self,
                _: &Path,
                _: &str,
                _: &PerFileLintConfig<'_>,
            ) -> Vec<Diagnostic> {
                vec![]
            }
        }
        let v = DummyValidator;
        let meta = v.metadata();
        assert_eq!(meta.name, "DummyValidator");
        assert!(meta.rule_ids.is_empty());
    }

    #[test]
    fn test_validator_metadata_custom_override() {
        const IDS: &[&str] = &["TEST-001", "TEST-002"];
        struct CustomValidator;
        impl Validator for CustomValidator {
            fn validate_per_file(
                &self,
                _: &Path,
                _: &str,
                _: &PerFileLintConfig<'_>,
            ) -> Vec<Diagnostic> {
                vec![]
            }
            fn metadata(&self) -> ValidatorMetadata {
                ValidatorMetadata {
                    name: "CustomValidator",
                    rule_ids: IDS,
                }
            }
        }
        let v = CustomValidator;
        let meta = v.metadata();
        assert_eq!(meta.name, "CustomValidator");
        assert_eq!(meta.rule_ids, &["TEST-001", "TEST-002"]);
    }

    #[test]
    fn test_validator_metadata_is_copy() {
        let meta = ValidatorMetadata {
            name: "Test",
            rule_ids: &["R-001"],
        };
        let copy = meta;
        assert_eq!(meta, copy);
    }
}
