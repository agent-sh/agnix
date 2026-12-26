//! `.claude/output-styles/*.md` frontmatter validation rules
//!
//! Validates output-style files added in Claude Code v2.1.94. Spec:
//! https://code.claude.com/docs/en/output-styles (verified 2026-04-22)
//!
//! - CC-OS-001 (LOW)    : description absent or whitespace-only
//! - CC-OS-002 (HIGH)   : keep-coding-instructions present but not a YAML bool
//! - CC-OS-003 (MEDIUM) : unknown top-level frontmatter key
//! - CC-OS-004 (MEDIUM) : body after closing `---` is empty/whitespace-only
//! - CC-OS-006 (HIGH)   : invalid output-style frontmatter syntax (YAML parse error)
//!
//! All rules are non-autofix except CC-OS-002, which safely unwraps an exact
//! quoted `true`/`false`. Other wrong types stay diagnostics without a fix.

use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, Fix},
    rules::{Validator, ValidatorMetadata},
    schemas::output_style::parse_frontmatter,
};
use std::path::Path;

const RULE_IDS: &[&str] = &[
    "CC-OS-001",
    "CC-OS-002",
    "CC-OS-003",
    "CC-OS-004",
    "CC-OS-006",
];

/// Adapter so CC-OS-002 can reuse `find_yaml_value_range` on output-style frontmatter.
struct OutputStyleFrontmatter<'a> {
    raw: &'a str,
}

impl crate::rules::FrontmatterRanges for OutputStyleFrontmatter<'_> {
    fn raw_content(&self) -> &str {
        self.raw
    }

    fn start_line(&self) -> usize {
        1
    }
}

/// Treat the line-range helper as a candidate locator: accept its edit only
/// when reparsing proves that exactly the root boolean changes. This rejects
/// nested/block-scalar decoys, duplicate maps, aliases, and quoted-key ambiguity.
fn quoted_yaml_boolean_span(content: &str, raw: &str, quoted: &str) -> Option<(usize, usize)> {
    if !matches!(quoted, "true" | "false") {
        return None;
    }
    let mut expected: serde_yaml::Value = serde_yaml::from_str(raw).ok()?;
    let key = serde_yaml::Value::String("keep-coding-instructions".into());
    let target = expected.as_mapping_mut()?.get_mut(&key)?;
    if target.as_str() != Some(quoted) {
        return None;
    }
    *target = serde_yaml::Value::Bool(quoted == "true");
    let (start, end) = crate::rules::find_yaml_value_range(
        content,
        &OutputStyleFrontmatter { raw },
        "keep-coding-instructions",
        true,
    )?;
    let candidate = content.get(start..end)?;
    if candidate != format!("\"{quoted}\"") && candidate != format!("'{quoted}'") {
        return None;
    }
    let mut fixed = content.to_owned();
    fixed.replace_range(start..end, quoted);
    let fixed_frontmatter = parse_frontmatter(&fixed)?;
    let actual: serde_yaml::Value = serde_yaml::from_str(&fixed_frontmatter.raw).ok()?;
    (actual == expected).then_some((start, end))
}

pub struct OutputStyleValidator;

/// Human-readable type name for a `serde_yaml::Value`.
fn yaml_type_name(v: &serde_yaml::Value) -> &'static str {
    match v {
        serde_yaml::Value::Null => "null",
        serde_yaml::Value::Bool(_) => "boolean",
        serde_yaml::Value::Number(_) => "number",
        serde_yaml::Value::String(_) => "string",
        serde_yaml::Value::Sequence(_) => "sequence",
        serde_yaml::Value::Mapping(_) => "mapping",
        serde_yaml::Value::Tagged(_) => "tagged",
    }
}

