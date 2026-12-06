//! Auto-fix audit: every fix that was located from a line scan, a fallback
//! line or a text search is applied here on an input where that location is
//! wrong (class A) or where the edit covers only part of a construct
//! (class B), and on the plain input where the fix must still be offered.
//!
//! A test names the rule, applies the rule's fixes (safe and unsafe) through
//! the same code path as `agnix --fix-unsafe`, and compares the resulting text.
//! `None` means the rule reported and offered no fix.

use agnix_core::{
    Diagnostic, FileSystem, FileType, LintConfig, MockFileSystem, ValidatorRegistry,
    apply_fixes_with_fs, detect_file_type,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Apply every fix that `rule` offers on `content`. `None` when the rule
/// reports without a fix; panics when the rule does not report at all.
fn fixed(path: &str, content: &str, rule: &str) -> Option<String> {
    let file = Path::new(path);
    let file_type = detect_file_type(file);
    assert_ne!(file_type, FileType::Unknown, "{path} has no file type");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    for validator in registry.validators_for(file_type) {
        diagnostics.extend(validator.validate(file, content, &config));
    }
    let reported: Vec<String> = diagnostics.iter().map(|d| d.rule.clone()).collect();
    let diagnostics: Vec<Diagnostic> = diagnostics
        .into_iter()
        .filter(|d| d.rule == rule)
        .map(|mut d| {
            d.file = PathBuf::from(path);
            d
        })
        .collect();
    assert!(
        !diagnostics.is_empty(),
        "{rule} did not report on {path}; reported: {reported:?}\n{content}"
    );
    if diagnostics.iter().all(|d| !d.has_fixes()) {
        return None;
    }
    let fs = Arc::new(MockFileSystem::new());
    fs.add_file(path, content);
    let shared: Arc<dyn FileSystem> = Arc::clone(&fs) as Arc<dyn FileSystem>;
    apply_fixes_with_fs(&diagnostics, false, false, Some(shared)).unwrap();
    Some(fs.read_to_string(file).unwrap())
}

fn assert_json(text: &str) {
    serde_json::from_str::<serde_json::Value>(text)
        .unwrap_or_else(|error| panic!("not valid JSON ({error}):\n{text}"));
}

// ---------------------------------------------------------------------------
// CC-MEM-012: unknown frontmatter key of a .claude/rules file
// ---------------------------------------------------------------------------

const CLAUDE_RULE: &str = ".claude/rules/style.md";

#[test]
fn cc_mem_012_removes_a_block_scalar_with_its_lines() {
    // Before: only the `notes: |` line went, and the two indented lines
    // were left under `paths`, which no longer parsed.
    let content = "---\npaths: \"src/**\"\nnotes: |\n  first\n  second\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_RULE, content, "CC-MEM-012").as_deref(),
        Some("---\npaths: \"src/**\"\n---\nBody\n")
    );
}

#[test]
fn cc_mem_012_removes_a_list_at_the_key_indentation() {
    let content = "---\nowners:\n- alice\n- bob\npaths: \"src/**\"\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_RULE, content, "CC-MEM-012").as_deref(),
        Some("---\npaths: \"src/**\"\n---\nBody\n")
    );
}

#[test]
fn cc_mem_012_still_removes_a_single_line_key() {
    let content = "---\npaths: \"src/**\"\nauthor: me\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_RULE, content, "CC-MEM-012").as_deref(),
        Some("---\npaths: \"src/**\"\n---\nBody\n")
    );
}

// ---------------------------------------------------------------------------
// CUR-007: redundant globs next to alwaysApply: true
// ---------------------------------------------------------------------------

const CURSOR_RULE: &str = ".cursor/rules/ts.mdc";

#[test]
fn cur_007_does_not_delete_the_opening_delimiter_for_a_quoted_key() {
    // Before: no line started with `globs:`, the line fell back to the
    // opening `---`, and the safe fix deleted that line.
    let content = "---\n\"globs\": \"*.ts\"\nalwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some("---\nalwaysApply: true\n---\nBody\n")
    );
}

