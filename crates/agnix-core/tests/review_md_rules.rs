//! REVIEW.md rules (CC-RV-001..004 and KR-RV-001) through the real pipeline:
//! evidence-based typing, registry and validator.
//!
//! The repository root is the project root of the run, or the nearest
//! directory with `.git` for a single file. Each test builds its repository
//! in a temp dir with a `.git` folder, and the checked-in fixtures under
//! `tests/fixtures/review-md/` are copied into one, so both ways of finding
//! the root give the same directory.

use agnix_core::{
    Diagnostic, DiagnosticLevel, FileType, LintConfig, resolve_file_type, validate_project,
};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Write `files` into a new repository (a temp dir with a `.git` folder).
fn repo(files: &[(&str, &str)]) -> TempDir {
    let temp = TempDir::new().unwrap();
    fs::create_dir(temp.path().join(".git")).unwrap();
    for (rel, content) in files {
        write(temp.path(), rel, content);
    }
    temp
}

fn write(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A checked-in fixture copied into its own repository.
fn fixture_repo(name: &str) -> TempDir {
    let temp = TempDir::new().unwrap();
    fs::create_dir(temp.path().join(".git")).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/review-md")
        .join(name);
    copy_dir(&fixture, temp.path());
    temp
}

fn lint_with(root: &Path, config: &LintConfig) -> Vec<Diagnostic> {
    validate_project(root, config)
        .unwrap()
        .diagnostics
        .into_iter()
        .filter(|d| d.rule.starts_with("CC-RV-") || d.rule.starts_with("KR-RV-"))
        .collect()
}

fn lint(root: &Path) -> Vec<Diagnostic> {
    lint_with(root, &LintConfig::default())
}

/// (rule, path below the root with forward slashes, line), sorted.
fn found(root: &Path, diagnostics: &[Diagnostic]) -> Vec<(String, String, usize)> {
    let root = root.canonicalize().unwrap();
    let mut found: Vec<_> = diagnostics
        .iter()
        .map(|d| {
            let file = d.file.canonicalize().unwrap_or_else(|_| d.file.clone());
            let rel = file
                .strip_prefix(&root)
                .unwrap_or(&file)
                .to_string_lossy()
                .replace('\\', "/");
            (d.rule.clone(), rel, d.line)
        })
        .collect();
    found.sort();
    found
}

fn hit(rule: &str, file: &str, line: usize) -> (String, String, usize) {
    (rule.to_string(), file.to_string(), line)
}

const CLAUDE: (&str, &str) = ("CLAUDE.md", "# Project\n");

// ===== Fixtures =====

#[test]
fn claude_fixture_reports_each_include_and_the_skipped_directory() {
    let temp = fixture_repo("claude");
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        [
            // Under tests/: skipped whole.
            hit("CC-RV-001", "services/billing/tests/REVIEW.md", 1),
            // Review-Api.md (case), docs/review-rules.md (subdirectory path),
            // review-missing.md (no file), the absent skill.
            hit("CC-RV-003", "REVIEW.md", 6),
            hit("CC-RV-003", "REVIEW.md", 7),
            hit("CC-RV-003", "REVIEW.md", 8),
            hit("CC-RV-003", "REVIEW.md", 10),
            // An include in a subdirectory REVIEW.md stays plain text.
            hit("CC-RV-003", "services/billing/REVIEW.md", 3),
        ],
        "{diagnostics:?}"
    );
    // The skipped test directory is a note; the include problems are warnings.
    for diagnostic in &diagnostics {
        let expected = if diagnostic.rule == "CC-RV-001" {
            DiagnosticLevel::Info
        } else {
            DiagnosticLevel::Warning
        };
        assert_eq!(diagnostic.level, expected, "{diagnostic:?}");
    }
    // Every message names the reviewer that applies the rule.
    assert!(
        diagnostics
            .iter()
            .all(|d| d.message.contains("Code Review service")),
        "{diagnostics:?}"
    );
    let case = diagnostics
        .iter()
        .find(|d| d.line == 6 && d.file.ends_with("REVIEW.md"))
        .unwrap();
    assert!(case.message.contains("review-api.md"), "{case:?}");
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &LintConfig::default()),
        FileType::ReviewMd
    );
}

#[test]
fn valid_fixtures_are_clean() {
    for name in ["valid", "kiro"] {
        let temp = fixture_repo(name);
        let diagnostics = lint(temp.path());
        assert!(diagnostics.is_empty(), "{name}: {diagnostics:?}");
        assert_eq!(
            resolve_file_type(&temp.path().join("REVIEW.md"), &LintConfig::default()),
            FileType::ReviewMd,
            "{name}"
        );
    }
}

