//! XML tag balance validation (XML-001..003)
//!
//! Anthropic's prompting guide recommends XML tags as structure ("Use
//! consistent, descriptive tag names", "Nest tags when content has a natural
//! hierarchy"). No tool rejects a prompt with an unbalanced tag, so these are
//! warnings: the tag still confuses which text belongs to which section.

use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, Fix},
    parsers::frontmatter::{claude_code_yaml, split_frontmatter},
    parsers::markdown::{
        XmlBalanceError, XmlTag, check_xml_balance_with_content_end, extract_xml_tags,
    },
    rules::{Validator, ValidatorMetadata},
};
use rust_i18n::t;
use std::path::Path;

const RULE_IDS: &[&str] = &["XML-001", "XML-002", "XML-003"];

/// Blank out the YAML frontmatter region (`[0, body_start)`) so the XML balance
/// check only sees the document body. Frontmatter values are structured
/// metadata (e.g. a skill `description` may legitimately contain `<placeholder>`
/// text), not body XML. Each non-newline byte becomes a space - byte length and
/// line breaks are preserved, so reported tag line/column/byte offsets stay
/// accurate. Only the frontmatter region is iterated; the body is copied as-is.
fn mask_frontmatter(content: &str, body_start: usize) -> String {
    if body_start == 0 || body_start > content.len() || !content.is_char_boundary(body_start) {
        return content.to_string();
    }
    let (front, body) = content.split_at(body_start);
    let mut result = String::with_capacity(content.len());
    for &b in front.as_bytes() {
        // front is the leading frontmatter; replacing each non-newline byte with
        // a single ASCII space keeps both byte length and line count intact.
        result.push(if b == b'\n' || b == b'\r' {
            b as char
        } else {
            ' '
        });
    }
    result.push_str(body);
    result
}

/// A leading `---`-delimited block is real YAML frontmatter (vs. Markdown
/// horizontal rules that happen to bracket a section) only if it parses as a
/// YAML mapping. Used to avoid masking non-frontmatter content. A block that
/// Claude Code recovers is frontmatter too.
fn is_yaml_frontmatter(frontmatter: &str) -> bool {
    serde_yaml::from_str::<serde_yaml::Value>(&claude_code_yaml(frontmatter))
        .map(|v| v.is_mapping())
        .unwrap_or(false)
}

pub struct XmlValidator;

fn find_unique_closing_tag_span(
    tags: &[XmlTag],
    line: usize,
    column: usize,
    name: &str,
) -> Option<(usize, usize)> {
    let mut matches = tags.iter().filter(|tag| {
        tag.is_closing && tag.line == line && tag.column == column && tag.name == name
    });
    let first = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some((first.start_byte, first.end_byte))
}

impl Validator for XmlValidator {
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

        // Early return if XML category is disabled or legacy flag is disabled
        if !config.rules().xml || !config.rules().xml_balance {
            return diagnostics;
        }

        // Skip the YAML frontmatter region: its values are metadata, not body
        // XML (e.g. a skill `description` with `<name>` placeholders). Only mask
        // a genuine closed frontmatter block that parses as a YAML mapping, so
        // Markdown horizontal rules (`---`) bracketing a section are not mistaken
        // for frontmatter and don't hide real body XML in non-frontmatter docs.
        let parts = split_frontmatter(content);
        let scan_owned;
        let scan_content: &str = if parts.has_frontmatter
            && parts.has_closing
            && parts.body_start > 0
            && is_yaml_frontmatter(&parts.frontmatter)
        {
            scan_owned = mask_frontmatter(content, parts.body_start);
            &scan_owned
        } else {
            content
        };

        let tags = extract_xml_tags(scan_content);
        let errors = check_xml_balance_with_content_end(&tags, Some(content.len()));