#[test]
fn cur_007_removes_a_list_at_the_key_indentation() {
    // Before: only `globs:` went and the two items were left behind.
    let content = "---\ndescription: TS rules\nglobs:\n- \"*.ts\"\n- \"*.tsx\"\nalwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some("---\ndescription: TS rules\nalwaysApply: true\n---\nBody\n")
    );
}

#[test]
fn cur_007_ignores_globs_text_inside_a_block_scalar() {
    // Before: the first line that starts with `globs:` was the one in
    // the description, and that line was deleted.
    let content = "---\ndescription: |\n  globs: are not needed here\nglobs: \"*.ts\"\nalwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some("---\ndescription: |\n  globs: are not needed here\nalwaysApply: true\n---\nBody\n")
    );
}

#[test]
fn cur_007_still_removes_a_single_line_globs() {
    let content = "---\ndescription: TS rules\nglobs: \"*.ts\"\nalwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some("---\ndescription: TS rules\nalwaysApply: true\n---\nBody\n")
    );
}

// ---------------------------------------------------------------------------
// CUR-008: quoted alwaysApply
// ---------------------------------------------------------------------------

#[test]
fn cur_008_does_not_edit_text_inside_a_block_scalar() {
    // Before: the quoted word in the description was unquoted and the real
    // value stayed a string.
    let content = "---\ndescription: |\n  alwaysApply: \"true\" is what old rules had\nalwaysApply: \"true\"\n---\nBody\n";
    assert_eq!(fixed(CURSOR_RULE, content, "CUR-008"), None);
}

#[test]
fn cur_008_still_unquotes_the_value() {
    let content = "---\ndescription: TS rules\nalwaysApply: \"true\"\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-008").as_deref(),
        Some("---\ndescription: TS rules\nalwaysApply: true\n---\nBody\n")
    );
}

// ---------------------------------------------------------------------------
// CUR-011: unknown Cursor hook event
// ---------------------------------------------------------------------------

#[test]
fn cur_011_renames_the_event_not_an_earlier_key_of_the_same_name() {
    // Before: the first `"beforeShellExec":` in the text was renamed, which
    // is the key under `notes`.
    let content = "{\n  \"version\": 1,\n  \"notes\": { \"beforeShellExec\": \"see docs\" },\n  \"hooks\": {\n    \"beforeShellExec\": [{ \"command\": \"./check.sh\" }]\n  }\n}\n";
    let expected = "{\n  \"version\": 1,\n  \"notes\": { \"beforeShellExec\": \"see docs\" },\n  \"hooks\": {\n    \"beforeShellExecution\": [{ \"command\": \"./check.sh\" }]\n  }\n}\n";
    assert_eq!(
        fixed(".cursor/hooks.json", content, "CUR-011").as_deref(),
        Some(expected)
    );
}

#[test]
fn cur_011_still_renames_a_plain_event() {
    let content = "{\n  \"version\": 1,\n  \"hooks\": {\n    \"beforeShellExec\": [{ \"command\": \"./check.sh\" }]\n  }\n}\n";
    let expected = "{\n  \"version\": 1,\n  \"hooks\": {\n    \"beforeShellExecution\": [{ \"command\": \"./check.sh\" }]\n  }\n}\n";
    assert_eq!(
        fixed(".cursor/hooks.json", content, "CUR-011").as_deref(),
        Some(expected)
    );
}

// ---------------------------------------------------------------------------
// CC-HK-013, CC-HK-015, CC-HK-018: remove a member of a hook
// ---------------------------------------------------------------------------

const SETTINGS: &str = ".claude/settings.json";

fn stop_hooks(hooks: &str) -> String {
    format!(
        "{{\n  \"hooks\": {{\n    \"Stop\": [\n      {{\n        \"hooks\": [\n{hooks}\n        ]\n      }}\n    ]\n  }}\n}}\n"
    )
}

