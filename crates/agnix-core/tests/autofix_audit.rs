//! Auto-fix audit: every fix that was located from a line scan, a fallback
//! line or a text search is applied here on an input where that location is
//! wrong (class A) or where the edit covers only part of a construct
//! (class B), and on the plain input where the fix must still be offered.
//!
//! A test names the rule and goes the way the CLI goes: the file is written
//! to a temporary directory, validated with `validate_file` (which hands the
//! validators the content with LF line endings, as for `agnix --fix`) and
//! fixed with `apply_fixes_with_options`. The safe flag of every fix is
//! asserted: a safe fix is applied in the mode of plain `--fix`; an unsafe
//! fix is first shown not to apply in that mode and then applied in the mode
//! of `--fix-unsafe`. The resulting text is compared. `None` means the rule
//! reported and offered no fix.

use agnix_core::{
    Diagnostic, FixApplyMode, FixApplyOptions, LintConfig, apply_fixes_with_options, validate_file,
};
use std::fs;

/// The rules of this file whose fix is safe, so plain `--fix` applies it.
/// Every other fix here is unsafe.
const SAFE_FIXES: &[&str] = &[
    "AS-005",
    "AS-006",
    "CC-HK-013",
    "CC-HK-015",
    "CC-HK-018",
    "CC-PL-007",
    "CUR-007",
    "CUR-008",
];

/// Apply every fix that `rule` offers on `content`. `None` when the rule
/// reports without a fix; panics when the rule does not report at all, or
/// when a fix does not have the safe flag `SAFE_FIXES` gives its rule.
fn fixed(path: &str, content: &str, rule: &str) -> Option<String> {
    let dir = tempfile::tempdir().unwrap();
    // A repository root, so nothing above the temporary directory is read.
    fs::create_dir(dir.path().join(".git")).unwrap();
    let file = dir.path().join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, content).unwrap();
    let all = validate_file(&file, &LintConfig::default())
        .unwrap()
        .into_diagnostics();
    let diagnostics: Vec<Diagnostic> = all.iter().filter(|d| d.rule == rule).cloned().collect();
    assert!(
        !diagnostics.is_empty(),
        "{rule} did not report on {path}; reported: {:?}\n{content}",
        all.iter().map(|d| d.rule.as_str()).collect::<Vec<_>>()
    );
    let safe = SAFE_FIXES.contains(&rule);
    let mut fixes = diagnostics.iter().flat_map(|d| d.fixes.iter()).peekable();
    fixes.peek()?;
    for fix in fixes {
        assert_eq!(
            fix.is_safe(),
            safe,
            "{rule}: safe flag of the fix \"{}\"",
            fix.description
        );
    }
    let apply = |mode: FixApplyMode| {
        apply_fixes_with_options(&diagnostics, FixApplyOptions::new(false, mode)).unwrap()
    };
    let by_plain_fix = apply(FixApplyMode::SafeOnly);
    if !safe {
        assert!(
            by_plain_fix.is_empty(),
            "{rule}: --fix applied an unsafe fix"
        );
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            content,
            "{rule}: --fix changed the file"
        );
        apply(FixApplyMode::All);
    }
    Some(fs::read_to_string(&file).unwrap())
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
fn cur_008_edits_the_key_not_text_inside_a_block_scalar() {
    // Before the audit the quoted word in the description was unquoted and
    // the real value stayed a string.
    let content = "---\ndescription: |\n  alwaysApply: \"true\" is what old rules had\nalwaysApply: \"true\"\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-008").as_deref(),
        Some(
            "---\ndescription: |\n  alwaysApply: \"true\" is what old rules had\nalwaysApply: true\n---\nBody\n"
        )
    );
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
    // A blank line does not end the item: the paragraph below is still its.
    let content = "@docs/setup.md\n\n- @docs/setup.md\n\n    detail paragraph\n";
    assert_eq!(fixed("CLAUDE.md", content, "REF-003"), None);
}