// ===== Which REVIEW.md files are review instructions =====

#[test]
fn review_md_without_claude_code_or_kiro_stays_generic_markdown() {
    // The same problems as the claude fixture, in a repository that shows
    // neither tool.
    let temp = repo(&[
        ("REVIEW.md", "# Review\n\n@docs/rules.md\n@missing.md\n"),
        ("docs/rules.md", "# Rules\n"),
        ("services/tests/REVIEW.md", "# Tests\n"),
    ]);
    assert!(lint(temp.path()).is_empty());
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &LintConfig::default()),
        FileType::GenericMarkdown
    );
}

#[test]
fn review_md_that_another_directory_claims_keeps_its_type() {
    let temp = repo(&[
        CLAUDE,
        (".kiro/steering/REVIEW.md", "# Review steering\n"),
        (".claude/rules/REVIEW.md", "# Review rule\n"),
        (".cursor/rules/REVIEW.md", "# Review rule\n"),
        (
            "agents/REVIEW.md",
            "---\nname: review\ndescription: Reviews\n---\nReview.\n",
        ),
        ("src/review.md", "# Lowercase is another file\n"),
        ("src/REVIEW.md", "# Source review\n"),
    ]);
    let config = LintConfig::default();
    for (rel, expected) in [
        (".kiro/steering/REVIEW.md", FileType::KiroSteering),
        (".claude/rules/REVIEW.md", FileType::ClaudeRule),
        (".cursor/rules/REVIEW.md", FileType::CursorRule),
        ("agents/REVIEW.md", FileType::Agent),
        ("src/review.md", FileType::GenericMarkdown),
        ("src/REVIEW.md", FileType::ReviewMd),
    ] {
        assert_eq!(
            resolve_file_type(&temp.path().join(rel), &config),
            expected,
            "{rel}"
        );
    }
}

#[test]
fn review_md_that_was_never_linted_stays_unlinted() {
    // Path detection skips Markdown in documentation folders and under
    // .github/. A REVIEW.md there keeps that, with and without a reviewer in
    // the repository: only a file that was generic Markdown can become
    // review instructions.
    let skipped = [
        "docs/REVIEW.md",
        "doc/REVIEW.md",
        "documentation/REVIEW.md",
        "wiki/REVIEW.md",
        "examples/REVIEW.md",
        "api-docs/REVIEW.md",
        ".github/REVIEW.md",
        "services/docs/REVIEW.md",
        "docs/billing/REVIEW.md",
    ];
    // A broken include and an unclosed tag would be reported if the file
    // were linted at all.
    let content = "# Review\n\n@missing-rules.md\n\n<example>\nunclosed\n";
    for evidence in [
        vec![],
        vec![CLAUDE],
        vec![KIRO],
        vec![CLAUDE, KIRO, KIRO_WORKFLOW],
    ] {
        let mut files: Vec<(&str, &str)> = evidence.clone();
        files.extend(skipped.iter().map(|rel| (*rel, content)));
        let temp = repo(&files);
        let config = LintConfig::default();
        for rel in skipped {
            let path = temp.path().join(rel);
            assert_eq!(
                agnix_core::detect_file_type(&path),
                FileType::Unknown,
                "{rel}"
            );
            assert_eq!(
                resolve_file_type(&path, &config),
                FileType::Unknown,
                "{rel} with {} evidence files",
                evidence.len()
            );
        }
        let result = validate_project(temp.path(), &config).unwrap();
        let on_review: Vec<_> = result
            .diagnostics
            .iter()
            .filter(|d| d.file.ends_with("REVIEW.md"))
            .collect();
        assert!(on_review.is_empty(), "{on_review:?}");
    }
}

#[test]
fn kiro_alone_types_only_the_root_review_md() {
    // Kiro reviewer reads the root file only, so with no Claude Code in the
    // repository a subdirectory REVIEW.md stays generic Markdown.
    for evidence in [KIRO, KIRO_WORKFLOW] {
        let temp = repo(&[
            evidence,
            ("REVIEW.md", "# Root\n"),
            ("services/billing/REVIEW.md", "# Billing\n"),
        ]);
        let config = LintConfig::default();
        assert_eq!(
            resolve_file_type(&temp.path().join("REVIEW.md"), &config),
            FileType::ReviewMd,
            "{}",
            evidence.0
        );
        assert_eq!(
            resolve_file_type(&temp.path().join("services/billing/REVIEW.md"), &config),
            FileType::GenericMarkdown,
            "{}",
            evidence.0
        );
    }
    // With Claude Code as well, the Code Review service reads both.
    let temp = repo(&[
        KIRO,
        CLAUDE,
        ("REVIEW.md", "# Root\n"),
        ("services/billing/REVIEW.md", "# Billing\n"),
    ]);
    let config = LintConfig::default();
    for rel in ["REVIEW.md", "services/billing/REVIEW.md"] {
        assert_eq!(
            resolve_file_type(&temp.path().join(rel), &config),
            FileType::ReviewMd,
            "{rel}"
        );
    }
    // A Kiro CLI pinned before the reviewer has no reviewer to read the file.
    let temp = repo(&[KIRO, ("REVIEW.md", "# Root\n")]);
    let mut pinned = LintConfig::default();
    pinned.tool_versions_mut().kiro = Some("3.8.0".to_string());
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &pinned),
        FileType::GenericMarkdown
    );
}