#[test]
fn cc_hk_013_removes_a_last_member_with_its_comma() {
    // Before: the `"async": true` line was deleted and the comma after
    // `"prompt"` stayed, so the file no longer parsed.
    let content = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n            \"prompt\": \"Check the work\",\n            \"async\": true\n          }",
    );
    let expected = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n            \"prompt\": \"Check the work\"\n          }",
    );
    let fixed = fixed(SETTINGS, &content, "CC-HK-013").expect("a fix");
    assert_json(&fixed);
    assert_eq!(fixed, expected);
}

#[test]
fn cc_hk_013_removes_async_from_the_reported_hook() {
    // Before: the only line that holds nothing but `"async": true` belongs to
    // the command hook, where async is valid, and that line was deleted.
    let content = stop_hooks(
        "          { \"type\": \"prompt\", \"prompt\": \"Check\", \"async\": true },\n          {\n            \"type\": \"command\",\n            \"command\": \"echo done\",\n            \"async\": true\n          }",
    );
    let expected = stop_hooks(
        "          { \"type\": \"prompt\", \"prompt\": \"Check\" },\n          {\n            \"type\": \"command\",\n            \"command\": \"echo done\",\n            \"async\": true\n          }",
    );
    let fixed = fixed(SETTINGS, &content, "CC-HK-013").expect("a fix");
    assert_json(&fixed);
    assert_eq!(fixed, expected);
}

#[test]
fn cc_hk_013_still_removes_a_member_on_its_own_line() {
    let content = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n            \"async\": true,\n            \"prompt\": \"Check the work\"\n          }",
    );
    let expected = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n            \"prompt\": \"Check the work\"\n          }",
    );
    assert_eq!(
        fixed(SETTINGS, &content, "CC-HK-013").as_deref(),
        Some(expected.as_str())
    );
}

#[test]
fn cc_hk_015_removes_a_last_member_with_its_comma() {
    let content = stop_hooks(
        "          {\n            \"type\": \"command\",\n            \"command\": \"echo done\",\n            \"model\": \"haiku\"\n          }",
    );
    let expected = stop_hooks(
        "          {\n            \"type\": \"command\",\n            \"command\": \"echo done\"\n          }",
    );
    let fixed = fixed(SETTINGS, &content, "CC-HK-015").expect("a fix");
    assert_json(&fixed);
    assert_eq!(fixed, expected);
}

#[test]
fn cc_hk_015_keeps_the_model_setting_of_the_file() {
    // Before: the only line that holds nothing but a `"model"` member is the
    // top-level setting, and that line was deleted.
    let content = "{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\", \"model\": \"haiku\" }]\n      }\n    ]\n  }\n}\n";
    let expected = "{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n";
    assert_eq!(
        fixed(SETTINGS, content, "CC-HK-015").as_deref(),
        Some(expected)
    );
}

#[test]
fn cc_hk_015_still_removes_a_member_on_its_own_line() {
    let content = stop_hooks(
        "          {\n            \"type\": \"command\",\n            \"model\": \"haiku\",\n            \"command\": \"echo done\"\n          }",
    );
    let expected = stop_hooks(
        "          {\n            \"type\": \"command\",\n            \"command\": \"echo done\"\n          }",
    );
    assert_eq!(
        fixed(SETTINGS, &content, "CC-HK-015").as_deref(),
        Some(expected.as_str())
    );
}

#[test]
fn cc_hk_018_removes_a_last_member_with_its_comma() {
    // Before: the `"matcher"` line was deleted and the comma after the
    // `hooks` array stayed.
    let content = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }],\n        \"matcher\": \"Bash\"\n      }\n    ]\n  }\n}\n";
    let expected = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n";
    let fixed = fixed(SETTINGS, content, "CC-HK-018").expect("a fix");
    assert_json(&fixed);
    assert_eq!(fixed, expected);
}

#[test]
fn cc_hk_018_still_removes_a_member_on_its_own_line() {
    let content = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"matcher\": \"Bash\",\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n";
    let expected = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n";
    assert_eq!(
        fixed(SETTINGS, content, "CC-HK-018").as_deref(),
        Some(expected)
    );
}

// ---------------------------------------------------------------------------
// REF-003: duplicate @import
// ---------------------------------------------------------------------------