#[test]
fn ref_003_removes_a_marked_line_that_holds_only_the_import() {
    // An ordered item, a task item, a block quote and the punctuation the
    // import scanner leaves out of the path: nothing else is on the line.
    for line in [
        "1. @docs/setup.md",
        "2) @docs/setup.md",
        "- [ ] @docs/setup.md",
        "* [x] @docs/setup.md",
        "> @docs/setup.md",
        "> - @docs/setup.md",
        "@docs/setup.md.",
        "  + @docs/setup.md,",
    ] {
        let content = format!("# Project\n\n@docs/setup.md\n\n{line}\n\nMore text.\n");
        assert_eq!(
            fixed("CLAUDE.md", &content, "REF-003").as_deref(),
            Some("# Project\n\n@docs/setup.md\n\n\nMore text.\n"),
            "{line}"
        );
    }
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
fn skill_scalar_fixes_edit_the_key_not_text_inside_a_block_scalar() {
    // Before the audit the first line that reads `<key>: ...` was edited, which
    // here is a line of the description, and the reported value stayed. The
    // value is located from the top-level entries when the scan is off.
    for &(rule, path, key, bad, good) in SKILL_SCALAR_FIXES {
        let name = if key == "name" {
            ""
        } else {
            "name: my-skill\n"
        };
        let file = |value: &str| {
            format!(
                "---\n{name}description: |\n  Does things.\n  {key}: is explained in the docs\n{key}: {value}\n---\nBody\n"
            )
        };
        assert_eq!(fixed(path, &file(bad), rule), Some(file(good)), "{rule}");
    }
}

#[test]
fn skill_scalar_fix_edits_the_top_level_key_not_a_nested_one() {
    // Before the audit `metadata.model` became `sonnet` and the top-level
    // `model` stayed `gpt-4`.
    let content = "---\nname: my-skill\ndescription: Does things\nmetadata:\n  model: internal-v2\nmodel: gpt-4\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_SKILL, content, "CC-SK-001").as_deref(),
        Some(
            "---\nname: my-skill\ndescription: Does things\nmetadata:\n  model: internal-v2\nmodel: sonnet\n---\nBody\n"
        )
    );
}