#[test]
fn selected_tools_decide_without_looking_at_the_repository() {
    let files = [
        ("REVIEW.md", "# Review\n\n@missing.md\n"),
        ("services/tests/REVIEW.md", "# Tests\n"),
    ];
    let tools = |names: &[&str]| {
        LintConfig::builder()
            .tools(names.iter().map(|name| name.to_string()).collect())
            .build()
            .unwrap()
    };
    // Claude Code selected: no .claude/ or CLAUDE.md needed.
    let temp = repo(&files);
    let diagnostics = lint_with(temp.path(), &tools(&["claude-code"]));
    assert_eq!(
        found(temp.path(), &diagnostics),
        [
            hit("CC-RV-001", "services/tests/REVIEW.md", 1),
            hit("CC-RV-003", "REVIEW.md", 3),
        ]
    );
    // Only Kiro selected: the Claude Code rules stay off even with CLAUDE.md.
    let temp = repo(&[files[0], files[1], CLAUDE]);
    assert!(lint_with(temp.path(), &tools(&["kiro"])).is_empty());
    // Another tool selected: REVIEW.md is not review instructions at all.
    assert!(lint_with(temp.path(), &tools(&["cursor"])).is_empty());
}

// ===== CC-RV-001 =====

#[test]
fn cc_rv_001_reports_test_code_directories_only() {
    // Every skipped file carries an include that would be reported if the
    // file were checked further.
    let skipped = "# Skipped\n\n@root-rules.md\n";
    let temp = repo(&[
        CLAUDE,
        ("REVIEW.md", "# Root\n"),
        ("root-rules.md", "- A rule.\n"),
        // Test code, whole names, any case: a team's own review rules.
        ("pkg/Tests/REVIEW.md", skipped),
        ("web/__tests__/REVIEW.md", skipped),
        ("services/billing/test/unit/REVIEW.md", skipped),
        // Skipped by the service as well, but these hold test data, generated
        // output or other people's code, so there is no finding at all.
        ("vendor/libfoo/REVIEW.md", skipped),
        ("web/third_party/REVIEW.md", skipped),
        ("api/__snapshots__/REVIEW.md", skipped),
        ("tests/fixtures/project/REVIEW.md", skipped),
        ("testdata/REVIEW.md", skipped),
        ("samples/app/REVIEW.md", skipped),
        ("src/generated/REVIEW.md", skipped),
        ("tests/vendor/REVIEW.md", skipped),
        // "so `Tests` matches and `integration-tests` doesn't"
        ("integration-tests/REVIEW.md", "# Read\n"),
        ("testing/REVIEW.md", "# Read\n"),
        ("services/billing/REVIEW.md", "# Read\n"),
    ]);
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        [
            hit("CC-RV-001", "pkg/Tests/REVIEW.md", 1),
            hit("CC-RV-001", "services/billing/test/unit/REVIEW.md", 1),
            hit("CC-RV-001", "web/__tests__/REVIEW.md", 1),
        ],
        "{diagnostics:?}"
    );
    assert!(diagnostics.iter().all(|d| d.level == DiagnosticLevel::Info));
    let tests = diagnostics
        .iter()
        .find(|d| d.file.ends_with("pkg/Tests/REVIEW.md"))
        .unwrap();
    assert!(tests.message.contains("'Tests'"), "{tests:?}");
    assert!(tests.message.contains("Code Review service"), "{tests:?}");
}

#[test]
fn cc_rv_001_never_reports_the_root_file() {
    // A repository checked out into a directory named like a skipped one.
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("vendor");
    fs::create_dir_all(root.join(".git")).unwrap();
    write(&root, "CLAUDE.md", "# Project\n");
    write(&root, "REVIEW.md", "# Root\n");
    assert!(lint(&root).is_empty());
}

// ===== CC-RV-002 =====