#[test]
fn ref_003_keeps_a_line_that_holds_other_text() {
    // Before: the whole line went, with the sentence and the import of
    // docs/api.md that is on it.
    let content =
        "# Project\n\n@docs/setup.md\n\nSee @docs/setup.md and @docs/api.md for details.\n";
    assert_eq!(fixed("CLAUDE.md", content, "REF-003"), None);
}

#[test]
fn ref_003_keeps_a_list_item_that_has_nested_lines() {
    let content = "# Project\n\n@docs/setup.md\n\n- @docs/setup.md\n  - read this first\n";
    assert_eq!(fixed("CLAUDE.md", content, "REF-003"), None);
}

#[test]
fn ref_003_still_removes_a_line_that_is_only_the_import() {
    let content = "# Project\n\n@docs/setup.md\n@docs/setup.md\n";
    assert_eq!(
        fixed("CLAUDE.md", content, "REF-003").as_deref(),
        Some("# Project\n\n@docs/setup.md\n")
    );
    let content = "# Project\n\n- @docs/setup.md\n- @docs/setup.md\n- @docs/api.md\n";
    assert_eq!(
        fixed("CLAUDE.md", content, "REF-003").as_deref(),
        Some("# Project\n\n- @docs/setup.md\n- @docs/api.md\n")
    );
}

// ---------------------------------------------------------------------------
// AMP-001: unknown key of an Amp check
// ---------------------------------------------------------------------------

const AMP_CHECK: &str = ".agents/checks/perf.md";

#[test]
fn amp_001_removes_a_list_at_the_key_indentation() {
    // Before: only `owners:` went and the two items were left behind.
    let content = "---\nname: perf\nowners:\n- alice\n- bob\ndescription: Performance review\n---\nCheck for slow loops.\n";
    assert_eq!(
        fixed(AMP_CHECK, content, "AMP-001").as_deref(),
        Some("---\nname: perf\ndescription: Performance review\n---\nCheck for slow loops.\n")
    );
}

#[test]
fn amp_001_still_removes_a_key_with_its_indented_lines() {
    let content = "---\nname: perf\nowner: alice\n---\nCheck for slow loops.\n";
    assert_eq!(
        fixed(AMP_CHECK, content, "AMP-001").as_deref(),
        Some("---\nname: perf\n---\nCheck for slow loops.\n")
    );
    let content = "---\nname: perf\nowners:\n  - alice\n  - bob\n---\nCheck for slow loops.\n";
    assert_eq!(
        fixed(AMP_CHECK, content, "AMP-001").as_deref(),
        Some("---\nname: perf\n---\nCheck for slow loops.\n")
    );
}

// ---------------------------------------------------------------------------
// KR-AG-015: empty CLI 2.x trust keys of a Kiro agent
// ---------------------------------------------------------------------------

const KIRO_AGENT: &str = ".kiro/agents/dev.json";

#[test]
fn kr_ag_015_removes_the_trailing_comma_of_the_only_member() {
    // Before: `{ , }` was left, which is not JSON with or without
    // trailing commas.
    let content = "{\n  \"allowedTools\": [],\n}\n";
    assert_eq!(
        fixed(KIRO_AGENT, content, "KR-AG-015").as_deref(),
        Some("{\n  \n}\n")
    );
}

#[test]
fn kr_ag_015_still_removes_the_key_after_another_member() {
    let content = "{\n  \"name\": \"dev\",\n  \"allowedTools\": []\n}\n";
    let fixed = fixed(KIRO_AGENT, content, "KR-AG-015").expect("a fix");
    assert_json(&fixed);
    assert_eq!(fixed, "{\n  \"name\": \"dev\"\n}\n");
}

// ---------------------------------------------------------------------------
// Scalar replacements in skill frontmatter
// ---------------------------------------------------------------------------

const CLAUDE_SKILL: &str = ".claude/skills/my-skill/SKILL.md";

