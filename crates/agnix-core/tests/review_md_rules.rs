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
    assert!(
        diagnostics
            .iter()
            .all(|d| d.level == DiagnosticLevel::Warning)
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
        ("docs/REVIEW.md", "# Docs review\n"),
        ("src/review.md", "# Lowercase is another file\n"),
        ("src/REVIEW.md", "# Source review\n"),
    ]);
    let config = LintConfig::default();
    for (rel, expected) in [
        (".kiro/steering/REVIEW.md", FileType::KiroSteering),
        (".claude/rules/REVIEW.md", FileType::ClaudeRule),
        (".cursor/rules/REVIEW.md", FileType::CursorRule),
        ("agents/REVIEW.md", FileType::Agent),
        // Code Review reads a subdirectory REVIEW.md under docs/ too.
        ("docs/REVIEW.md", FileType::ReviewMd),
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
fn cc_rv_001_matches_whole_directory_names_without_case() {
    let temp = repo(&[
        CLAUDE,
        ("REVIEW.md", "# Root\n"),
        ("pkg/Tests/REVIEW.md", "# Skipped\n"),
        ("vendor/lib/deep/REVIEW.md", "# Skipped\n"),
        ("web/third_party/REVIEW.md", "# Skipped\n"),
        ("api/__snapshots__/REVIEW.md", "# Skipped\n"),
        // "so `Tests` matches and `integration-tests` doesn't"
        ("integration-tests/REVIEW.md", "# Read\n"),
        ("testing/REVIEW.md", "# Read\n"),
        ("services/billing/REVIEW.md", "# Read\n"),
    ]);
    let diagnostics = lint(temp.path());
    assert_eq!(
        found(temp.path(), &diagnostics),
        [
            hit("CC-RV-001", "api/__snapshots__/REVIEW.md", 1),
            hit("CC-RV-001", "pkg/Tests/REVIEW.md", 1),
            hit("CC-RV-001", "vendor/lib/deep/REVIEW.md", 1),
            hit("CC-RV-001", "web/third_party/REVIEW.md", 1),
        ],
        "{diagnostics:?}"
    );
    let tests = diagnostics
        .iter()
        .find(|d| d.file.ends_with("pkg/Tests/REVIEW.md"))
        .unwrap();
    assert!(tests.message.contains("'Tests'"), "{tests:?}");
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
                assert_eq!(diagnostics[0].level, DiagnosticLevel::Error);
                assert!(diagnostics[0].message.contains("131073"));
            }
        }
    }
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