#[test]
fn cc_rv_002_subdirectory_file_over_the_shared_budget() {
    for (size, reported) in [(150_000, false), (150_001, true)] {
        let body = "x".repeat(size);
        let temp = repo(&[CLAUDE, ("services/billing/REVIEW.md", &body)]);
        let diagnostics = lint(temp.path());
        assert_eq!(
            found(temp.path(), &diagnostics),
            if reported {
                vec![hit("CC-RV-002", "services/billing/REVIEW.md", 1)]
            } else {
                vec![]
            },
            "{size}"
        );
    }
}

#[test]
fn cc_rv_002_include_that_reaches_the_combined_limit_is_skipped() {
    let root = "# Review\n\n@a.md\n@b.md\n";
    let a = "a".repeat(100_000);
    for (b_size, reported) in [
        // Under 150,000 combined.
        (150_000 - 100_000 - root.len() - 1, false),
        // Exactly 150,000: "A file that would reach the byte limit is skipped".
        (150_000 - 100_000 - root.len(), true),
    ] {
        let b = "b".repeat(b_size);
        let temp = repo(&[CLAUDE, ("REVIEW.md", root), ("a.md", &a), ("b.md", &b)]);
        let diagnostics = lint(temp.path());
        assert_eq!(
            found(temp.path(), &diagnostics),
            if reported {
                vec![hit("CC-RV-002", "REVIEW.md", 4)]
            } else {
                vec![]
            },
            "{b_size}"
        );
    }
    // A skipped file leaves room for a smaller one after it.
    let big = "b".repeat(60_000);
    let small = "c".repeat(10_000);
    let temp = repo(&[
        CLAUDE,
        ("REVIEW.md", "# Review\n\n@a.md\n@b.md\n@c.md\n"),
        ("a.md", &a),
        ("b.md", &big),
        ("c.md", &small),
    ]);
    assert_eq!(
        found(temp.path(), &lint(temp.path())),
        [hit("CC-RV-002", "REVIEW.md", 4)]
    );
}

#[test]
fn cc_rv_002_large_root_file_alone_is_not_reported() {
    // The page states the combined limit for includes only.
    let body = format!("# Review\n\n{}\n", "x".repeat(200_000));
    let temp = repo(&[CLAUDE, ("REVIEW.md", &body)]);
    assert!(lint(temp.path()).is_empty());
}

#[test]
fn cc_rv_002_skill_file_over_30000_bytes() {
    let skill = |size: usize| {
        let head = "---\nname: api-review\ndescription: Use when reviewing the API\n---\n";
        format!("{head}{}", "s".repeat(size - head.len()))
    };
    for (size, reported) in [(30_000, false), (30_001, true)] {
        let temp = repo(&[
            CLAUDE,
            (
                "REVIEW.md",
                "# Review\n\n@.claude/skills/api-review/SKILL.md\n",
            ),
            (".claude/skills/api-review/SKILL.md", &skill(size)),
        ]);
        let diagnostics = lint(temp.path());
        assert_eq!(
            found(temp.path(), &diagnostics),
            if reported {
                vec![hit("CC-RV-002", "REVIEW.md", 3)]
            } else {
                vec![]
            },
            "{size}"
        );
    }
}

// ===== CC-RV-003 =====