/// (rule, path, key, reported value, value after the fix)
const SKILL_SCALAR_FIXES: &[(&str, &str, &str, &str, &str)] = &[
    ("AS-004", "SKILL.md", "name", "My_Skill", "my-skill"),
    ("AS-005", "SKILL.md", "name", "-my-skill-", "my-skill"),
    ("AS-006", "SKILL.md", "name", "my--skill", "my-skill"),
    ("CC-SK-001", CLAUDE_SKILL, "model", "gpt-4", "sonnet"),
    ("CC-SK-002", CLAUDE_SKILL, "context", "spawn", "fork"),
    (
        "CC-SK-005",
        CLAUDE_SKILL,
        "agent",
        "-helper",
        "general-purpose",
    ),
];

fn skill_with(key: &str, value: &str) -> String {
    let name = if key == "name" {
        ""
    } else {
        "name: my-skill\n"
    };
    format!("---\n{name}description: Does things\n{key}: {value}\n---\nBody\n")
}

#[test]
fn skill_scalar_fixes_do_not_edit_text_inside_a_block_scalar() {
    // Before: the first line that reads `<key>: ...` was edited, which here is
    // a line of the description; the reported value stayed as it was.
    for &(rule, path, key, bad, _) in SKILL_SCALAR_FIXES {
        let name = if key == "name" {
            ""
        } else {
            "name: my-skill\n"
        };
        let content = format!(
            "---\n{name}description: |\n  Does things.\n  {key}: is explained in the docs\n{key}: {bad}\n---\nBody\n"
        );
        assert_eq!(fixed(path, &content, rule), None, "{rule}");
    }
}

#[test]
fn skill_scalar_fix_does_not_edit_a_nested_key_of_the_same_name() {
    // Before: `metadata.model` became `sonnet` and the top-level `model`
    // stayed `gpt-4`.
    let content = "---\nname: my-skill\ndescription: Does things\nmetadata:\n  model: internal-v2\nmodel: gpt-4\n---\nBody\n";
    assert_eq!(fixed(CLAUDE_SKILL, content, "CC-SK-001"), None);
}

#[test]
fn skill_scalar_fixes_still_replace_the_value() {
    for &(rule, path, key, bad, good) in SKILL_SCALAR_FIXES {
        let content = skill_with(key, bad);
        assert_eq!(
            fixed(path, &content, rule),
            Some(skill_with(key, good)),
            "{rule}"
        );
    }
}

#[test]
fn as_009_leaves_a_description_it_cannot_rewrite_whole() {
    let path = ".codex/skills/my-skill/SKILL.md";
    // Before: the `>` indicator was replaced by the stripped text and the two
    // lines of the block stayed, so the description held the text twice.
    let folded = "---\nname: my-skill\ndescription: >\n  Use <this> skill when\n  asked to deploy.\n---\nBody\n";
    assert_eq!(fixed(path, folded, "AS-009"), None);
    // Before: the first line was replaced by the whole stripped text and
    // the continuation line stayed.
    let continued =
        "---\nname: my-skill\ndescription: Use <this> skill when\n  asked to deploy.\n---\nBody\n";
    assert_eq!(fixed(path, continued, "AS-009"), None);
    // Before: the range ended at the escaped quote.
    let escaped =
        "---\nname: my-skill\ndescription: \"Use <this> \\\"deploy\\\" skill\"\n---\nBody\n";
    assert_eq!(fixed(path, escaped, "AS-009"), None);
}

#[test]
fn as_009_still_strips_a_single_line_description() {
    let path = ".codex/skills/my-skill/SKILL.md";
    let content = "---\nname: my-skill\ndescription: Use <this> skill to deploy\n---\nBody\n";
    assert_eq!(
        fixed(path, content, "AS-009").as_deref(),
        Some("---\nname: my-skill\ndescription: Use this skill to deploy\n---\nBody\n")
    );
}

#[test]
fn cc_sk_004_does_not_insert_a_second_context_key() {
    // Before: `context: fork` was inserted above `agent`, next to the empty
    // `context:` already there, and the frontmatter no longer parsed.
    let content =
        "---\nname: my-skill\ndescription: Does things\ncontext:\nagent: Explore\n---\nBody\n";
    assert_eq!(fixed(CLAUDE_SKILL, content, "CC-SK-004"), None);
}

