//! Where a finding starts on its line. Columns start at 1.

use agnix_core::{LintConfig, ValidatorRegistry, validate_content};
use std::path::Path;

/// Where `rule` reports in `text`, and where `marked` starts.
type Case<'a> = (&'a str, String, &'a str, &'a str);

/// Check that each rule starts at its marked text.
fn assert_columns(cases: &[Case]) {
    let registry = ValidatorRegistry::with_defaults();
    let mut wrong = Vec::new();
    for (name, text, rule, marked) in cases {
        let at = text.find(marked).unwrap();
        let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let expected = (
            text[..at].matches('\n').count() + 1,
            text[line_start..at].chars().count() + 1,
        );
        let found = validate_content(Path::new(name), text, &LintConfig::default(), &registry);
        let positions: Vec<_> = found
            .iter()
            .map(|diagnostic| (diagnostic.rule.as_str(), diagnostic.line, diagnostic.column))
            .collect();
        if !positions.contains(&(rule, expected.0, expected.1)) {
            wrong.push(format!(
                "{rule} in {name}: expected {expected:?}, got {positions:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An unknown frontmatter key starts at column 1, like any other finding at the
/// start of a line.
#[test]
fn frontmatter_keys_start_at_column_one() {
    let cases = [
        (".github/instructions/a.instructions.md", "COP-004"),
        (".github/agents/a.agent.md", "COP-008"),
        (".github/prompts/a.prompt.md", "COP-014"),
        (".claude/rules/a.md", "CC-MEM-012"),
        (".claude/output-styles/a.md", "CC-OS-003"),
        (".cursor/rules/a.mdc", "CUR-005"),
    ];
    assert_columns(&cases.map(|(name, rule)| {
        let text = "---\ndescription: Rules\nunheard_of: 1\n---\n# Rules\n".to_string();
        (name, text, rule, "unheard_of")
    }));
}