#[test]
fn cc_rv_003_lines_whose_handling_is_not_documented_are_left_alone() {
    let temp = repo(&[
        CLAUDE,
        (
            "REVIEW.md",
            concat!(
                "# Review\n\n",
                // A mention, an address and a team handle are not includes.
                "@alice\n",
                "@example.com\n",
                "@acme/reviewers\n",
                // Not in the first column, or more than a name on the line.
                "  @indented.md\n",
                "- @listed.md\n",
                "@two words.md\n",
                // Relative and absolute forms the page does not describe.
                "@./local.md\n",
                "@../outside.md\n",
                "@/abs.md\n",
                // Code and comments.
                "```markdown\n@fenced.md\n```\n",
                "<!--\n@commented.md\n-->\n",
                "Use `@inline.md` in prose.\n",
            ),
        ),
    ]);
    let diagnostics = lint(temp.path());
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn cc_rv_003_include_targets_never_leave_the_repository() {
    // A file outside the repository that each line below would reach. A
    // finding on any of them would tell whether that file exists.
    let outer = TempDir::new().unwrap();
    write(outer.path(), "outside.md", "- Not ours.\n");
    write(
        outer.path(),
        "secrets/SKILL.md",
        "---\nname: x\ndescription: y\n---\n",
    );
    let root = outer.path().join("repo");
    fs::create_dir_all(root.join(".git")).unwrap();
    write(&root, "CLAUDE.md", "# Project\n");
    write(&root, "docs/rules.md", "- A rule.\n");
    let lines = concat!(
        "# Review\n\n",
        "@../outside.md\n",
        "@docs/../../outside.md\n",
        "@docs/../docs/rules.md\n",
        "@..\n",
        "@.claude/skills/../../../secrets/SKILL.md\n",
        "@.claude/skills/../SKILL.md\n",
    );
    write(&root, "REVIEW.md", lines);
    write(&root, "services/billing/REVIEW.md", lines);
    let diagnostics = lint(&root);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn cc_rv_003_missing_skill_include_counts_toward_the_eight() {
    // "a path of this form that matches no file is skipped and counted":
    // the stale skill line takes a place, so the eighth file is the ninth
    // include and is dropped.
    let names: Vec<String> = (1..=8).map(|n| format!("rules-{n}.md")).collect();
    let lines: String = names
        .iter()
        .map(|name| {
            format!(
                "@{name}
"
            )
        })
        .collect();
    let review = format!(
        "# Review

@.claude/skills/gone/SKILL.md
{lines}"
    );
    let mut owned = vec![
        (
            "CLAUDE.md".to_string(),
            "# Project
"
            .to_string(),
        ),
        ("REVIEW.md".to_string(), review),
    ];
    owned.extend(names.iter().map(|name| {
        (
            name.clone(),
            "- A rule.
"
            .to_string(),
        )
    }));
    let borrowed: Vec<(&str, &str)> = owned
        .iter()
        .map(|(rel, content)| (rel.as_str(), content.as_str()))
        .collect();
    let temp = repo(&borrowed);
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        vec![
            hit("CC-RV-003", "REVIEW.md", 3),
            hit("CC-RV-003", "REVIEW.md", 11),
        ]
    );

    // The stale line in ninth place: it is reported as missing, and the
    // first file after it is the one reported as dropped, once.
    let names: Vec<String> = (1..=10).map(|n| format!("rules-{n}.md")).collect();
    let first: String = names[..8]
        .iter()
        .map(|name| {
            format!(
                "@{name}
"
            )
        })
        .collect();
    let rest: String = names[8..]
        .iter()
        .map(|name| {
            format!(
                "@{name}
"
            )
        })
        .collect();
    let review = format!(
        "# Review

{first}@.claude/skills/gone/SKILL.md
{rest}"
    );
    let mut owned = vec![
        (
            "CLAUDE.md".to_string(),
            "# Project
"
            .to_string(),
        ),
        ("REVIEW.md".to_string(), review),
    ];
    owned.extend(names.iter().map(|name| {
        (
            name.clone(),
            "- A rule.
"
            .to_string(),
        )
    }));
    let borrowed: Vec<(&str, &str)> = owned
        .iter()
        .map(|(rel, content)| (rel.as_str(), content.as_str()))
        .collect();
    let temp = repo(&borrowed);
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        vec![
            hit("CC-RV-003", "REVIEW.md", 11),
            hit("CC-RV-003", "REVIEW.md", 12),
        ]
    );
}

#[test]
fn cc_rv_003_ninth_include_is_reported_once() {
    let names: Vec<String> = (1..=10).map(|n| format!("rules-{n}.md")).collect();
    let files = |count: usize| -> Vec<(String, String)> {
        let lines: String = names[..count]
            .iter()
            .map(|name| format!("@{name}\n"))
            .collect();
        let mut files = vec![
            ("CLAUDE.md".to_string(), "# Project\n".to_string()),
            ("REVIEW.md".to_string(), format!("# Review\n\n{lines}")),
        ];
        files.extend(
            names[..count]
                .iter()
                .map(|name| (name.clone(), "- A rule.\n".to_string())),
        );
        files
    };
    for (count, expected) in [(8, vec![]), (10, vec![hit("CC-RV-003", "REVIEW.md", 11)])] {
        let owned = files(count);
        let borrowed: Vec<(&str, &str)> = owned
            .iter()
            .map(|(rel, content)| (rel.as_str(), content.as_str()))
            .collect();
        let temp = repo(&borrowed);
        let diagnostics = lint(temp.path());
        assert_eq!(found(temp.path(), &diagnostics), expected, "{count}");
    }
    // The same file on several lines is one file.
    let repeated = format!("# Review\n\n{}", "@rules.md\n".repeat(12));
    let temp = repo(&[
        CLAUDE,
        ("REVIEW.md", &repeated),
        ("rules.md", "- A rule.\n"),
    ]);
    assert!(lint(temp.path()).is_empty());
    // "If you repeat a line, it counts again toward the eight" (skill lines).
    let skills = format!(
        "# Review\n\n{}",
        "@.claude/skills/api-review/SKILL.md\n".repeat(9)
    );
    let temp = repo(&[
        CLAUDE,
        ("REVIEW.md", &skills),
        (
            ".claude/skills/api-review/SKILL.md",
            "---\nname: api-review\ndescription: Use when reviewing the API\n---\nCheck routes.\n",
        ),
    ]);
    assert_eq!(
        found(temp.path(), &lint(temp.path())),
        [hit("CC-RV-003", "REVIEW.md", 11)]
    );
}