#[test]
fn cc_sk_004_still_inserts_context_or_sets_it() {
    let content = "---\nname: my-skill\ndescription: Does things\nagent: Explore\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_SKILL, content, "CC-SK-004").as_deref(),
        Some(
            "---\nname: my-skill\ndescription: Does things\ncontext: fork\nagent: Explore\n---\nBody\n"
        )
    );
    let content = "---\nname: my-skill\ndescription: Does things\ncontext: inline\nagent: Explore\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_SKILL, content, "CC-SK-004").as_deref(),
        Some(
            "---\nname: my-skill\ndescription: Does things\ncontext: fork\nagent: Explore\n---\nBody\n"
        )
    );
}

#[test]
fn cc_sk_007_scopes_bash_in_allowed_tools_not_in_the_description() {
    // Before: the quoted key was not found, the search started at the top of
    // the frontmatter, and "Bash" in the description was rewritten.
    let content = "---\nname: my-skill\ndescription: Runs Bash scripts for deploys\n\"allowed-tools\": Bash\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_SKILL, content, "CC-SK-007").as_deref(),
        Some(
            "---\nname: my-skill\ndescription: Runs Bash scripts for deploys\n\"allowed-tools\": Bash(git:*)\n---\nBody\n"
        )
    );
}

#[test]
fn cc_sk_007_still_scopes_plain_bash() {
    let content =
        "---\nname: my-skill\ndescription: Deploys\nallowed-tools: Read, Bash\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_SKILL, content, "CC-SK-007").as_deref(),
        Some(
            "---\nname: my-skill\ndescription: Deploys\nallowed-tools: Read, Bash(git:*)\n---\nBody\n"
        )
    );
}

// ---------------------------------------------------------------------------
// Scalar replacements in subagent frontmatter
// ---------------------------------------------------------------------------

const CLAUDE_AGENT: &str = ".claude/agents/reviewer.md";

/// (rule, key, reported value, value after the fix)
const AGENT_SCALAR_FIXES: &[(&str, &str, &str, &str)] = &[
    ("CC-AG-003", "model", "gpt-4", "sonnet"),
    ("CC-AG-004", "permissionMode", "yolo", "default"),
    ("CC-AG-008", "memory", "Project", "project"),
    ("CC-AG-014", "effort", "HIGH", "high"),
    ("CC-AG-015", "isolation", "container", "worktree"),
];

#[test]
fn agent_scalar_fixes_do_not_edit_text_inside_a_block_scalar() {
    for &(rule, key, bad, _) in AGENT_SCALAR_FIXES {
        let content = format!(
            "---\nname: reviewer\ndescription: |\n  Reviews code.\n  {key}: is explained in the docs\n{key}: {bad}\n---\nBody\n"
        );
        assert_eq!(fixed(CLAUDE_AGENT, &content, rule), None, "{rule}");
    }
}

#[test]
fn agent_scalar_fixes_still_replace_the_value() {
    for &(rule, key, bad, good) in AGENT_SCALAR_FIXES {
        let file = |value: &str| {
            format!("---\nname: reviewer\ndescription: Reviews code\n{key}: {value}\n---\nBody\n")
        };
        assert_eq!(
            fixed(CLAUDE_AGENT, &file(bad), rule),
            Some(file(good)),
            "{rule}"
        );
    }
}

// ---------------------------------------------------------------------------
// COP-009 and COP-005: closest valid value
// ---------------------------------------------------------------------------

#[test]
fn cop_009_does_not_edit_text_inside_a_block_scalar() {
    let content = "---\ndescription: |\n  Reviews code.\n  target: is explained in the docs\ntarget: VSCode\n---\nBody\n";
    assert_eq!(
        fixed(".github/agents/reviewer.agent.md", content, "COP-009"),
        None
    );
}

#[test]
fn cop_009_still_replaces_the_target() {
    let content = "---\ndescription: Reviews code\ntarget: VSCode\n---\nBody\n";
    assert_eq!(
        fixed(".github/agents/reviewer.agent.md", content, "COP-009").as_deref(),
        Some("---\ndescription: Reviews code\ntarget: vscode\n---\nBody\n")
    );
}