#[test]
fn as_004_quotes_a_name_that_yaml_reads_as_a_number() {
    // `name: 123` is an integer to YAML and the skill would not load; the
    // re-parse check withheld the fix until the value was quoted.
    let content = "---\nname: 1.2.3\ndescription: Does things\n---\nBody\n";
    assert_eq!(
        fixed("SKILL.md", content, "AS-004").as_deref(),
        Some("---\nname: \"123\"\ndescription: Does things\n---\nBody\n")
    );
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
fn agent_scalar_fixes_edit_the_key_not_text_inside_a_block_scalar() {
    for &(rule, key, bad, good) in AGENT_SCALAR_FIXES {
        let file = |value: &str| {
            format!(
                "---\nname: reviewer\ndescription: |\n  Reviews code.\n  {key}: is explained in the docs\n{key}: {value}\n---\nBody\n"
            )
        };
        assert_eq!(
            fixed(CLAUDE_AGENT, &file(bad), rule),
            Some(file(good)),
            "{rule}"
        );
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
fn cop_009_edits_the_key_not_text_inside_a_block_scalar() {
    let content = "---\ndescription: |\n  Reviews code.\n  target: is explained in the docs\ntarget: VSCode\n---\nBody\n";
    assert_eq!(
        fixed(".github/agents/reviewer.agent.md", content, "COP-009").as_deref(),
        Some(
            "---\ndescription: |\n  Reviews code.\n  target: is explained in the docs\ntarget: vscode\n---\nBody\n"
        )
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
fn cop_005_edits_the_key_not_text_inside_a_block_scalar() {
    let content = "---\napplyTo: \"**/*.ts\"\ndescription: |\n  excludeAgent: is explained in the docs\nexcludeAgent: Code-Review\n---\nBody\n";
    assert_eq!(
        fixed(
            ".github/instructions/ts.instructions.md",
            content,
            "COP-005"
        )
        .as_deref(),
        Some(
            "---\napplyTo: \"**/*.ts\"\ndescription: |\n  excludeAgent: is explained in the docs\nexcludeAgent: code-review\n---\nBody\n"
        )
    );
}

#[test]
fn cop_005_edits_the_value_not_the_key_that_contains_it() {
    // The line scan looks for the value from the start of the line and
    // finds "Agent" inside `excludeAgent`.
    let content = "---\napplyTo: \"**/*.ts\"\nexcludeAgent: Agent\n---\nBody\n";
    assert_eq!(
        fixed(
            ".github/instructions/ts.instructions.md",
            content,
            "COP-005"
        )
        .as_deref(),
        Some("---\napplyTo: \"**/*.ts\"\nexcludeAgent: cloud-agent\n---\nBody\n")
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
fn cc_pl_007_edits_the_reported_list_entry_not_another_object() {
    // Before the audit the only `"commands": "..."` text was the nested
    // string, which became "./cmds/run.md". Comparing the matched text with
    // the path was not enough either: the nested string can hold the same
    // path. The reported string is now located in the parsed manifest.
    for other in ["legacy", "cmds/run.md"] {
        let file = |entry: &str| {
            format!(
                "{{\n  \"name\": \"demo\",\n  \"commands\": [\"{entry}\"],\n  \"x-meta\": {{ \"commands\": \"{other}\" }}\n}}\n"
            )
        };
        assert_eq!(
            fixed(PLUGIN, &file("cmds/run.md"), "CC-PL-007"),
            Some(file("./cmds/run.md")),
            "{other}"
        );
    }
    let content = "{\"name\":\"demo\",\"commands\":[\"cmds/run.md\"],\"x-meta\":{\"commands\":\"cmds/run.md\"}}";
    assert_eq!(
        fixed(PLUGIN, content, "CC-PL-007").as_deref(),
        Some(
            "{\"name\":\"demo\",\"commands\":[\"./cmds/run.md\"],\"x-meta\":{\"commands\":\"cmds/run.md\"}}"
        )
    );
}

#[test]
fn cc_pl_007_fixes_each_entry_of_a_list() {
    let content = "{\n  \"name\": \"demo\",\n  \"commands\": [\"cmds/a.md\", \"./cmds/ok.md\", \"cmds/b.md\"]\n}\n";
    assert_eq!(
        fixed(PLUGIN, content, "CC-PL-007").as_deref(),
        Some(
            "{\n  \"name\": \"demo\",\n  \"commands\": [\"./cmds/a.md\", \"./cmds/ok.md\", \"./cmds/b.md\"]\n}\n"
        )
    );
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
fn cdx_cfg_035_edits_the_top_level_value_not_the_key_of_a_table() {
    // Before the audit the top-level value, a literal string, was not
    // matched by the text search, and the only match was the key in
    // `[profiles.ci]`. The value is now taken from the parser's spans.
    let content = "default_permissions = ':Workspace'\n\n[profiles.ci]\ndefault_permissions = \":Workspace\"\n";
    assert_eq!(
        fixed(".codex/config.toml", content, "CDX-CFG-035").as_deref(),
        Some(
            "default_permissions = ':workspace'\n\n[profiles.ci]\ndefault_permissions = \":Workspace\"\n"
        )
    );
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

// ---------------------------------------------------------------------------
// Review follow-ups: the key-removal helper, member removal layout, KR-AG-015
// ---------------------------------------------------------------------------

#[test]
fn key_removal_keeps_a_comment_line_after_the_entry() {
    // The scanner counts every indented line as part of the entry, so the
    // comment went with the key. It is about what follows, not part of the
    // value, and re-parsing cannot tell: comments are not in the result.
    let content = "---\ndescription: TS rules\nglobs: \"*.ts\"\n  # applies to the web app\nalwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some(
            "---\ndescription: TS rules\n  # applies to the web app\nalwaysApply: true\n---\nBody\n"
        )
    );
    let content = "---\ndescription: TS rules\nglobs:\n  - \"*.ts\"\n  # applies to the web app\nalwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some(
            "---\ndescription: TS rules\n  # applies to the web app\nalwaysApply: true\n---\nBody\n"
        )
    );
    let content = "---\nname: perf\nowner: alice\n  # the review team\ndescription: Performance review\n---\nCheck for slow loops.\n";
    assert_eq!(
        fixed(AMP_CHECK, content, "AMP-001").as_deref(),
        Some(
            "---\nname: perf\n  # the review team\ndescription: Performance review\n---\nCheck for slow loops.\n"
        )
    );
}

#[test]
fn key_removal_takes_comment_like_lines_that_are_part_of_the_value() {
    // Inside a block scalar a line that starts with `#` is text.
    let content = "---\npaths: \"src/**\"\nnotes: |\n  first\n  # not a comment\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_RULE, content, "CC-MEM-012").as_deref(),
        Some("---\npaths: \"src/**\"\n---\nBody\n")
    );
}

#[test]
fn key_removal_finds_the_keys_of_an_indented_frontmatter() {
    let content =
        "---\n  description: TS rules\n  globs: \"*.ts\"\n  alwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some("---\n  description: TS rules\n  alwaysApply: true\n---\nBody\n")
    );
}

#[test]
fn cc_sk_007_finds_allowed_tools_in_an_indented_frontmatter() {
    let content =
        "---\n  name: my-skill\n  description: Deploys\n  allowed-tools: Read, Bash\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_SKILL, content, "CC-SK-007").as_deref(),
        Some(
            "---\n  name: my-skill\n  description: Deploys\n  allowed-tools: Read, Bash(git:*)\n---\nBody\n"
        )
    );
}

#[test]
fn cc_sk_004_inserts_context_with_the_indentation_of_the_agent_line() {
    let content =
        "---\n  name: my-skill\n  description: Does things\n  agent: Explore\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_SKILL, content, "CC-SK-004").as_deref(),
        Some(
            "---\n  name: my-skill\n  description: Does things\n  context: fork\n  agent: Explore\n---\nBody\n"
        )
    );
}

#[test]
fn hook_member_removal_keeps_the_indentation_of_a_shared_line() {
    // Before: the line's indentation went with the member, and "prompt"
    // moved to column 0.
    let content = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n            \"async\": true, \"prompt\": \"x\"\n          }",
    );
    let expected = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n            \"prompt\": \"x\"\n          }",
    );
    assert_eq!(
        fixed(SETTINGS, &content, "CC-HK-013").as_deref(),
        Some(expected.as_str())
    );
    let content = stop_hooks(
        "          { \"async\": true,\n            \"type\": \"prompt\",\n            \"prompt\": \"x\"\n          }",
    );
    let expected =
        stop_hooks("          { \"type\": \"prompt\",\n            \"prompt\": \"x\"\n          }");
    assert_eq!(
        fixed(SETTINGS, &content, "CC-HK-013").as_deref(),
        Some(expected.as_str())
    );
}