#[test]
fn cc_rv_003_skill_paths() {
    let skill =
        "---\nname: api-review\ndescription: Use when reviewing the API\n---\nCheck routes.\n";
    let temp = repo(&[
        CLAUDE,
        (
            "REVIEW.md",
            concat!(
                "# Review\n\n",
                "@.claude/skills/api-review/SKILL.md\n",
                // "with the skill's folder directly under `skills/`": a deeper
                // path is a path into a subdirectory.
                "@.claude/skills/team/deep/SKILL.md\n",
                "@.claude/skills/absent/SKILL.md\n",
            ),
        ),
        (".claude/skills/api-review/SKILL.md", skill),
        (".claude/skills/team/deep/SKILL.md", skill),
    ]);
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        [
            hit("CC-RV-003", "REVIEW.md", 4),
            hit("CC-RV-003", "REVIEW.md", 5),
        ],
        "{diagnostics:?}"
    );
}

#[cfg(unix)]
#[test]
fn cc_rv_003_symlinked_skill_file_is_skipped() {
    let temp = repo(&[
        CLAUDE,
        (
            "REVIEW.md",
            "# Review\n\n@.claude/skills/api-review/SKILL.md\n",
        ),
        (
            "shared/SKILL.md",
            "---\nname: api-review\ndescription: Use when reviewing the API\n---\nCheck routes.\n",
        ),
    ]);
    let folder = temp.path().join(".claude/skills/api-review");
    fs::create_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink(temp.path().join("shared/SKILL.md"), folder.join("SKILL.md"))
        .unwrap();
    let diagnostics = lint(temp.path());
    let review: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.file.ends_with("REVIEW.md"))
        .collect();
    assert_eq!(review.len(), 1, "{diagnostics:?}");
    assert_eq!((review[0].rule.as_str(), review[0].line), ("CC-RV-003", 3));
    assert!(
        review[0].message.contains("symbolic link"),
        "{:?}",
        review[0]
    );
}

#[test]
fn cc_rv_003_subdirectory_review_md_includes() {
    let temp = repo(&[
        CLAUDE,
        ("REVIEW.md", "# Root\n"),
        ("root-rules.md", "- A rule.\n"),
        ("services/billing/local-rules.md", "- A rule.\n"),
        (
            "services/billing/REVIEW.md",
            concat!(
                "# Billing\n\n",
                // Files that exist: an include was meant.
                "@local-rules.md\n",
                "@root-rules.md\n",
                // No such file, and a mention: plain text either way.
                "@absent.md\n",
                "@alice\n",
            ),
        ),
    ]);
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        [
            hit("CC-RV-003", "services/billing/REVIEW.md", 3),
            hit("CC-RV-003", "services/billing/REVIEW.md", 4),
        ],
        "{diagnostics:?}"
    );
}

// ===== CC-RV-004 =====

#[test]
fn cc_rv_004_more_than_64_repository_links() {
    let links = |count: usize| -> String {
        (0..count)
            .map(|n| format!("- [handler {n}](src/handlers/h{n}.ts)\n"))
            .collect()
    };
    for (count, reported) in [(64, false), (65, true)] {
        let body = format!("# Review\n\n{}", links(count));
        let temp = repo(&[CLAUDE, ("REVIEW.md", &body)]);
        let diagnostics = lint(temp.path());
        assert_eq!(
            found(temp.path(), &diagnostics),
            if reported {
                vec![hit("CC-RV-004", "REVIEW.md", 1)]
            } else {
                vec![]
            },
            "{count}"
        );
        if reported {
            assert!(
                diagnostics[0].message.contains("65"),
                "{:?}",
                diagnostics[0]
            );
        }
    }
}

