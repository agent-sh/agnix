use agnix_core::{Diagnostic, LintConfig, ValidatorRegistry, validate_content, validate_project};
use std::path::Path;

fn lint(path: &str, content: &str, rule: &str) -> Vec<Diagnostic> {
    validate_content(
        Path::new(path),
        content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .filter(|d| d.rule == rule)
    .collect()
}

fn skill(fields: &str, body: &str) -> String {
    format!("---\nname: probe\ndescription: Use when checking examples.\n{fields}\n---\n{body}\n")
}

#[test]
fn scoped_grants_and_delegation() {
    let fields = "allowed-tools: Bash(git:*) Bash(uv:*) Bash(uvx:*) Read Grep";
    let body = "Read the file.\n~~~bash\nuv run example.py\n~~~\nThen `uvx check`.";
    let path = ".claude/skills/probe/SKILL.md";
    let hits = lint(path, &skill(fields, body), "CC-SK-036");
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().any(|d| d.message.contains("git")));
    assert!(hits.iter().any(|d| d.message.contains("Grep")));
    assert!(
        lint(
            path,
            &skill(&format!("{fields}\ncontext: fork"), body),
            "CC-SK-036"
        )
        .is_empty()
    );
    assert!(lint(path, &skill(fields, "Delegate to a subagent."), "CC-SK-036").is_empty());
}

#[test]
fn nested_bundle() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("skills/probe");
    for f in [
        "references/sub/deep.md",
        "scripts/lib/helper.sh",
        "scripts/__pycache__/helper.cpython-312.pyc",
        "references/sub/README.md",
        "references/sub/linked.md",
    ] {
        let file = dir.join(f);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "~~~bash\nhello\n").unwrap();
    }
    std::fs::write(
        dir.join("SKILL.md"),
        skill("", "See references/sub/linked.md"),
    )
    .unwrap();
    let result = validate_project(root.path(), &LintConfig::default()).unwrap();
    let hits: Vec<_> = result
        .diagnostics
        .iter()
        .filter(|d| d.rule == "AS-023")
        .collect();
    assert_eq!(hits.len(), 2);
    for f in ["references/sub/deep.md", "scripts/lib/helper.sh"] {
        assert!(hits.iter().any(|d| d.message.contains(f)));
    }
    assert!(
        result
            .diagnostics
            .iter()
            .any(|d| d.rule == "AS-028" && d.file.ends_with("sub/deep.md"))
    );
}

#[test]
fn pi_names_are_case_sensitive() {
    let text = skill(
        "allowed-tools: read bash powershell edit write grep find ls Read imaginary",
        "Example",
    );
    assert_eq!(
        lint(".pi/agent/skills/probe/SKILL.md", &text, "PI-SK-001").len(),
        2
    );
    assert!(lint("skills/probe/SKILL.md", &text, "PI-SK-001").is_empty());
}

#[test]
fn stale_suppressions() {
    let text = "<!-- agnix-disable-next-line AS-007 -->\nText\n<!-- agnix: noqa: AS-999 -->\n<!-- agnix-disable AS-002, NOT-001 -->\n~~~\n<!-- agnix-disable BAD-001 -->\n~~~\n";
    let hits = lint("AGENTS.md", text, "XP-011");
    assert_eq!(hits.len(), 3);
    assert!(
        hits.iter()
            .any(|d| d.line == 1 && d.message.contains("AS-002"))
    );
    assert!(
        hits.iter()
            .any(|d| d.line == 3 && d.message.contains("AS-999"))
    );
}

#[test]
fn open_skill_fence() {
    let hits = lint("SKILL.md", &skill("", "~~~rust\nexample"), "AS-028");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].line, 6);
    assert!(hits[0].fixes.is_empty());
    assert!(lint("SKILL.md", &skill("", "~~~rust\nexample\n~~~"), "AS-028").is_empty());
}

#[test]
fn unknown_owner_is_not_claude() {
    let text = skill("allowed-tools: read", "Example");
    for path in [".omp/skills/probe/SKILL.md", ".other/skills/probe/SKILL.md"] {
        assert!(lint(path, &text, "CC-SK-008").is_empty());
        assert!(!lint(path, "No frontmatter\n", "AS-001").is_empty());
    }
    assert_eq!(lint("skills/probe/SKILL.md", &text, "CC-SK-008").len(), 1);
}

#[test]
fn missing_newline() {
    let hits = lint("AGENTS.md", "Café", "XP-010");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].fixes[0].replacement, "\n");
    assert!(hits[0].fixes[0].safe);
    for text in ["", "Text\n", "Text\r\n", "Text\n\n"] {
        assert!(lint("AGENTS.md", text, "XP-010").is_empty());
    }
    assert!(lint(".mcp.json", "{}", "XP-010").is_empty());
}

#[test]
fn hidden_project_is_not_a_client() {
    let mut config = LintConfig::default();
    config.set_root_dir(".dotfiles".into());
    config.set_tools(vec!["claude-code".into()]);
    let registry = ValidatorRegistry::with_defaults();
    let text = skill("allowed-tools: read", "Example");
    for (path, expected) in [
        (".dotfiles/skills/probe/SKILL.md", true),
        (".dotfiles/.omp/skills/probe/SKILL.md", false),
    ] {
        let hits = validate_content(Path::new(path), &text, &config, &registry);
        assert_eq!(
            hits.iter().any(|d| d.rule == "CC-SK-008"),
            expected,
            "{path}"
        );
    }
}