#[test]
fn hook_member_removal_keeps_a_blank_line_below_the_member() {
    // Before: the blank line between the two members went with the member.
    let content = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n            \"async\": true,\n\n            \"prompt\": \"x\"\n          }",
    );
    let expected = stop_hooks(
        "          {\n            \"type\": \"prompt\",\n\n            \"prompt\": \"x\"\n          }",
    );
    assert_eq!(
        fixed(SETTINGS, &content, "CC-HK-013").as_deref(),
        Some(expected.as_str())
    );
    let content = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"matcher\": \"Bash\",\n\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n";
    let expected = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n";
    assert_eq!(
        fixed(SETTINGS, content, "CC-HK-018").as_deref(),
        Some(expected)
    );
}

#[test]
fn kr_ag_015_removes_a_trailing_comma_on_a_later_line_or_behind_a_comment() {
    // Before: only spaces and tabs were skipped, so the comma stayed.
    let content = "{\n  \"allowedTools\": []\n  ,\n}\n";
    assert_eq!(
        fixed(KIRO_AGENT, content, "KR-AG-015").as_deref(),
        Some("{\n  \n}\n")
    );
    // Kiro CLI V3 reads comments; the comment between the value and its
    // comma goes with them.
    let content = "{\n  \"allowedTools\": [] // was the 2.x list\n  ,\n}\n";
    assert_eq!(
        fixed(KIRO_AGENT, content, "KR-AG-015").as_deref(),
        Some("{\n  \n}\n")
    );
}

#[test]
fn key_removal_matches_a_key_that_yaml_reads_as_a_number_or_a_boolean() {
    // The key was looked up as the string "123" in the parsed mapping,
    // where it is the integer 123, so no fix was offered.
    for key in ["123", "true"] {
        let content = format!("---\npaths: \"src/**\"\n{key}: x\n---\nBody\n");
        assert_eq!(
            fixed(CLAUDE_RULE, &content, "CC-MEM-012").as_deref(),
            Some("---\npaths: \"src/**\"\n---\nBody\n"),
            "{key}"
        );
    }
}

// ---------------------------------------------------------------------------
// Every changed fix on CRLF line endings, behind a UTF-8 BOM and after
// multi-byte text
// ---------------------------------------------------------------------------