#[test]
fn cc_rv_004_counts_included_files_and_leaves_out_what_the_page_excludes() {
    let links = |count: usize| -> String {
        (0..count)
            .map(|n| format!("- [handler {n}](src/handlers/h{n}.ts)\n"))
            .collect()
    };
    // 40 in REVIEW.md and 30 in an included file: 70 in total.
    let root = format!("# Review\n\n@more.md\n\n{}", links(40));
    let temp = repo(&[CLAUDE, ("REVIEW.md", &root), ("more.md", &links(30))]);
    assert_eq!(
        found(temp.path(), &lint(temp.path())),
        [hit("CC-RV-004", "REVIEW.md", 1)]
    );

    // "Links to `http`, `https`, or `mailto` addresses and to `#` anchors
    // don't count, and neither do links in a skill file." Links in code are
    // not links, and images are left out.
    let excluded: String = (0..30)
        .map(|n| {
            format!(
                "- [site {n}](https://example.com/{n}) [plain {n}](http://example.com/{n}) [mail](mailto:a{n}@example.com) [anchor](#section-{n}) ![shot](img/{n}.png) `[code](src/{n}.ts)`\n"
            )
        })
        .collect();
    let skill = format!(
        "---\nname: api-review\ndescription: Use when reviewing the API\n---\n{}",
        links(80)
    );
    let root = format!(
        "# Review\n\n@.claude/skills/api-review/SKILL.md\n\n{excluded}\n{}",
        links(64)
    );
    let temp = repo(&[
        CLAUDE,
        ("REVIEW.md", &root),
        (".claude/skills/api-review/SKILL.md", &skill),
    ]);
    let diagnostics = lint(temp.path());
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn cc_rv_004_counts_inline_links_only() {
    // Link reference definitions are not counted: a definition is a link only
    // where the text uses it. 64 inline links stay under the limit whatever
    // else the file defines.
    let definitions: String = (0..80)
        .map(|n| format!("[ref{n}]: src/handlers/h{n}.ts\n"))
        .collect();
    let inline: String = (0..64)
        .map(|n| format!("- [handler {n}](src/handlers/h{n}.ts)\n"))
        .collect();
    let body = format!("# Review\n\n{inline}\n{definitions}");
    let temp = repo(&[CLAUDE, ("REVIEW.md", &body)]);
    let diagnostics = lint(temp.path());
    assert!(diagnostics.is_empty(), "{diagnostics:?}");

    // One more inline link crosses it, and the message gives the inline count.
    let body = format!("{body}\nSee [the guide](docs/guide.md).\n");
    let temp = repo(&[CLAUDE, ("REVIEW.md", &body)]);
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        [hit("CC-RV-004", "REVIEW.md", 1)]
    );
    assert!(
        diagnostics[0].message.contains("65 inline"),
        "{:?}",
        diagnostics[0]
    );
}

// ===== KR-RV-001 =====

const KIRO: (&str, &str) = (".kiro/steering/product.md", "# Product\n");
const KIRO_WORKFLOW: (&str, &str) = (
    ".github/workflows/kiro-review.yml",
    "name: Kiro Reviewer\non:\n  pull_request:\njobs:\n  review:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: kirodotdev/kiro-reviewer-action@v0.0.2\n",
);

#[test]
fn kr_rv_001_root_review_md_over_131072_bytes() {
    for evidence in [KIRO, KIRO_WORKFLOW] {
        for (size, reported) in [(131_072, false), (131_073, true)] {
            let body = "x".repeat(size);
            let temp = repo(&[evidence, ("REVIEW.md", &body)]);
            let diagnostics = lint(temp.path());
            assert_eq!(
                found(temp.path(), &diagnostics),
                if reported {
                    vec![hit("KR-RV-001", "REVIEW.md", 1)]
                } else {
                    vec![]
                },
                "{} {size}",
                evidence.0
            );
            if reported {
                // A warning, like the same limit on REVIEW_RULES.yaml.
                assert_eq!(diagnostics[0].level, DiagnosticLevel::Warning);
                assert!(diagnostics[0].message.contains("131073"));
            }
        }
    }
}

#[test]
fn kr_rv_001_follows_the_kiro_cli_pin() {
    // The reviewer arrived in Kiro CLI 3.8.1, the gate KR-RV-002 to
    // KR-RV-006 use.
    let body = "x".repeat(131_073);
    let temp = repo(&[KIRO, ("REVIEW.md", &body)]);
    // A pin that can name 3.8.1 or later counts as current.
    for (version, reported) in [
        ("3.8.0", false),
        ("3.7", false),
        ("2", false),
        ("3.8.1", true),
        ("3.9.0", true),
        ("3.8", true),
        ("3", true),
        ("latest", true),
        ("v3.8.1", true),
        // The form the Kiro rules ask for to name an engine line.
        ("3.x", true),
        ("2.x", false),
    ] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().kiro = Some(version.to_string());
        assert_eq!(
            !lint_with(temp.path(), &config).is_empty(),
            reported,
            "{version}"
        );
    }
}

