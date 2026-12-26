//! Where a finding starts on its line. Every rule counts characters, from 1.

use agnix_core::{LintConfig, ValidatorRegistry, validate_content};
use std::path::Path;

/// A two-byte letter and an emoji: a byte, a UTF-16 unit and a character give
/// three different columns after it.
const BEFORE: &str = "\u{e9} \u{1F600} ";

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

#[test]
fn markdown_rules_count_characters() {
    let cases = [
        ("CLAUDE.md", "XML-003", "</example>"),
        ("CLAUDE.md", "CC-MEM-001", "@missing.md"),
        ("AGENTS.md", "XP-003", "/Users/jane/notes"),
        (
            ".claude/skills/demo/SKILL.md",
            "XP-SK-004",
            "scripts\\run.py",
        ),
    ];
    assert_columns(&cases.map(|(name, rule, marked)| {
        let front = "---\nname: demo\ndescription: Use when testing columns\n---\n";
        let front = if name.ends_with("SKILL.md") {
            front
        } else {
            ""
        };
        let text = format!("{front}# Project\n\n{BEFORE}{marked} now\n");
        (name, text, rule, marked)
    }));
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

/// `serde_json` counts the bytes of the line in a syntax error.
#[test]
fn json_rules_count_characters() {
    let syntax_error = format!("{{\n  \"note\": \"{BEFORE}\" x\n}}\n");
    let version =
        format!("{{\"note\": \"{BEFORE}\", \"jsonrpc\": \"1.0\", \"mcpServers\": {{}}}}\n");
    assert_columns(&[
        (".mcp.json", version, "MCP-001", "\"jsonrpc\""),
        (".gemini/settings.json", syntax_error.clone(), "GM-009", "x"),
        (".codex/hooks.json", syntax_error, "CDX-HK-000", "x"),
    ]);
}

/// Editors do not show a byte order mark, and SARIF says that positions do not
/// depend on it.
#[test]
fn a_byte_order_mark_does_not_count() {
    let registry = ValidatorRegistry::with_defaults();
    let mut wrong = Vec::new();
    for (name, rule, marked) in [
        ("CLAUDE.md", "XML-003", "</example>"),
        ("CLAUDE.md", "CC-MEM-001", "@missing.md"),
        ("AGENTS.md", "XP-003", "/Users/jane/notes"),
        (".codex/config.toml", "CDX-000", "= ="),
    ] {
        let column = |mark: &str| {
            let text = format!("{mark}note {marked} now\n");
            validate_content(Path::new(name), &text, &LintConfig::default(), &registry)
                .into_iter()
                .filter(|diagnostic| diagnostic.rule == rule && diagnostic.line == 1)
                .map(|diagnostic| diagnostic.column)
                .collect::<Vec<_>>()
        };
        let plain = column("");
        assert!(plain.iter().any(|&column| column > 1), "{rule}: {plain:?}");
        if column("\u{FEFF}") != plain {
            wrong.push(format!("{rule}: {:?}, not {plain:?}", column("\u{FEFF}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