#[test]
fn cop_005_does_not_edit_text_inside_a_block_scalar() {
    let content = "---\napplyTo: \"**/*.ts\"\ndescription: |\n  excludeAgent: is explained in the docs\nexcludeAgent: Code-Review\n---\nBody\n";
    assert_eq!(
        fixed(
            ".github/instructions/ts.instructions.md",
            content,
            "COP-005"
        ),
        None
    );
}

#[test]
fn cop_005_still_replaces_the_agent() {
    let content = "---\napplyTo: \"**/*.ts\"\nexcludeAgent: Code-Review\n---\nBody\n";
    assert_eq!(
        fixed(
            ".github/instructions/ts.instructions.md",
            content,
            "COP-005"
        )
        .as_deref(),
        Some("---\napplyTo: \"**/*.ts\"\nexcludeAgent: code-review\n---\nBody\n")
    );
}

// ---------------------------------------------------------------------------
// CC-PL-007: plugin component path without ./
// ---------------------------------------------------------------------------

const PLUGIN: &str = ".claude-plugin/plugin.json";

#[test]
fn cc_pl_007_does_not_edit_a_string_of_the_same_key_in_another_object() {
    // Before: the list has no `"commands": "..."` text, so the only match was
    // the nested string, which became "./cmds/run.md".
    let content = "{\n  \"name\": \"demo\",\n  \"commands\": [\"cmds/run.md\"],\n  \"x-meta\": { \"commands\": \"legacy\" }\n}\n";
    assert_eq!(fixed(PLUGIN, content, "CC-PL-007"), None);
}

#[test]
fn cc_pl_007_still_prepends_the_prefix() {
    let content = "{\n  \"name\": \"demo\",\n  \"commands\": \"cmds\"\n}\n";
    assert_eq!(
        fixed(PLUGIN, content, "CC-PL-007").as_deref(),
        Some("{\n  \"name\": \"demo\",\n  \"commands\": \"./cmds\"\n}\n")
    );
}

// ---------------------------------------------------------------------------
// CDX-PL-003: missing or empty Codex plugin name
// ---------------------------------------------------------------------------

const CODEX_PLUGIN: &str = ".codex-plugin/plugin.json";

#[test]
fn cdx_pl_003_does_not_overwrite_the_name_of_the_author() {
    // Before: the manifest has no `name`, so the only `"name": "..."` in the
    // text was the author's, which became "my-codex-plugin".
    let content = "{\n  \"version\": \"1.0.0\",\n  \"author\": { \"name\": \"Jane Doe\" }\n}\n";
    assert_eq!(fixed(CODEX_PLUGIN, content, "CDX-PL-003"), None);
}

#[test]
fn cdx_pl_003_still_fills_an_empty_name() {
    let content = "{\n  \"name\": \"\",\n  \"version\": \"1.0.0\"\n}\n";
    assert_eq!(
        fixed(CODEX_PLUGIN, content, "CDX-PL-003").as_deref(),
        Some("{\n  \"name\": \"my-codex-plugin\",\n  \"version\": \"1.0.0\"\n}\n")
    );
}

// ---------------------------------------------------------------------------
// CDX-CFG-035: unknown built-in permission profile
// ---------------------------------------------------------------------------

#[test]
fn cdx_cfg_035_does_not_edit_the_key_of_a_table() {
    // Before: the top-level value is a literal string, which the text search
    // does not match, so the only match was the key in `[profiles.ci]`.
    let content = "default_permissions = ':Workspace'\n\n[profiles.ci]\ndefault_permissions = \":Workspace\"\n";
    assert_eq!(fixed(".codex/config.toml", content, "CDX-CFG-035"), None);
}

#[test]
fn cdx_cfg_035_still_replaces_the_profile() {
    let content = "default_permissions = \":Workspace\"\n";
    assert_eq!(
        fixed(".codex/config.toml", content, "CDX-CFG-035").as_deref(),
        Some("default_permissions = \":workspace\"\n")
    );
}