impl Validator for OutputStyleValidator {
    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: self.name(),
            rule_ids: RULE_IDS,
        }
    }

    fn validate_per_file(
        &self,
        path: &Path,
        content: &str,
        config: &PerFileLintConfig<'_>,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();

        // Path guard: only validate .claude/output-styles/*.md files
        let parent = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str());
        let grandparent = path
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str());

        if parent != Some("output-styles") || grandparent != Some(".claude") {
            return diagnostics;
        }

        // Parse frontmatter; if absent there is nothing to validate.
        let parsed = match parse_frontmatter(content) {
            Some(p) => p,
            None => return diagnostics,
        };

        // CC-OS-006: surface YAML parse errors before per-rule checks.
        if let Some(ref parse_error) = parsed.parse_error {
            if config.is_rule_enabled("CC-OS-006") {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        parsed.start_line,
                        0,
                        "CC-OS-006",
                        rust_i18n::t!("rules.cc_os_006.message", error = parse_error.as_str()),
                    )
                    .with_suggestion(rust_i18n::t!("rules.cc_os_006.suggestion")),
                );
            }
            return diagnostics;
        }

        let schema = match parsed.schema.as_ref() {
            Some(s) => s,
            None => return diagnostics,
        };

        // CC-OS-001: description absent or whitespace-only (LOW)
        if config.is_rule_enabled("CC-OS-001") {
            let missing = match schema.description.as_deref() {
                None => true,
                Some(s) => s.trim().is_empty(),
            };
            if missing {
                diagnostics.push(
                    Diagnostic::info(
                        path.to_path_buf(),
                        parsed.start_line,
                        0,
                        "CC-OS-001",
                        "Output style is missing a `description` field"
                            .to_string(),
                    )
                    .with_suggestion(
                        "Add `description: <one-sentence summary>` so the /config picker can label this style.",
                    ),
                );
            }
        }

        // CC-OS-002: keep-coding-instructions must be a YAML boolean (HIGH)
        if config.is_rule_enabled("CC-OS-002") {
            if let Some(v) = schema.keep_coding_instructions.as_ref() {
                if v.as_bool().is_none() {
                    let mut diagnostic = Diagnostic::error(
                        path.to_path_buf(),
                        parsed.start_line,
                        0,
                        "CC-OS-002",
                        format!(
                            "`keep-coding-instructions` must be a boolean (true/false); got {}",
                            yaml_type_name(v)
                        ),
                    )
                    .with_suggestion(
                        "Use `keep-coding-instructions: true` or `keep-coding-instructions: false`.",
                    );

                    if let Some(quoted) = v.as_str()
                        && let Some((start, end)) =
                            quoted_yaml_boolean_span(content, &parsed.raw, quoted)
                    {
                        diagnostic = diagnostic.with_fix(Fix::replace(
                            start,
                            end,
                            quoted,
                            rust_i18n::t!("rules.boolean_unwrap.yaml_fix", value = quoted),
                            false,
                        ));
                    }

                    diagnostics.push(diagnostic);
                }
            }
        }

        // CC-OS-003: unknown top-level frontmatter key (MEDIUM)
        if config.is_rule_enabled("CC-OS-003") {
            for unknown in &parsed.unknown_keys {
                // "`force-for-plugin` | Plugin output styles only": this
                // validator sees only .claude/output-styles/, where the key
                // has no effect.
                let (message, suggestion) = if unknown.key == "force-for-plugin" {
                    (
                        rust_i18n::t!("rules.cc_os_003.plugin_only_message"),
                        rust_i18n::t!("rules.cc_os_003.plugin_only_suggestion"),
                    )
                } else {
                    (
                        rust_i18n::t!("rules.cc_os_003.message", key = unknown.key.as_str()),
                        rust_i18n::t!("rules.cc_os_003.suggestion"),
                    )
                };
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        unknown.line,
                        unknown.column,
                        "CC-OS-003",
                        message,
                    )
                    .with_suggestion(suggestion),
                );
            }
        }

        // CC-OS-004: empty/whitespace-only body (MEDIUM)
        if config.is_rule_enabled("CC-OS-004") && parsed.body_is_empty {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    parsed.start_line,
                    0,
                    "CC-OS-004",
                    rust_i18n::t!("rules.cc_os_004.message"),
                )
                .with_suggestion(rust_i18n::t!("rules.cc_os_004.suggestion")),
            );
        }

        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LintConfig;
    use crate::diagnostics::DiagnosticLevel;

    fn validate(content: &str) -> Vec<Diagnostic> {
        OutputStyleValidator.validate(
            Path::new(".claude/output-styles/concise.md"),
            content,
            &LintConfig::default(),
        )
    }

    fn validate_with_config(content: &str, config: &LintConfig) -> Vec<Diagnostic> {
        OutputStyleValidator.validate(
            Path::new(".claude/output-styles/concise.md"),
            content,
            config,
        )
    }

    // ===== Path guard =====

    #[test]
    fn test_wrong_path_no_diagnostics() {
        let validator = OutputStyleValidator;
        let content = "---\nfoo: bar\n---\n";
        // Wrong subdirectory - .claude/rules/ not .claude/output-styles/
        let diagnostics = validator.validate(
            Path::new(".claude/rules/concise.md"),
            content,
            &LintConfig::default(),
        );
        assert!(diagnostics.is_empty());

        // Wrong grandparent
        let diagnostics = validator.validate(
            Path::new("some/output-styles/concise.md"),
            content,
            &LintConfig::default(),
        );
        assert!(diagnostics.is_empty());
    }

    // ===== CC-OS-001 =====

    #[test]
    fn test_cc_os_001_missing_description() {
        let content = "---\nname: Concise\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-001")
            .collect();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].level, DiagnosticLevel::Info);
    }

    #[test]
    fn test_cc_os_001_whitespace_description() {
        let content = "---\nname: Concise\ndescription: \"   \"\n---\nBody";
        let diagnostics = validate(content);
        assert!(diagnostics.iter().any(|d| d.rule == "CC-OS-001"));
    }

    #[test]
    fn test_cc_os_001_present_description() {
        let content = "---\nname: Concise\ndescription: Short replies\n---\nBody";
        let diagnostics = validate(content);
        assert!(!diagnostics.iter().any(|d| d.rule == "CC-OS-001"));
    }

    // ===== CC-OS-002 =====

    #[test]
    fn test_cc_os_002_string_value() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: \"yes\"\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-002")
            .collect();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].level, DiagnosticLevel::Error);
        assert!(hits[0].message.contains("string"));
    }

    #[test]
    fn test_cc_os_002_number_value() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: 1\n---\nBody";
        let diagnostics = validate(content);
        assert!(diagnostics.iter().any(|d| d.rule == "CC-OS-002"));
    }

    #[test]
    fn test_cc_os_002_null_value() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: null\n---\nBody";
        let diagnostics = validate(content);
        assert!(diagnostics.iter().any(|d| d.rule == "CC-OS-002"));
    }

    #[test]
    fn test_cc_os_002_bool_value_ok() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: true\n---\nBody";
        let diagnostics = validate(content);
        assert!(!diagnostics.iter().any(|d| d.rule == "CC-OS-002"));
    }

    #[test]
    fn test_cc_os_002_no_autofix() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: \"yes\"\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-002")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(!hits[0].has_fixes());
    }

    #[test]
    fn test_cc_os_002_quoted_boolean_roundtrip() {
        for quoted in ["\"true\"", "\"false\"", "'true'", "'false'"] {
            for newline in ["\n", "\r\n"] {
                let content = format!("---\nname: é\ndescription: y\nkeep-coding-instructions: {quoted} # keep comment\n---\nBody\n").replace('\n', newline);
                let diagnostics = validate(&content);
                let hit = diagnostics.iter().find(|d| d.rule == "CC-OS-002").unwrap();
                assert_eq!(hit.fixes.len(), 1);
                let fix = &hit.fixes[0];
                assert!(!fix.safe);
                let mut fixed = content.clone();
                fixed.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);
                let mut expected: serde_yaml::Value =
                    serde_yaml::from_str(&parse_frontmatter(&content).unwrap().raw).unwrap();
                expected["keep-coding-instructions"] =
                    serde_yaml::Value::Bool(quoted.contains("true"));
                let actual: serde_yaml::Value =
                    serde_yaml::from_str(&parse_frontmatter(&fixed).unwrap().raw).unwrap();
                assert_eq!(actual, expected);
                assert!(fixed.contains("# keep comment"));
                assert!(!validate(&fixed).iter().any(|d| d.rule == "CC-OS-002"));
            }
        }
    }

    #[test]
    fn test_cc_os_002_refuses_decoys_and_duplicate_maps() {
        for raw in [
            "extra:\n  keep-coding-instructions: \"true\"\nkeep-coding-instructions: \"true\"",
            "description: |\n  keep-coding-instructions: \"true\"\nkeep-coding-instructions: \"true\"",
            "description: |\n  keep-coding-instructions: \"true\"\n\"keep-coding-instructions\": \"true\"",
            "keep-coding-instructions: \"true\"\n\"keep-coding-instructions\": \"true\"",
            "extra: {}\nextra: {}\nkeep-coding-instructions: \"true\"",
            "\"keep-coding-instructions\": \"true\"",
            "\"keep-coding-instructi\\u006fns\": \"true\"",
            "keep-coding-instructions: &flag \"true\"\nextra: *flag",
        ] {
            let content = format!("---\n{raw}\n---\nBody");
            assert!(
                quoted_yaml_boolean_span(&content, raw, "true").is_none(),
                "{raw}"
            );
            assert!(
                validate(&content)
                    .iter()
                    .filter(|d| d.rule == "CC-OS-002")
                    .all(|d| !d.has_fixes()),
                "{raw}"
            );
        }
    }

    #[test]
    fn test_cc_os_002_quoted_true_has_unsafe_unwrap() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: \"true\"\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-002")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].has_fixes());
        let fix = &hits[0].fixes[0];
        assert!(!fix.safe);
        assert_eq!(fix.replacement, "true");
        assert_eq!(content.get(fix.start_byte..fix.end_byte), Some("\"true\""));
    }

    #[test]
    fn test_cc_os_002_quoted_false_has_unsafe_unwrap() {
        let content =
            "---\nname: X\ndescription: y\nkeep-coding-instructions: \"false\"\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-002")
            .collect();
        assert_eq!(hits.len(), 1);
        let fix = &hits[0].fixes[0];
        assert!(!fix.safe);
        assert_eq!(fix.replacement, "false");
        assert_eq!(content.get(fix.start_byte..fix.end_byte), Some("\"false\""));
    }

    #[test]
    fn test_cc_os_002_number_has_no_fix() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: 1\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-002")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(!hits[0].has_fixes());
    }

    // ===== CC-OS-003 =====

    #[test]
    fn test_cc_os_003_unknown_key() {
        let content = "---\nname: X\ndescription: y\nfoo: bar\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-003")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].message.contains("foo"));
    }

    #[test]
    fn test_cc_os_003_known_keys_ok() {
        let content = "---\nname: X\ndescription: y\nkeep-coding-instructions: false\n---\nBody";
        let diagnostics = validate(content);
        assert!(!diagnostics.iter().any(|d| d.rule == "CC-OS-003"));
    }

    #[test]
    fn test_cc_os_003_no_autofix() {
        let content = "---\nname: X\ndescription: y\nfoo: bar\n---\nBody";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-003")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(!hits[0].has_fixes(), "CC-OS-003 must not auto-fix");
    }

    // ===== CC-OS-004 =====

    #[test]
    fn test_cc_os_004_empty_body() {
        let content = "---\nname: X\ndescription: y\n---\n\n   \n";
        let diagnostics = validate(content);
        assert!(diagnostics.iter().any(|d| d.rule == "CC-OS-004"));
    }

    #[test]
    fn test_cc_os_004_no_body_lines_at_all() {
        let content = "---\nname: X\ndescription: y\n---\n";
        let diagnostics = validate(content);
        assert!(diagnostics.iter().any(|d| d.rule == "CC-OS-004"));
    }

    #[test]
    fn test_cc_os_004_non_empty_body_ok() {
        let content = "---\nname: X\ndescription: y\n---\nReal instructions.";
        let diagnostics = validate(content);
        assert!(!diagnostics.iter().any(|d| d.rule == "CC-OS-004"));
    }

    // ===== CC-OS-005 (retired) =====

    #[test]
    fn test_retired_cc_os_005_absent() {
        let content = format!("---\nname: {}\ndescription: d\n---\nBody", "a".repeat(80));
        assert!(!validate(&content).iter().any(|d| d.rule == "CC-OS-005"));
    }

    #[test]
    fn test_cc_os_003_force_for_plugin_is_plugin_only() {
        let content = "---\nname: X\ndescription: y\nforce-for-plugin: true\n---\nBody";
        let hits: Vec<_> = validate(content)
            .into_iter()
            .filter(|d| d.rule == "CC-OS-003")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].message.contains("plugin"), "{}", hits[0].message);
    }

    // ===== CC-OS-006 =====

    #[test]
    fn test_cc_os_006_unclosed_frontmatter() {
        let content = "---\nname: X\ndescription: y";
        let diagnostics = validate(content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-OS-006")
            .collect();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].level, DiagnosticLevel::Error);
        assert!(hits[0].message.contains("missing closing ---"));
    }

    #[test]
    fn test_cc_os_006_invalid_yaml() {
        // Tab-indented sequence is invalid YAML
        let content = "---\nname: X\nkey:\n\t- bad\n---\nBody";
        let diagnostics = validate(content);
        assert!(diagnostics.iter().any(|d| d.rule == "CC-OS-006"));
    }

    /// Claude Code 2.1.358 finds this style by its `name`, so it read the
    /// frontmatter: it quotes the value that holds `: ` and parses again.
    #[test]
    fn test_cc_os_006_value_claude_recovers_is_not_a_parse_error() {
        let content =
            "---\nname: X\ndescription: Use when: asked\nkeep-coding-instructions: 1\n---\nBody";
        let rules: Vec<_> = validate(content).into_iter().map(|d| d.rule).collect();
        assert!(!rules.iter().any(|r| r == "CC-OS-006"), "{rules:?}");
        assert!(rules.iter().any(|r| r == "CC-OS-002"), "{rules:?}");
    }

    #[test]
    fn test_cc_os_006_does_not_use_cc_os_002() {
        // Parse-error path must use CC-OS-006, not the overloaded CC-OS-002.
        let content = "---\nname: X";
        let diagnostics = validate(content);
        assert!(!diagnostics.iter().any(|d| d.rule == "CC-OS-002"));
        assert!(diagnostics.iter().any(|d| d.rule == "CC-OS-006"));
    }

    // ===== Per-rule disable =====

    #[test]
    fn test_config_disabled_specific_rules() {
        let rules = [
            "CC-OS-001",
            "CC-OS-002",
            "CC-OS-003",
            "CC-OS-004",
            "CC-OS-006",
        ];

        // Triggers CC-OS-001..004 (non-bool keep, unknown key, empty body).
        // CC-OS-005 (name length) is retired: the docs state no limit.
        let content_005 =
            "---\nname: x\nkeep-coding-instructions: \"yes\"\nfoo: bar\n---\n   \n".to_string();
        // Triggers CC-OS-006 only (unclosed frontmatter)
        let content_006 = "---\nname: x".to_string();

        for rule in rules {
            let mut config = LintConfig::default();
            config.rules_mut().disabled_rules = vec![rule.to_string()];

            let content = if rule == "CC-OS-006" {
                &content_006
            } else {
                &content_005
            };
            let diagnostics = validate_with_config(content, &config);
            assert!(
                !diagnostics.iter().any(|d| d.rule == rule),
                "Rule {} should be disabled but was emitted",
                rule
            );
        }
    }

    // ===== Combined / valid =====

    #[test]
    fn test_valid_output_style_no_issues() {
        let content = "---\nname: Concise\ndescription: Short replies\nkeep-coding-instructions: true\n---\nBe brief and direct.";
        let diagnostics = validate(content);
        assert!(
            diagnostics.is_empty(),
            "Expected no diagnostics, got: {:?}",
            diagnostics
        );
    }

    #[test]
    fn test_no_frontmatter_no_diagnostics() {
        let content = "# Just markdown\n\nNo frontmatter here.";
        let diagnostics = validate(content);
        assert!(diagnostics.is_empty());
    }
}