        for error in errors {
            match error {
                XmlBalanceError::Unclosed {
                    tag,
                    line,
                    column,
                    content_end_byte,
                    ..
                } => {
                    let rule_id = "XML-001";
                    if !config.is_rule_enabled(rule_id) {
                        continue;
                    }
                    let message = t!("rules.xml_001.message", tag = tag);
                    let suggestion = t!("rules.xml_001.suggestion", tag = tag);
                    // A text that ends its last line still does after the fix
                    let line_end = if content.ends_with('\n') { "\n" } else { "" };
                    let closing_tag = format!("</{tag}>{line_end}");

                    // Create fix: insert closing tag at content end
                    // safe=false because we can't be 100% certain where the user wants it
                    // NOTE: When multiple tags are unclosed, all fixes insert at the same position.
                    // The fix application in fixes.rs sorts by descending position, ensuring
                    // correct nesting order (later fixes applied first).
                    let fix = Fix::insert(
                        content_end_byte,
                        closing_tag,
                        t!("rules.xml_001.fix", tag = tag),
                        false,
                    );

                    let diagnostic =
                        Diagnostic::warning(path.to_path_buf(), line, column, rule_id, message)
                            .with_suggestion(suggestion)
                            .with_fix(fix);
                    diagnostics.push(diagnostic);
                }
                XmlBalanceError::Mismatch {
                    expected,
                    found,
                    line,
                    column,
                } => {
                    let rule_id = "XML-002";
                    if !config.is_rule_enabled(rule_id) {
                        continue;
                    }
                    let message = t!("rules.xml_002.message", expected = expected, found = found);
                    let suggestion = t!(
                        "rules.xml_002.suggestion",
                        found = found,
                        expected = expected
                    );

                    let mut diagnostic =
                        Diagnostic::warning(path.to_path_buf(), line, column, rule_id, message)
                            .with_suggestion(suggestion);

                    // Unsafe auto-fix: rewrite mismatched closing tag to expected closing tag.
                    if let Some((start, end)) =
                        find_unique_closing_tag_span(&tags, line, column, &found)
                    {
                        diagnostic = diagnostic.with_fix(Fix::replace(
                            start,
                            end,
                            format!("</{}>", expected),
                            format!("Replace </{}> with </{}>", found, expected),
                            false,
                        ));
                    }

                    diagnostics.push(diagnostic);
                }
                XmlBalanceError::UnmatchedClosing { tag, line, column } => {
                    let rule_id = "XML-003";
                    if !config.is_rule_enabled(rule_id) {
                        continue;
                    }
                    let message = t!("rules.xml_003.message", tag = tag);
                    let suggestion = t!("rules.xml_003.suggestion", tag = tag);

                    let mut diagnostic =
                        Diagnostic::warning(path.to_path_buf(), line, column, rule_id, message)
                            .with_suggestion(suggestion);

                    // Unsafe auto-fix: remove unmatched closing tag.
                    if let Some((start, end)) =
                        find_unique_closing_tag_span(&tags, line, column, &tag)
                    {
                        diagnostic = diagnostic.with_fix(Fix::delete(
                            start,
                            end,
                            format!("Remove unmatched closing tag </{}>", tag),
                            false,
                        ));
                    }

                    diagnostics.push(diagnostic);
                }
            }
        }

        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LintConfig;

    #[test]
    fn test_frontmatter_claude_code_recovers_is_not_body() {
        // The unquoted `: ` is invalid YAML that Claude Code still reads.
        let content =
            "---\nname: a\ndescription: Use when: asked. <example>Fix it\n---\n\n<open>\nBody\n";
        let diagnostics =
            XmlValidator.validate(Path::new("agents/a.md"), content, &LintConfig::default());
        let lines: Vec<_> = diagnostics.iter().map(|d| d.line).collect();
        assert_eq!(lines, [6], "{diagnostics:?}");
    }

    #[test]
    fn test_unclosed_tag() {
        let content = "<example>test";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert!(!diagnostics.is_empty());
    }

    #[test]
    fn test_balanced_tags() {
        let content = "<example>test</example>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert!(diagnostics.is_empty());
    }

    #[test]
    fn test_parametric_type_in_table_cell_not_flagged() {
        // Issue #798: `list<string>` in a Markdown table cell was
        // flagged as an unclosed `<string>` tag in v0.20.0. Any
        // bare lowercase primitive-type name inside `<...>` should
        // be treated as a type parameter, not XML.
        //
        // NOTE: table-cell content is not inside backticks here —
        // extract_xml_tags skips fenced code blocks and backtick
        // inline spans via scan_non_code_spans, so wrapping with
        // backticks would cause the test to pass trivially without
        // actually exercising is_likely_type_parameter.
        let content = "\
| Parameter | Type | Default |
|---|---|---|
| custom_intensifiers_en | list<string> | [] |
| keys | dict<string, int> | {} |
| refs | Vec<str> | [] |
";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());
        assert!(
            diagnostics.is_empty(),
            "parametric types should not flag; got {:?}",
            diagnostics
        );
    }