/// How multi-byte text is put in front of the edited range.
enum Shape {
    /// A YAML comment line after the opening `---`.
    Frontmatter,
    /// A fix that inserts right after the opening `---`: nothing but
    /// a BOM can come before the edit.
    FrontmatterInsert,
    /// A first line of text (Markdown) or a comment (TOML).
    FirstLine(&'static str),
    /// JSON has no comments: this text is replaced by one that holds
    /// multi-byte characters, in the input and in the expected output.
    Json(&'static str, &'static str),
}

struct Case {
    rule: &'static str,
    path: &'static str,
    content: String,
    expected: String,
    shape: Shape,
    /// Whether the file is still read when it starts with a UTF-8 BOM.
    /// JSON is not, nor are `.claude/rules` and `.claude/agents` files
    /// (the frontmatter is not seen, or CC-AG-007 reports a parse error).
    bom: bool,
}

fn case(
    rule: &'static str,
    path: &'static str,
    content: impl Into<String>,
    expected: impl Into<String>,
    shape: Shape,
    bom: bool,
) -> Case {
    Case {
        rule,
        path,
        content: content.into(),
        expected: expected.into(),
        shape,
        bom,
    }
}

const WITH_ENV: (&str, &str) = (
    "{\n  \"hooks\": {",
    "{\n  \"env\": { \"GREETING\": \"h\u{e9}llo \u{65e5}\u{672c}\u{8a9e}\" },\n  \"hooks\": {",
);

fn changed_fix_cases() -> Vec<Case> {
    use Shape::{FirstLine, Frontmatter, FrontmatterInsert, Json};
    let skill = |key: &str, value: &str| skill_with(key, value);
    let agent = |key: &str, value: &str| {
        format!("---\nname: reviewer\ndescription: Reviews code\n{key}: {value}\n---\nBody\n")
    };
    let prompt_hook = |lines: &str| stop_hooks(&format!("          {{\n{lines}\n          }}"));
    let mut cases = vec![
        case(
            "CC-MEM-012",
            CLAUDE_RULE,
            "---\npaths: \"src/**\"\nauthor: me\n---\nBody\n",
            "---\npaths: \"src/**\"\n---\nBody\n",
            Frontmatter,
            false,
        ),
        case(
            "CUR-007",
            CURSOR_RULE,
            "---\ndescription: TS rules\nglobs:\n  - \"*.ts\"\nalwaysApply: true\n---\nBody\n",
            "---\ndescription: TS rules\nalwaysApply: true\n---\nBody\n",
            Frontmatter,
            true,
        ),
        case(
            "CUR-008",
            CURSOR_RULE,
            "---\ndescription: TS rules\nalwaysApply: 'true' # always\n---\nBody\n",
            "---\ndescription: TS rules\nalwaysApply: true # always\n---\nBody\n",
            Frontmatter,
            true,
        ),
        case(
            "AMP-001",
            AMP_CHECK,
            "---\nname: perf\nowners:\n- alice\n- bob\n---\nCheck for slow loops.\n",
            "---\nname: perf\n---\nCheck for slow loops.\n",
            Frontmatter,
            true,
        ),
        case(
            "AS-009",
            ".codex/skills/my-skill/SKILL.md",
            "---\nname: my-skill\ndescription: \"Use <this> skill to deploy\" # short\n---\nBody\n",
            "---\nname: my-skill\ndescription: \"Use this skill to deploy\" # short\n---\nBody\n",
            Frontmatter,
            true,
        ),
        case(
            "CC-SK-004",
            CLAUDE_SKILL,
            "---\nname: my-skill\ndescription: Does things\nagent: Explore\n---\nBody\n",
            "---\nname: my-skill\ndescription: Does things\ncontext: fork\nagent: Explore\n---\nBody\n",
            Frontmatter,
            true,
        ),
        case(
            "CC-SK-007",
            CLAUDE_SKILL,
            "---\nname: my-skill\ndescription: Deploys\nallowed-tools: Read, Bash # shell\n---\nBody\n",
            "---\nname: my-skill\ndescription: Deploys\nallowed-tools: Read, Bash(git:*) # shell\n---\nBody\n",
            Frontmatter,
            true,
        ),
        case(
            "COP-009",
            ".github/agents/reviewer.agent.md",
            "---\ndescription: Reviews code\ntarget: \"VSCode\" # editor\n---\nBody\n",
            "---\ndescription: Reviews code\ntarget: \"vscode\" # editor\n---\nBody\n",
            Frontmatter,
            true,
        ),
        case(
            "COP-005",
            ".github/instructions/ts.instructions.md",
            "---\napplyTo: \"**/*.ts\"\nexcludeAgent: 'Code-Review'\n---\nBody\n",
            "---\napplyTo: \"**/*.ts\"\nexcludeAgent: 'code-review'\n---\nBody\n",
            Frontmatter,
            true,
        ),
        case(
            "REF-003",
            "CLAUDE.md",
            "# Project\n\n@docs/setup.md\n- @docs/setup.md\n",
            "# Project\n\n@docs/setup.md\n",
            FirstLine("\u{dc}n\u{ef}c\u{f6}de \u{65e5}\u{672c}\u{8a9e}\n\n"),
            true,
        ),
        case(
            "CDX-CFG-035",
            ".codex/config.toml",
            "default_permissions = \":Workspace\" # profile\n",
            "default_permissions = \":workspace\" # profile\n",
            FirstLine("# h\u{e9}llo \u{65e5}\u{672c}\u{8a9e}\n"),
            true,
        ),
        case(
            "CC-HK-013",
            SETTINGS,
            prompt_hook(
                "            \"type\": \"prompt\",\n            \"async\": true,\n            \"prompt\": \"Check the work\"",
            ),
            prompt_hook(
                "            \"type\": \"prompt\",\n            \"prompt\": \"Check the work\"",
            ),
            Json(WITH_ENV.0, WITH_ENV.1),
            false,
        ),
        case(
            "CC-HK-015",
            SETTINGS,
            prompt_hook(
                "            \"type\": \"command\",\n            \"command\": \"echo done\",\n            \"model\": \"haiku\"",
            ),
            prompt_hook(
                "            \"type\": \"command\",\n            \"command\": \"echo done\"",
            ),
            Json(WITH_ENV.0, WITH_ENV.1),
            false,
        ),
        case(
            "CC-HK-018",
            SETTINGS,
            "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"matcher\": \"Bash\",\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n",
            "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"echo done\" }]\n      }\n    ]\n  }\n}\n",
            Json(WITH_ENV.0, WITH_ENV.1),
            false,
        ),
        case(
            "CUR-011",
            ".cursor/hooks.json",
            "{\n  \"version\": 1,\n  \"hooks\": {\n    \"sessionStart\": [{ \"command\": \"./hello.sh\" }],\n    \"beforeShellExec\": [{ \"command\": \"./check.sh\" }]\n  }\n}\n",
            "{\n  \"version\": 1,\n  \"hooks\": {\n    \"sessionStart\": [{ \"command\": \"./hello.sh\" }],\n    \"beforeShellExecution\": [{ \"command\": \"./check.sh\" }]\n  }\n}\n",
            Json("./hello.sh", "./h\u{e9}llo \u{65e5}\u{672c}\u{8a9e}.sh"),
            false,
        ),
        case(
            "CC-PL-007",
            PLUGIN,
            "{\n  \"name\": \"demo\",\n  \"description\": \"A demo\",\n  \"commands\": [\"cmds/run.md\"]\n}\n",
            "{\n  \"name\": \"demo\",\n  \"description\": \"A demo\",\n  \"commands\": [\"./cmds/run.md\"]\n}\n",
            Json("A demo", "H\u{e9}llo \u{65e5}\u{672c}\u{8a9e}"),
            false,
        ),
        case(
            "CDX-PL-003",
            CODEX_PLUGIN,
            "{\n  \"description\": \"A demo\",\n  \"name\": \"\",\n  \"version\": \"1.0.0\"\n}\n",
            "{\n  \"description\": \"A demo\",\n  \"name\": \"my-codex-plugin\",\n  \"version\": \"1.0.0\"\n}\n",
            Json("A demo", "H\u{e9}llo \u{65e5}\u{672c}\u{8a9e}"),
            false,
        ),
        case(
            "KR-AG-015",
            KIRO_AGENT,
            "{\n  \"name\": \"dev\",\n  \"allowedTools\": []\n}\n",
            "{\n  \"name\": \"dev\"\n}\n",
            Json("\"dev\"", "\"d\u{e9}v \u{65e5}\u{672c}\u{8a9e}\""),
            false,
        ),
    ];
    for &(rule, path, key, bad, good) in SKILL_SCALAR_FIXES {
        cases.push(case(
            rule,
            path,
            skill(key, bad),
            skill(key, good),
            Frontmatter,
            true,
        ));
    }
    for &(rule, key, bad, good) in AGENT_SCALAR_FIXES {
        cases.push(case(
            rule,
            CLAUDE_AGENT,
            agent(key, bad),
            agent(key, good),
            Frontmatter,
            false,
        ));
    }
    for &(rule, path, added, existing) in FRONTMATTER_INSERTS {
        cases.push(case(
            rule,
            path,
            frontmatter_file(&[existing], ""),
            frontmatter_file(&[added, existing], ""),
            FrontmatterInsert,
            path != CLAUDE_AGENT,
        ));
    }
    cases
}

#[test]
fn changed_fixes_hold_on_crlf_behind_a_bom_and_after_multi_byte_text() {
    let run = |case: &Case, variant: &str, content: &str, expected: &str| {
        assert_eq!(
            fixed(case.path, content, case.rule).as_deref(),
            Some(expected),
            "{} ({variant})",
            case.rule
        );
    };
    let cases = changed_fix_cases();
    // Each rule this audit changed has a row.
    assert_eq!(cases.len(), 34);
    for case in &cases {
        run(case, "as written", &case.content, &case.expected);
        // The pipeline hands the validators LF text and the fixed file is
        // written with LF endings.
        run(
            case,
            "CRLF",
            &case.content.replace('\n', "\r\n"),
            &case.expected,
        );
        if case.bom {
            run(
                case,
                "BOM",
                &format!("\u{feff}{}", case.content),
                &format!("\u{feff}{}", case.expected),
            );
        }
        let (find, replace) = match case.shape {
            Shape::Frontmatter => (
                "---\n",
                "---\n# h\u{e9}llo w\u{f6}rld \u{65e5}\u{672c}\u{8a9e}\n",
            ),
            Shape::FrontmatterInsert => continue,
            Shape::FirstLine(line) => ("", line),
            Shape::Json(find, replace) => (find, replace),
        };
        assert!(case.content.contains(find) && case.expected.contains(find));
        run(
            case,
            "multi-byte text first",
            &case.content.replacen(find, replace, 1),
            &case.expected.replacen(find, replace, 1),
        );
    }
}

// ---------------------------------------------------------------------------
// Pull request review: comments after a removed key, renames onto an
// existing key, list items with content, the opening line, bare Bash, and
// a blank plugin name next to author.name
// ---------------------------------------------------------------------------

#[test]
fn key_removal_keeps_a_comment_after_a_value_that_uses_an_anchor() {
    // The entry alone does not parse (the anchor is in another key), so the
    // comment was taken for part of the value and went with it.
    let content = "---\ndescription: &d TS rules\nglobs: *d\n  # applies to the web app\nalwaysApply: true\n---\nBody\n";
    assert_eq!(
        fixed(CURSOR_RULE, content, "CUR-007").as_deref(),
        Some(
            "---\ndescription: &d TS rules\n  # applies to the web app\nalwaysApply: true\n---\nBody\n"
        )
    );
}

#[test]
fn key_removal_keeps_a_comment_below_a_block_scalar_that_ends_in_hash_lines() {
    // The last line of the scalar starts with `#` and is text; the line
    // below it is a comment. Both were tried as one run and both went.
    let content = "---\nnotes: |\n    first\n    # part of the text\n  # about the paths\npaths: \"src/**\"\n---\nBody\n";
    assert_eq!(
        fixed(CLAUDE_RULE, content, "CC-MEM-012").as_deref(),
        Some("---\n  # about the paths\npaths: \"src/**\"\n---\nBody\n")
    );
}

fn cursor_hooks(events: &[&str]) -> String {
    let members: Vec<String> = events
        .iter()
        .map(|event| format!("    \"{event}\": [{{ \"command\": \"./{event}.sh\" }}]"))
        .collect();
    format!(
        "{{\n  \"version\": 1,\n  \"hooks\": {{\n{}\n  }}\n}}\n",
        members.join(",\n")
    )
}

#[test]
fn cur_011_does_not_rename_onto_a_key_that_exists_or_is_claimed_twice() {
    // Before: the rename left two "beforeShellExecution" keys, and a JSON
    // reader keeps one of the two hook lists.
    let content = cursor_hooks(&["beforeShellExec", "beforeShellExecution"]);
    assert_eq!(fixed(".cursor/hooks.json", &content, "CUR-011"), None);
    let content = cursor_hooks(&["beforeShellExec", "beforeShellExecutio"]);
    assert_eq!(fixed(".cursor/hooks.json", &content, "CUR-011"), None);
    // One unknown event next to a different valid one keeps its fix.
    assert_eq!(
        fixed(
            ".cursor/hooks.json",
            &cursor_hooks(&["sessionStart", "beforeShellExec"]),
            "CUR-011"
        ),
        Some(cursor_hooks(&["sessionStart", "beforeShellExecution"]))
            .map(|fixed| { fixed.replace("./beforeShellExecution.sh", "./beforeShellExec.sh") })
    );
}

fn claude_hooks(events: &[&str]) -> String {
    let members: Vec<String> = events
        .iter()
        .map(|event| {
            format!(
                "    \"{event}\": [{{ \"matcher\": \"Bash\", \"hooks\": [{{ \"type\": \"command\", \"command\": \"echo {event}\" }}] }}]"
            )
        })
        .collect();
    format!("{{\n  \"hooks\": {{\n{}\n  }}\n}}\n", members.join(",\n"))
}

#[test]
fn cc_hk_001_does_not_rename_onto_a_key_that_exists_or_is_claimed_twice() {
    let content = claude_hooks(&["pretooluse", "PreToolUse"]);
    assert_eq!(fixed(SETTINGS, &content, "CC-HK-001"), None);
    let content = claude_hooks(&["pretooluse", "PreToolUs"]);
    assert_eq!(fixed(SETTINGS, &content, "CC-HK-001"), None);
    assert_eq!(
        fixed(SETTINGS, &claude_hooks(&["Stop", "PreToolUs"]), "CC-HK-001"),
        Some(claude_hooks(&["Stop", "PreToolUse"]).replace("echo PreToolUse", "echo PreToolUs"))
    );
}

fn kiro_agent_hooks(triggers: &[&str]) -> String {
    let members: Vec<String> = triggers
        .iter()
        .map(|trigger| format!("    \"{trigger}\": [{{ \"command\": \"echo {trigger}\" }}]"))
        .collect();
    format!(
        "{{\n  \"name\": \"dev\",\n  \"hooks\": {{\n{}\n  }}\n}}\n",
        members.join(",\n")
    )
}

#[test]
fn kr_hk_005_does_not_rename_two_keys_to_the_same_trigger() {
    let content = kiro_agent_hooks(&["PreToolUse", "pretooluse"]);
    assert_eq!(fixed(KIRO_AGENT, &content, "KR-HK-005"), None);
    assert_eq!(
        fixed(KIRO_AGENT, &kiro_agent_hooks(&["PreToolUse"]), "KR-HK-005"),
        Some(kiro_agent_hooks(&["preToolUse"]).replace("echo preToolUse", "echo PreToolUse"))
    );
}

#[test]
fn ref_003_keeps_a_list_item_that_something_after_it_can_belong_to() {
    for (what, after) in [
        ("a block quote under the item", "  > Setup notes\n"),
        ("a block quote at the margin", "> Setup notes\n"),
        ("a lazy continuation line", "continues the item\n"),
        ("a child indented with a tab", "\t- child\n"),
        (
            "a paragraph indented with a tab",
            "\n\tmore about the item\n",
        ),
        ("a fenced block", "~~~\ncode\n~~~\n"),
        // Seven `#` are not a heading and ten digits are not a list marker,
        // so both lines are paragraph text that continues the item.
        ("seven hashes", "####### Read this first\n"),
        ("a ten-digit number and a dot", "1234567890. next\n"),
        // A new ordered list can follow paragraph text without a blank line
        // only when it starts at 1, so this line continues the bullet item.
        ("an ordered marker that is not 1", "123456789. next\n"),
        ("a bullet with nothing after it", "-\n"),
    ] {
        let content = format!("@docs/setup.md\n\n  - @docs/setup.md\n{after}");
        assert_eq!(fixed("CLAUDE.md", &content, "REF-003"), None, "{what}");
    }
    // The same inside a block quote: a deeper quote belongs to the item.
    let content = "@docs/setup.md\n\n> - @docs/setup.md\n> > Setup notes\n";
    assert_eq!(fixed("CLAUDE.md", content, "REF-003"), None);
    // A tab between the marker and the import has no column to rely on.
    let content = "@docs/setup.md\n\n-\t@docs/setup.md\n";
    assert_eq!(fixed("CLAUDE.md", content, "REF-003"), None);
}

#[test]
fn ref_003_ordered_items_go_on_with_their_own_list_only() {
    // The next item of the import's own ordered list goes on with that list.
    let content = "@docs/setup.md\n\n3. @docs/setup.md\n4. next\n";
    assert_eq!(
        fixed("CLAUDE.md", content, "REF-003").as_deref(),
        Some("@docs/setup.md\n\n4. next\n")
    );
    // Another delimiter would start a new list, which cannot follow the
    // item's text unless it starts at 1.
    let content = "@docs/setup.md\n\n3. @docs/setup.md\n4) next\n";
    assert_eq!(fixed("CLAUDE.md", content, "REF-003"), None);
    let content = "@docs/setup.md\n\n3. @docs/setup.md\n1) next\n";
    assert_eq!(
        fixed("CLAUDE.md", content, "REF-003").as_deref(),
        Some("@docs/setup.md\n\n1) next\n")
    );
}

#[test]
fn ref_003_still_removes_a_list_item_that_stands_alone() {
    for (what, after) in [
        ("the last line", ""),
        ("a sibling item", "  - @docs/api.md\n"),
        ("an item of the parent list", "- next\n"),
        ("an ordered item", "1. next\n"),
        ("a heading", "## Next\n"),
        ("a six-hash heading", "###### Next\n"),
        ("a blank line and a paragraph", "\nNext paragraph.\n"),
        (
            "a blank line and text at the item's indentation",
            "\n  Next paragraph.\n",
        ),
    ] {
        let content = format!("@docs/setup.md\n\n  - @docs/setup.md\n{after}");
        assert_eq!(
            fixed("CLAUDE.md", &content, "REF-003"),
            Some(format!("@docs/setup.md\n\n{after}")),
            "{what}"
        );
    }
    let content = "@docs/setup.md\n\n> - @docs/setup.md\n> - @docs/api.md\n";
    assert_eq!(
        fixed("CLAUDE.md", content, "REF-003").as_deref(),
        Some("@docs/setup.md\n\n> - @docs/api.md\n")
    );
}

#[test]
fn frontmatter_insert_goes_below_an_opening_line_with_trailing_spaces() {
    // Gemini skills allow spaces after the opening `---`. The splitter
    // then starts the frontmatter right after the dashes, and the new key
    // was written on the delimiter line (`---description: ...`).
    let path = ".gemini/skills/my-skill/SKILL.md";
    let expected = "--- \ndescription: TODO - add skill description\nname: my-skill\n---\nBody\n";
    assert_eq!(
        fixed(path, "--- \nname: my-skill\n---\nBody\n", "AS-003").as_deref(),
        Some(expected)
    );
    assert_eq!(
        fixed(path, "--- \r\nname: my-skill\r\n---\r\nBody\r\n", "AS-003").as_deref(),
        Some(expected)
    );
}

#[test]
fn cc_sk_007_scopes_the_bare_bash_not_the_word_inside_another_entry() {
    // Before: the first "Bash" not followed by "(" is the one in
    // `echo Bash`, and that one was rewritten.
    let file = |tools: &str| {
        format!("---\nname: my-skill\ndescription: Deploys\nallowed-tools: {tools}\n---\nBody\n")
    };
    assert_eq!(
        fixed(CLAUDE_SKILL, &file("Bash(echo Bash), Bash"), "CC-SK-007"),
        Some(file("Bash(echo Bash), Bash(git:*)"))
    );
    assert_eq!(
        fixed(
            CLAUDE_SKILL,
            &file("\"Bash, Read(Bash notes), Bash\""),
            "CC-SK-007"
        ),
        Some(file("\"Bash(git:*), Read(Bash notes), Bash(git:*)\""))
    );
}

#[test]
fn cc_sk_007_offers_no_fix_when_the_value_is_not_the_text_of_the_entry() {
    // An escape in the quoted value: the offsets of the parsed value are
    // not offsets into the file.
    let content =
        "---\nname: my-skill\ndescription: Deploys\nallowed-tools: \"Read,\\tBash\"\n---\nBody\n";
    assert_eq!(fixed(CLAUDE_SKILL, content, "CC-SK-007"), None);
}

#[test]
fn plugin_name_fix_fills_the_blank_top_level_name_next_to_author_name() {
    // Before the audit the text search gave up on two "name" strings; the
    // parser has the top-level one.
    let content = "{\n  \"name\": \"\",\n  \"version\": \"1.0.0\",\n  \"author\": { \"name\": \"Jane Doe\" }\n}\n";
    assert_eq!(
        fixed(CODEX_PLUGIN, content, "CDX-PL-003").as_deref(),
        Some(
            "{\n  \"name\": \"my-codex-plugin\",\n  \"version\": \"1.0.0\",\n  \"author\": { \"name\": \"Jane Doe\" }\n}\n"
        )
    );
    assert_eq!(
        fixed(PLUGIN, content, "CC-PL-005").as_deref(),
        Some(
            "{\n  \"name\": \"my-plugin\",\n  \"version\": \"1.0.0\",\n  \"author\": { \"name\": \"Jane Doe\" }\n}\n"
        )
    );
}