#[cfg(unix)]
#[test]
fn kr_rv_001_does_not_follow_a_symlinked_workflows_directory() {
    // The workflow that names the action sits outside the repository, behind
    // a symbolic link. It is not read, so it is no evidence of Kiro.
    let outside = TempDir::new().unwrap();
    write(outside.path(), "workflows/kiro-review.yml", KIRO_WORKFLOW.1);
    let body = "x".repeat(131_073);
    let temp = repo(&[("REVIEW.md", &body)]);
    fs::create_dir(temp.path().join(".github")).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("workflows"),
        temp.path().join(".github/workflows"),
    )
    .unwrap();
    assert!(lint(temp.path()).is_empty());
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &LintConfig::default()),
        FileType::GenericMarkdown
    );
}

#[test]
fn kr_rv_001_only_where_kiro_reads_the_file() {
    let body = "x".repeat(140_000);
    // A subdirectory REVIEW.md: Kiro Reviewer reads the root file only.
    let temp = repo(&[KIRO, ("services/billing/REVIEW.md", &body)]);
    assert!(lint(temp.path()).is_empty());
    // A Claude Code repository: no Kiro limit, and a large root file alone
    // breaks no Code Review limit either.
    let temp = repo(&[CLAUDE, ("REVIEW.md", &body)]);
    assert!(lint(temp.path()).is_empty());
    // A workflow that does not run the reviewer action.
    let temp = repo(&[
        (
            ".github/workflows/ci.yml",
            "name: CI\non: [push]\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n",
        ),
        ("REVIEW.md", &body),
    ]);
    assert!(lint(temp.path()).is_empty());
    // Both tools in one repository: each rule family judges by its own limit.
    let temp = repo(&[KIRO, CLAUDE, ("REVIEW.md", &body)]);
    assert_eq!(
        found(temp.path(), &lint(temp.path())),
        [hit("KR-RV-001", "REVIEW.md", 1)]
    );
}

#[test]
fn rules_can_be_disabled_by_id() {
    let temp = fixture_repo("claude");
    let mut config = LintConfig::default();
    config.rules_mut().disabled_rules = vec!["CC-RV-001".to_string(), "CC-RV-003".to_string()];
    assert!(lint_with(temp.path(), &config).is_empty());
}

#[test]
fn kr_rv_001_with_a_kiro_project_below_the_root() {
    // A monorepo where Kiro works in packages/api: the reviewer still reads
    // REVIEW.md from the repository root, so the root file is typed and its
    // size is checked. A REVIEW.md in the package stays generic Markdown.
    let body = "x".repeat(131_073);
    let temp = repo(&[
        ("packages/api/.kiro/steering/product.md", "# Product\n"),
        ("packages/api/REVIEW.md", "# API\n"),
        ("REVIEW.md", &body),
    ]);
    let config = LintConfig::default();
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &config),
        FileType::ReviewMd
    );
    assert_eq!(
        resolve_file_type(&temp.path().join("packages/api/REVIEW.md"), &config),
        FileType::GenericMarkdown
    );
    assert_eq!(
        found(temp.path(), &lint(temp.path())),
        [hit("KR-RV-001", "REVIEW.md", 1)]
    );
    // A submodule's .kiro belongs to that repository, and a directory Git
    // ignores is build output: neither shows Kiro use here.
    let temp = repo(&[
        ("libs/tool/.git", "gitdir: ../../.git/modules/tool\n"),
        ("libs/tool/.kiro/steering/product.md", "# Product\n"),
        (".gitignore", "public/\n"),
        ("public/app/.kiro/steering/product.md", "# Product\n"),
        ("REVIEW.md", &body),
    ]);
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &config),
        FileType::GenericMarkdown
    );
    assert!(lint(temp.path()).is_empty());
    // A .kiro below the root that Git ignores is not committed, so a CI
    // checkout does not have it: no Kiro use either.
    let temp = repo(&[
        (".gitignore", ".kiro/\n"),
        ("packages/api/.kiro/steering/product.md", "# Product\n"),
        ("REVIEW.md", &body),
    ]);
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &config),
        FileType::GenericMarkdown
    );
    assert!(lint(temp.path()).is_empty());
    // A fixture's .kiro is not this repository's: the root file stays
    // generic Markdown and nothing is reported.
    let temp = repo(&[
        (
            "tests/fixtures/app/.kiro/steering/product.md",
            "# Product\n",
        ),
        ("REVIEW.md", &body),
    ]);
    assert_eq!(
        resolve_file_type(&temp.path().join("REVIEW.md"), &config),
        FileType::GenericMarkdown
    );
    assert!(lint(temp.path()).is_empty());
}