    #[test]
    fn test_lowercase_primitive_type_parameter_not_flagged() {
        // #798 root cause in inline prose. Example is OUTSIDE
        // backticks so extract_xml_tags actually sees the
        // `<int>` token and applies the heuristic.
        let content = "The list<int> parameter controls something.";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());
        assert!(
            diagnostics.is_empty(),
            "primitive type name should not flag; got {:?}",
            diagnostics
        );
    }

    #[test]
    fn test_xml_001_ignores_indented_code_block_placeholder() {
        let content = "\
Persist the resolved path to a file:

    {
      \"feature_directory\": \"<resolved feature dir>\"
    }
";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());
        assert!(
            diagnostics.is_empty(),
            "XML placeholders inside indented code blocks should not flag; got {:?}",
            diagnostics
        );
    }

    #[test]
    fn test_sized_int_type_parameter_not_flagged() {
        // Rust sized types i32, u64, f32 should be treated as type
        // parameters. Example is outside backticks so the XML
        // extractor actually scans the angle-bracket tokens.
        let content = "Works with Option<i32>, Vec<u64>, and HashMap<str, f32>.";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());
        assert!(
            diagnostics.is_empty(),
            "sized int/float types should not flag; got {:?}",
            diagnostics
        );
    }

    #[test]
    fn test_html_map_element_still_balanced() {
        // Guardrail after the #798 fix: `map` is a valid HTML5
        // element (image maps). It must NOT be on the lowercase
        // primitive allowlist — otherwise the opener would short-
        // circuit while the closer still records, triggering a
        // spurious UnmatchedClosing (XML-003).
        let content = "<map>content</map>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());
        assert!(
            diagnostics.is_empty(),
            "balanced HTML <map>...</map> must not flag; got {:?}",
            diagnostics
        );
    }

    #[test]
    fn test_genuine_unclosed_lowercase_tag_still_flagged() {
        // Guardrail: the type-parameter escape hatch is deliberately
        // narrow. `<custom>` (not a primitive, not in the allowlist,
        // and not a known HTML element) still needs to be flagged
        // because that's what the XML-balance rule is for.
        let content = "<custom>missing close";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());
        assert!(
            !diagnostics.is_empty(),
            "non-primitive unclosed tag should still flag"
        );
    }

    #[test]
    fn test_config_disabled_xml_category() {
        let mut config = LintConfig::default();
        config.rules_mut().xml = false;

        let content = "<example>test";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &config);

        assert!(diagnostics.is_empty());
    }

    #[test]
    fn test_legacy_xml_balance_flag() {
        let mut config = LintConfig::default();
        config.rules_mut().xml_balance = false;

        let content = "<example>test";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &config);

        assert!(diagnostics.is_empty());
    }

    // XML-001: Unclosed tag produces XML-001 rule ID
    #[test]
    fn test_xml_001_rule_id() {
        let content = "<example>test";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "XML-001");
        assert!(diagnostics[0].message.contains("Unclosed XML tag"));
    }

    #[test]
    fn test_xml_001_ignores_frontmatter_placeholders() {
        // Reproduces #957: `<name>`-style placeholders in a skill's frontmatter
        // `description` are metadata, not body XML, and must not trip XML-001.
        let content = "---\nname: my-skill\ndescription: Use when handling <name> or <X> placeholders\n---\nClean body.";
        let validator = XmlValidator;
        let diagnostics =
            validator.validate(Path::new("SKILL.md"), content, &LintConfig::default());
        assert!(
            diagnostics.iter().all(|d| d.rule != "XML-001"),
            "frontmatter placeholders must not trip XML-001, got: {:?}",
            diagnostics
                .iter()
                .filter(|d| d.rule == "XML-001")
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_xml_001_does_not_mask_markdown_horizontal_rules() {
        // A `---`-bracketed section that is NOT a YAML mapping (Markdown
        // horizontal rules around a heading) must not be treated as frontmatter
        // - real XML in that leading region is still balance-checked.
        let content = "---\n<thinking>unclosed\n---\nbody";
        let validator = XmlValidator;
        let diagnostics =
            validator.validate(Path::new("README.md"), content, &LintConfig::default());
        assert!(
            diagnostics.iter().any(|d| d.rule == "XML-001"),
            "unclosed tag in a non-YAML `---` block must still be flagged"
        );
    }

    #[test]
    fn test_xml_001_ignores_prose_placeholders() {
        let content = "---\nname: my-skill\ndescription: A skill\n---\n\
            Run `ssh` as: ssh <build-host> 'free -h'\n\
            Report \"Path not found: <path>\" and stop.\n";
        let validator = XmlValidator;
        let diagnostics =
            validator.validate(Path::new("SKILL.md"), content, &LintConfig::default());
        assert!(
            !diagnostics.iter().any(|d| d.rule.starts_with("XML-")),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn test_xml_001_still_flags_unclosed_tag_in_body() {
        // The mask only covers frontmatter - unclosed XML in the body is still
        // flagged, and the reported line accounts for the frontmatter offset.
        let content =
            "---\nname: my-skill\ndescription: A skill\n---\nBody with <thinking>unclosed";
        let validator = XmlValidator;
        let diagnostics =
            validator.validate(Path::new("SKILL.md"), content, &LintConfig::default());
        let xml_001: Vec<_> = diagnostics.iter().filter(|d| d.rule == "XML-001").collect();
        assert_eq!(
            xml_001.len(),
            1,
            "unclosed body tag should still be flagged"
        );
        assert_eq!(
            xml_001[0].line, 5,
            "line should reflect the frontmatter offset"
        );
    }

    // XML-002: Tag mismatch produces XML-002 rule ID
    #[test]
    fn test_xml_002_rule_id() {
        // <a><b></a></b> produces a mismatch: expected </b> but found </a>
        let content = "<outer><inner></outer></inner>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        // Find the XML-002 diagnostic
        let xml_002 = diagnostics.iter().find(|d| d.rule == "XML-002");
        assert!(xml_002.is_some(), "Expected XML-002 diagnostic");
        assert!(
            xml_002
                .unwrap()
                .message
                .contains("Expected '</inner>' but found '</outer>'")
        );
    }

    /// Crossed tags are one mistake. They used to get XML-002 for `</outer>`
    /// and XML-001 claiming `<outer>` was never closed; now XML-002 alone.
    /// A tag that really is left open is still XML-001.
    #[test]
    fn test_crossed_tags_reported_once() {
        let validator = XmlValidator;
        let crossed = validator.validate(
            Path::new("test.md"),
            "<outer><inner></outer></inner>",
            &LintConfig::default(),
        );
        let rules: Vec<_> = crossed.iter().map(|d| d.rule.as_str()).collect();
        assert_eq!(rules, ["XML-002"], "{crossed:?}");

        let open = validator.validate(
            Path::new("test.md"),
            "<a>\n<b>\n</a>\n",
            &LintConfig::default(),
        );
        let mut rules: Vec<_> = open.iter().map(|d| d.rule.as_str()).collect();
        rules.sort();
        assert_eq!(rules, ["XML-001", "XML-002"], "{open:?}");
        assert!(
            open.iter()
                .any(|d| d.rule == "XML-001" && d.message.contains("'<b>'"))
        );
    }

    // XML-003: Unmatched closing tag produces XML-003 rule ID
    #[test]
    fn test_xml_003_rule_id() {
        let content = "</orphan>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "XML-003");
        assert!(diagnostics[0].message.contains("Unmatched closing tag"));
    }

    // Test that individual rules can be disabled
    #[test]
    fn test_xml_001_can_be_disabled() {
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["XML-001".to_string()];

        let content = "<example>test";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &config);

        assert!(diagnostics.is_empty());
    }

    #[test]
    fn test_xml_002_can_be_disabled() {
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["XML-002".to_string()];

        let content = "<outer><inner></outer></inner>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &config);

        // XML-002 should be filtered out, but other errors may remain
        assert!(!diagnostics.iter().any(|d| d.rule == "XML-002"));
    }

    #[test]
    fn test_xml_003_can_be_disabled() {
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["XML-003".to_string()];

        let content = "</orphan>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &config);

        assert!(diagnostics.is_empty());
    }

    // ===== Auto-fix Tests for XML-001 =====

    #[test]
    fn test_xml_001_has_fix() {
        let content = "<example>test content";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "XML-001");
        assert!(diagnostics[0].has_fixes());

        let fix = &diagnostics[0].fixes[0];
        assert_eq!(fix.replacement, "</example>");
        assert_eq!(fix.start_byte, content.len());
        assert_eq!(fix.end_byte, content.len()); // Insertion: start == end
        assert!(!fix.safe); // Not safe, position is heuristic
    }

    #[test]
    fn test_xml_001_fix_correct_byte_position() {
        let content = "<tag>some text here";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert_eq!(diagnostics.len(), 1);
        let fix = &diagnostics[0].fixes[0];

        // After applying the fix, content should be balanced
        let mut fixed_content = content.to_string();
        fixed_content.insert_str(fix.start_byte, &fix.replacement);
        assert_eq!(fixed_content, "<tag>some text here</tag>");
    }

    #[test]
    fn test_xml_001_fix_keeps_the_final_newline() {
        let content = "# Title\n\n<tag>\nsome text here\n";
        let diagnostics =
            XmlValidator.validate(Path::new("test.md"), content, &LintConfig::default());

        let fix = &diagnostics[0].fixes[0];
        let mut fixed_content = content.to_string();
        fixed_content.insert_str(fix.start_byte, &fix.replacement);
        assert_eq!(fixed_content, format!("{content}</tag>\n"));
    }

    #[test]
    fn test_xml_001_fix_nested_tags() {
        let content = "<outer><inner>content";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        // Both tags are unclosed
        assert_eq!(diagnostics.len(), 2);

        // Each should have a fix
        for d in &diagnostics {
            assert!(d.has_fixes());
            let fix = &d.fixes[0];
            assert!(fix.is_insertion());
            // Fix position is at content end
            assert_eq!(fix.start_byte, content.len());
        }
    }

    #[test]
    fn test_xml_001_fix_nested_tags_applied() {
        let content = "<outer><inner>content";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        // Both tags are unclosed
        assert_eq!(diagnostics.len(), 2);

        // Collect fixes and sort descending by position (like fixes.rs does)
        let mut fixes: Vec<_> = diagnostics.iter().flat_map(|d| &d.fixes).collect();
        fixes.sort_by_key(|b| std::cmp::Reverse(b.start_byte));

        // Apply fixes manually (simulating apply_fixes_to_content)
        let mut result = content.to_string();
        let mut applied_count = 0;
        let mut last_start = usize::MAX;

        for fix in &fixes {
            // Skip overlapping (end > last_start)
            if fix.end_byte > last_start {
                continue;
            }
            result.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);
            last_start = fix.start_byte;
            applied_count += 1;
        }

        // Both fixes should be applied (insertions at same position are allowed)
        assert_eq!(applied_count, 2, "Expected 2 fixes to be applied");

        // Result should have both closing tags
        assert!(
            result.contains("</inner>") && result.contains("</outer>"),
            "Expected both closing tags, got: {}",
            result
        );
    }

    #[test]
    fn test_xml_001_fix_description() {
        let content = "<myTag>incomplete";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert_eq!(diagnostics.len(), 1);
        let fix = &diagnostics[0].fixes[0];
        assert!(fix.description.contains("</myTag>"));
    }

    #[test]
    fn test_xml_002_has_unsafe_fix() {
        let content = "<outer><inner></outer></inner>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        let xml_002: Vec<_> = diagnostics.iter().filter(|d| d.rule == "XML-002").collect();
        assert!(!xml_002.is_empty());
        assert!(xml_002[0].has_fixes());
        let fix = &xml_002[0].fixes[0];
        assert_eq!(fix.replacement, "</inner>");
        assert!(!fix.safe);
    }

    #[test]
    fn test_xml_003_has_unsafe_fix() {
        let content = "</orphan>";
        let validator = XmlValidator;
        let diagnostics = validator.validate(Path::new("test.md"), content, &LintConfig::default());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "XML-003");
        assert!(diagnostics[0].has_fixes());
        let fix = &diagnostics[0].fixes[0];
        assert!(fix.is_deletion());
        assert!(!fix.safe);
    }
}