// ---------------------------------------------------------------------------
// Inserts at the start of the frontmatter: AS-002, AS-003, CC-SK-006,
// CC-AG-001, CC-AG-002
// ---------------------------------------------------------------------------

/// (rule, path, line the fix adds, frontmatter lines already there)
const FRONTMATTER_INSERTS: &[(&str, &str, &str, &str)] = &[
    (
        "AS-002",
        "SKILL.md",
        "name: skill",
        "description: Does things",
    ),
    (
        "AS-003",
        "SKILL.md",
        "description: TODO - add skill description",
        "name: my-skill",
    ),
    (
        "CC-SK-006",
        ".claude/skills/deploy-prod/SKILL.md",
        "disable-model-invocation: true",
        "name: deploy-prod\ndescription: Deploys to production",
    ),
    (
        "CC-AG-001",
        CLAUDE_AGENT,
        "name: reviewer",
        "description: Reviews code",
    ),
    (
        "CC-AG-002",
        CLAUDE_AGENT,
        "description: TODO - add agent description",
        "name: reviewer",
    ),
];

fn frontmatter_file(lines: &[&str], indent: &str) -> String {
    let block: String = lines
        .iter()
        .flat_map(|group| group.lines())
        .map(|line| format!("{indent}{line}\n"))
        .collect();
    format!("---\n{block}---\nBody\n")
}

#[test]
fn frontmatter_inserts_follow_the_indentation_of_the_existing_keys() {
    // Before: the new line went in at column 0 above the indented keys, and
    // the frontmatter no longer parsed.
    for &(rule, path, added, existing) in FRONTMATTER_INSERTS {
        let content = frontmatter_file(&[existing], "  ");
        let fixed = fixed(path, &content, rule).unwrap_or_else(|| panic!("{rule}: no fix"));
        assert_eq!(fixed, frontmatter_file(&[added, existing], "  "), "{rule}");
        let block = fixed
            .strip_prefix("---\n")
            .and_then(|rest| rest.split("---\n").next())
            .unwrap();
        assert!(
            serde_yaml::from_str::<serde_yaml::Value>(block).is_ok_and(|yaml| yaml.is_mapping()),
            "{rule}: {fixed}"
        );
    }
}

#[test]
fn frontmatter_inserts_do_not_add_a_second_key_of_the_same_name() {
    // Before: the key was inserted above the one already there (empty, or
    // false), and a repeated key is a YAML error.
    for (rule, path, content) in [
        (
            "AS-002",
            "SKILL.md",
            "---\nname:\ndescription: Does things\n---\nBody\n",
        ),
        (
            "AS-003",
            "SKILL.md",
            "---\nname: my-skill\ndescription:\n---\nBody\n",
        ),
        (
            "CC-SK-006",
            ".claude/skills/deploy-prod/SKILL.md",
            "---\nname: deploy-prod\ndescription: Deploys to production\ndisable-model-invocation: false\n---\nBody\n",
        ),
        (
            "CC-AG-001",
            CLAUDE_AGENT,
            "---\nname: \"\"\ndescription: Reviews code\n---\nBody\n",
        ),
        (
            "CC-AG-002",
            CLAUDE_AGENT,
            "---\nname: reviewer\ndescription:\n---\nBody\n",
        ),
    ] {
        assert_eq!(fixed(path, content, rule), None, "{rule}");
    }
}

#[test]
fn frontmatter_inserts_still_add_the_line_at_column_zero() {
    for &(rule, path, added, existing) in FRONTMATTER_INSERTS {
        let content = frontmatter_file(&[existing], "");
        assert_eq!(
            fixed(path, &content, rule),
            Some(frontmatter_file(&[added, existing], "")),
            "{rule}"
        );
    }
}

#[test]
fn frontmatter_insert_still_fills_an_empty_block() {
    assert_eq!(
        fixed("SKILL.md", "---\n---\nBody\n", "AS-003").as_deref(),
        Some("---\ndescription: TODO - add skill description\n---\nBody\n")
    );
}
