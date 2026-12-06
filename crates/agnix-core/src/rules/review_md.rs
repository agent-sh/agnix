//! REVIEW.md: repository review instructions.
//!
//! Two reviewers read the file:
//!
//! - The Code Review service, Claude Code's managed pull request reviewer on
//!   GitHub, reads `REVIEW.md` at the repository root and in most
//!   subdirectories (code.claude.com/docs/en/code-review-customize, read
//!   2026-12-05). The local `/code-review` command is a separate tool: it
//!   "reads your `CLAUDE.md` files and not `REVIEW.md`". The CC-RV rules
//!   therefore describe what the service does, and agnix cannot see whether a
//!   repository has the service turned on.
//! - Kiro reviewer (Preview, Kiro CLI 3.8.1) reads the root `REVIEW.md`: "Add
//!   a `REVIEW.md` file at the root of your repository with guidance in your
//!   own words" (kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli).
//!   The size limit is in the README of its GitHub Action,
//!   kirodotdev/kiro-reviewer-action, read at commit
//!   38343df463d6795ee92c5dd62e5be6299b925e33, and in its `src/limits.ts`.
//!
//! `REVIEW.md` is a common file name, so the file gets this type, and these
//! rules run, only in a repository that shows the tool is in use (see
//! [`review_context`] and [`is_review_instructions`]).
//!
//! - CC-RV-001 (LOW): REVIEW.md in a test directory, which the service skips
//! - CC-RV-002 (MEDIUM): REVIEW.md or an included file over a byte limit
//! - CC-RV-003 (MEDIUM): include line that the service leaves as plain text or skips
//! - CC-RV-004 (MEDIUM): more than 64 repository links, which drops the root REVIEW.md
//! - KR-RV-001 (MEDIUM): root REVIEW.md over Kiro reviewer's 131,072 bytes

use crate::{
    config::{LintConfig, PerFileLintConfig, TargetTool},
    diagnostics::Diagnostic,
    fs::FileSystem,
    parsers::markdown::{
        extract_markdown_links, mask_code_and_html_comments, sanitize_for_pulldown_cmark,
    },
    rules::{Validator, ValidatorMetadata},
};
use rust_i18n::t;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const RULE_IDS: &[&str] = &[
    "CC-RV-001",
    "CC-RV-002",
    "CC-RV-003",
    "CC-RV-004",
    "KR-RV-001",
];

/// "For the paths a pull request changes, keep the subdirectory `REVIEW.md`
/// files within 150,000 bytes in total, apart from the root file."
const SUBDIRECTORY_BUDGET_BYTES: u64 = 150_000;
/// "keep `REVIEW.md` and the files it includes under 150,000 bytes combined.
/// A file that would reach the byte limit is skipped whole, not cut short."
const ROOT_BUDGET_BYTES: u64 = 150_000;
/// "keep `SKILL.md` at 30,000 bytes or less, frontmatter included"
const SKILL_INCLUDE_MAX_BYTES: u64 = 30_000;
/// "include at most eight different files"; "The skill file counts toward the
/// limits of eight files and 150,000 bytes".
const MAX_INCLUDES: usize = 8;
/// "keep Markdown links at 64 or fewer across `REVIEW.md` and the files it
/// includes. ... Past that limit, the review skips your whole root
/// `REVIEW.md`".
const MAX_REPOSITORY_LINKS: usize = 64;
/// `rulesReviewMdBytes: 131_072` in kiro-reviewer-action `src/limits.ts`
/// ("limited to 128 KB" in its README, both at commit 38343df); `checkLimit`
/// fails when the size is greater.
const KIRO_REVIEW_MD_MAX_BYTES: u64 = 131_072;
/// The action the Kiro limit comes from, as a workflow names it.
const KIRO_REVIEWER_ACTION: &str = "kirodotdev/kiro-reviewer-action";
/// Workflow files larger than this are not read when looking for the action.
const WORKFLOW_READ_LIMIT_BYTES: u64 = 262_144;
/// How many levels below the repository root a project's `.kiro` directory
/// is looked for (`services/payments/api/.kiro` is the fourth), and how many
/// directories are read at most while looking.
const KIRO_PROJECT_SEARCH_DEPTH: usize = 4;
const KIRO_PROJECT_SEARCH_DIRECTORIES: usize = 2_000;

/// "If a `REVIEW.md` is in or below a subdirectory named in this list, Code
/// Review skips it. Each name matches a whole subdirectory name at any depth,
/// ignoring case, so `Tests` matches and `integration-tests` doesn't".
const SKIPPED_DIRECTORIES: &[&str] = &[
    // Tests
    "test",
    "tests",
    "__tests__",
    "testdata",
    "fixtures",
    "__fixtures__",
    "golden",
    "corpus",
    "snapshots",
    "__snapshots__",
    // Examples
    "example",
    "examples",
    "sample",
    "samples",
    "demo",
    "demos",
    // Generated code
    "generated",
    // Third-party code
    "vendor",
    "third_party",
    "third-party",
    "thirdparty",
    "node_modules",
    "bower_components",
    "external",
    "extern",
    "deps",
    "godeps",
    "pods",
    "carthage",
    "site-packages",
    "contrib",
];

/// The skipped directories CC-RV-001 reports: test code, where a team may
/// well keep review rules for its tests. The other names hold test data,
/// examples, generated output or other people's code; a `REVIEW.md` there is
/// rarely this repository's review instructions (a vendored project's own
/// file, a fixture), so it is skipped without a finding.
const REPORTED_SKIPPED_DIRECTORIES: &[&str] = &["test", "tests", "__tests__"];

/// What a `REVIEW.md` belongs to: the repository root it is resolved
/// against and the tools that read it there.
pub(crate) struct ReviewContext {
    /// The repository root.
    pub(crate) root: PathBuf,
    /// Claude Code is in use: its Code Review service reads the file.
    pub(crate) claude: bool,
    /// Kiro is in use, and the pinned Kiro CLI, if any, has the reviewer:
    /// Kiro reviewer reads the root file.
    pub(crate) kiro: bool,
}

impl ReviewContext {
    /// Whether `path` sits directly in the repository root.
    pub(crate) fn is_root_file(&self, path: &Path) -> bool {
        absolute(path).parent().is_some_and(|dir| dir == self.root)
    }
}

/// `path` as an absolute path with its `.` and `..` segments folded. The
/// project root of a run is absolute, while a file named on the command line
/// arrives as typed: a relative argument would never start with the root, and
/// `../REVIEW.md` would not compare equal to the root file.
fn absolute(path: &Path) -> std::borrow::Cow<'_, Path> {
    use std::path::Component;
    // On Windows `/project/REVIEW.md` has a root and no drive: it is not
    // "absolute" there, but it is not relative to the working directory
    // either, so it is left where it is.
    let rooted = path.is_absolute() || path.has_root();
    let plain = rooted
        && path
            .components()
            .all(|part| !matches!(part, Component::CurDir | Component::ParentDir));
    if plain {
        return std::borrow::Cow::Borrowed(path);
    }
    let joined = if rooted {
        path.to_path_buf()
    } else {
        match std::env::current_dir() {
            Ok(cwd) => cwd.join(path),
            Err(_) => return std::borrow::Cow::Borrowed(path),
        }
    };
    let mut folded = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                folded.pop();
            }
            other => folded.push(other),
        }
    }
    std::borrow::Cow::Owned(folded)
}

/// The repository a `REVIEW.md` belongs to and the review tools in use
/// there, or `None` when the root is unknown or no such tool shows.
///
/// The root is the project root of the run, or else the nearest directory
/// above the file that holds `.git`. A tool is in use when it is a selected
/// tool, or nothing is selected and the repository shows it between the file
/// and the root: `.claude/` or `CLAUDE.md` for Claude Code; `.kiro/`, or a
/// workflow that runs kiro-reviewer-action, for Kiro. For Kiro a `.kiro/` in
/// a project below the root counts as well (see `has_kiro_project_below`).
/// This mirrors how the Kiro and Windsurf AGENTS.md checks decide.
pub(crate) fn review_context(
    path: &Path,
    config: &LintConfig,
    project_root: Option<&Path>,
) -> Option<ReviewContext> {
    let path = absolute(path);
    let path = path.as_ref();
    let fs = config.fs().as_ref();
    let root = repository_root(path, fs, project_root)?;
    let (claude, kiro) = review_tools(path, &root, config);
    // Kiro reviewer arrived in Kiro CLI 3.8.1; an older pin has no reviewer.
    // A pin is older only when every release it names is: `3.8`, `3` and
    // `latest` can all name 3.8.1.
    let kiro = kiro
        && !config.get_kiro_version().is_some_and(|pin| {
            // `3.x` is how the Kiro rules ask users to name the V3 line.
            let pin = pin.trim().trim_start_matches(['v', 'V']);
            super::version_pin::pin_before(pin.trim_end_matches(".x"), (3, 8, 1))
        });
    (claude || kiro).then_some(ReviewContext { root, claude, kiro })
}

/// Whether `path` is a review instructions file some reviewer reads: any
/// `REVIEW.md` where Claude Code is in use (the Code Review service reads the
/// root file and most subdirectory files), and the root `REVIEW.md` where
/// only Kiro is in use (Kiro reviewer reads no other).
pub(crate) fn is_review_instructions(
    path: &Path,
    config: &LintConfig,
    project_root: Option<&Path>,
) -> bool {
    review_context(path, config, project_root)
        .is_some_and(|context| context.claude || (context.kiro && context.is_root_file(path)))
}

/// Where a Kiro reviewer file sits in a repository that uses Kiro.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum KiroReviewerPlacement {
    /// Directly in the repository root, where Kiro reviewer reads it.
    Root,
    /// In this folder below the root (relative to it), where Kiro reviewer
    /// does not read it.
    BelowRoot(PathBuf),
}

/// Where the Kiro reviewer file at `path` sits, or `None` when the
/// repository root is unknown, Kiro is not in use there or the pinned Kiro
/// CLI has no reviewer. Shared by the KR-RV rules for `REVIEW_RULES.yaml`,
/// which decide with [`review_context`] like KR-RV-001 (`REVIEW.md`).
///
/// Kiro reviewer reads its files from the repository root only: the action
/// requires "the repository root (git rev-parse --show-toplevel)" and runs
/// `git show <merge-base>:REVIEW_RULES.yaml` there
/// (kiro-reviewer-action `src/collect/git.ts` at 38343df). A copy below the
/// root is reported as unread unless the folder is another repository (it or
/// a folder above it, below the root, has a `.git` entry) or holds test
/// data, examples or other people's code, where it is rarely this
/// repository's rule file.
pub(crate) fn kiro_reviewer_placement(
    path: &Path,
    config: &LintConfig,
) -> Option<KiroReviewerPlacement> {
    let project_root = config.root_dir().map(PathBuf::as_path);
    let context = review_context(path, config, project_root).filter(|context| context.kiro)?;
    if context.is_root_file(path) {
        return Some(KiroReviewerPlacement::Root);
    }
    let path = absolute(path);
    let folder = path.parent()?.strip_prefix(&context.root).ok()?;
    let fs = config.fs().as_ref();
    let mut dir = context.root.clone();
    for part in folder.components() {
        dir.push(part);
        let skipped = part.as_os_str().to_str().is_some_and(|name| {
            SKIPPED_DIRECTORIES
                .iter()
                .any(|skip| skip.eq_ignore_ascii_case(name))
        });
        if skipped || fs.exists(&dir.join(".git")) {
            return None;
        }
    }
    Some(KiroReviewerPlacement::BelowRoot(folder.to_path_buf()))
}

/// Whether `path` is a directory itself, not a symbolic link to one.
fn is_real_dir(path: &Path, fs: &dyn FileSystem) -> bool {
    fs.symlink_metadata(path)
        .is_ok_and(|metadata| metadata.is_dir && !metadata.is_symlink)
}

fn repository_root(
    path: &Path,
    fs: &dyn FileSystem,
    project_root: Option<&Path>,
) -> Option<PathBuf> {
    // The project root of the run comes first, as it does for imports: the
    // CLI resolves it from the nearest `.git` or `.agnix.toml` above the
    // linted paths. A single file linted without a root falls back to the
    // nearest `.git`.
    project_root
        .filter(|root| path.starts_with(root))
        .or_else(|| {
            path.ancestors()
                .skip(1)
                .find(|dir| fs.exists(&dir.join(".git")))
        })
        .map(Path::to_path_buf)
}

fn review_tools(path: &Path, root: &Path, config: &LintConfig) -> (bool, bool) {
    let tools = config.tools();
    if !tools.is_empty() {
        let selected = |name: &str| tools.iter().any(|tool| tool.eq_ignore_ascii_case(name));
        return (selected("claude-code"), selected("kiro"));
    }
    match config.target() {
        TargetTool::ClaudeCode => return (true, false),
        TargetTool::Kiro => return (false, true),
        TargetTool::Generic => {}
        _ => return (false, false),
    }
    let fs = config.fs().as_ref();
    let mut claude = false;
    let mut kiro = false;
    for dir in path.ancestors().skip(1) {
        claude = claude || fs.is_dir(&dir.join(".claude")) || fs.is_file(&dir.join("CLAUDE.md"));
        kiro = kiro || fs.is_dir(&dir.join(".kiro"));
        if dir == root {
            break;
        }
    }
    (
        claude,
        kiro || runs_kiro_reviewer_action(root, fs) || has_kiro_project_below(root, fs),
    )
}

/// Whether a project below the repository root has a `.kiro` directory, as in
/// a monorepo where Kiro works in `packages/api`. Kiro reviewer still reads
/// `REVIEW.md` and `REVIEW_RULES.yaml` from the repository root there ("add a
/// `REVIEW_RULES.yaml` file at the repository root"; a matching pull request
/// "is reviewed in full, not just the files under `services/payments/`"), so
/// such a project shows Kiro use for the root files.
///
/// The search is bounded: [`KIRO_PROJECT_SEARCH_DEPTH`] levels and
/// [`KIRO_PROJECT_SEARCH_DIRECTORIES`] directories. Hidden directories,
/// symbolic links and the directories that hold test data, examples and other
/// people's code ([`SKIPPED_DIRECTORIES`]) are not entered, so a fixture's
/// `.kiro` does not count.
fn has_kiro_project_below(root: &Path, fs: &dyn FileSystem) -> bool {
    let mut level = vec![root.to_path_buf()];
    let mut read = 0usize;
    for _ in 0..KIRO_PROJECT_SEARCH_DEPTH {
        let mut next = Vec::new();
        for dir in &level {
            if read == KIRO_PROJECT_SEARCH_DIRECTORIES {
                return false;
            }
            read += 1;
            let Ok(mut entries) = fs.read_dir(dir) else {
                continue;
            };
            entries.sort_by(|a, b| a.path.cmp(&b.path));
            for entry in entries {
                if !entry.metadata.is_dir || fs.is_symlink(&entry.path) {
                    continue;
                }
                let Some(name) = entry.path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                if name == ".kiro" {
                    return true;
                }
                let skipped = name.starts_with('.')
                    || SKIPPED_DIRECTORIES
                        .iter()
                        .any(|skip| skip.eq_ignore_ascii_case(name));
                if !skipped {
                    next.push(entry.path);
                }
            }
        }
        level = next;
    }
    false
}

/// Whether a workflow under `.github/workflows/` names kiro-reviewer-action.
fn runs_kiro_reviewer_action(root: &Path, fs: &dyn FileSystem) -> bool {
    // A `.github` or `workflows` that is a symbolic link is not followed.
    let github = root.join(".github");
    let workflows = github.join("workflows");
    if !is_real_dir(&github, fs) || !is_real_dir(&workflows, fs) {
        return false;
    }
    let Ok(entries) = fs.read_dir(&workflows) else {
        return false;
    };
    entries.iter().any(|entry| {
        entry.metadata.is_file
            && !fs.is_symlink(&entry.path)
            && entry.metadata.len <= WORKFLOW_READ_LIMIT_BYTES
            && entry
                .path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("yml") || ext.eq_ignore_ascii_case("yaml")
                })
            && fs
                .read_to_string(&entry.path)
                .is_ok_and(|workflow| workflow.contains(KIRO_REVIEWER_ACTION))
    })
}

/// A line of `REVIEW.md` that holds only `@` and a name: "To include a
/// file, add a line to the root `REVIEW.md` with only `@` and the file name
/// on it."
struct IncludeLine<'a> {
    /// 1-based line number.
    line: usize,
    /// The text after `@`.
    target: &'a str,
}

/// Include lines outside code and HTML comments. A line that does not start
/// with `@` in its first column, or has a space in its name, is left alone:
/// the page says only that a name with a space "stays in `REVIEW.md` as plain
/// text".
fn include_lines(content: &str) -> Vec<IncludeLine<'_>> {
    let masked = mask_code_and_html_comments(content);
    content
        .lines()
        .zip(masked.lines())
        .enumerate()
        .filter_map(|(index, (line, masked_line))| {
            if !masked_line.starts_with('@') {
                return None;
            }
            let target = line.trim_end().strip_prefix('@')?;
            (!target.is_empty() && !target.contains(char::is_whitespace)).then_some(IncludeLine {
                line: index + 1,
                target,
            })
        })
        .collect()
}

/// What an include line names.
enum Target {
    /// `.claude/skills/<folder>/SKILL.md`, "with the skill's folder directly
    /// under `skills/`".
    Skill,
    /// A path into a subdirectory, which "isn't included".
    Subdirectory,
    /// A file name beside `REVIEW.md`.
    Name,
    /// `./`, absolute, drive and backslash paths, and any path with a `..`
    /// segment: the page does not say what happens, so they are not reported.
    /// They are also never looked up, so an include line cannot make agnix
    /// probe for files outside the repository.
    Other,
}

fn classify(target: &str) -> Target {
    if target.starts_with("./")
        || target.starts_with('/')
        || target.contains('\\')
        || target.contains(':')
        || target.split('/').any(|segment| segment == "..")
    {
        return Target::Other;
    }
    if let Some(folder) = target
        .strip_prefix(".claude/skills/")
        .and_then(|rest| rest.strip_suffix("/SKILL.md"))
        && !folder.is_empty()
        && !folder.contains('/')
    {
        return Target::Skill;
    }
    if target.contains('/') {
        Target::Subdirectory
    } else {
        Target::Name
    }
}

/// Inline Markdown links (`[text](target)`) that count toward the limit of
/// 64: "Links to `http`, `https`, or `mailto` addresses and to `#` anchors
/// don't count". Images and link reference definitions (`[label]: target`)
/// are left out: the page speaks of links, and a definition is a link only
/// where the text uses it.
fn repository_link_count(content: &str) -> usize {
    let source = sanitize_for_pulldown_cmark(content);
    extract_markdown_links(content)
        .iter()
        .filter(|link| {
            let url = link.url.to_ascii_lowercase();
            // An inline link is `[text](target)`; a reference definition is
            // `[label]: target` and has no `](`.
            let inline = source
                .get(link.start_byte..link.end_byte)
                .is_some_and(|text| text.contains("]("));
            inline
                && !link.is_image
                && !url.is_empty()
                && !url.starts_with('#')
                && !url.starts_with("http:")
                && !url.starts_with("https:")
                && !url.starts_with("mailto:")
        })
        .count()
}

/// File names directly inside `dir`, as written on disk. An include has to
/// "match the file name exactly, including case", which a lookup on a
/// case-insensitive file system cannot tell.
fn file_names(dir: &Path, fs: &dyn FileSystem) -> Vec<String> {
    fs.read_dir(dir)
        .map(|entries| {
            entries
                .iter()
                .filter(|entry| entry.metadata.is_file)
                .filter_map(|entry| entry.path.file_name()?.to_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

pub struct ReviewMdValidator;

impl Validator for ReviewMdValidator {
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
        if path.file_name().and_then(|name| name.to_str()) != Some("REVIEW.md") {
            return diagnostics;
        }
        // The checks compare the file with the repository root, which is
        // absolute; findings still carry the path as it was given.
        let given = path;
        let located = absolute(path);
        let path = located.as_ref();
        let project_root = config.root_dir().map(PathBuf::as_path);
        let Some(context) = review_context(path, config, project_root) else {
            return diagnostics;
        };
        let is_root = context.is_root_file(path);
        let size = content.len() as u64;

        if context.claude {
            if is_root {
                check_root(path, content, size, &context, config, &mut diagnostics);
            } else {
                check_subdirectory(path, content, size, &context, config, &mut diagnostics);
            }
        }

        // KR-RV-001: "add a `REVIEW.md` file at the repository root. ... It is
        // redacted before it is sent and limited to 128 KB." Over the limit
        // the action reports "This pull request was NOT reviewed" and, by
        // default, fails the job. A warning like the same limit on
        // REVIEW_RULES.yaml (KR-RV-004): the reviewer is a preview.
        if context.kiro
            && is_root
            && size > KIRO_REVIEW_MD_MAX_BYTES
            && config.is_rule_enabled("KR-RV-001")
        {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    1,
                    0,
                    "KR-RV-001",
                    t!("rules.kr_rv_001.message", size = size),
                )
                .with_suggestion(t!("rules.kr_rv_001.suggestion")),
            );
        }

        if given != path {
            for diagnostic in &mut diagnostics {
                if diagnostic.file == path {
                    diagnostic.file = given.to_path_buf();
                }
            }
        }
        diagnostics
    }
}

/// CC-RV-001, CC-RV-002 and CC-RV-003 for a `REVIEW.md` below the root.
fn check_subdirectory(
    path: &Path,
    content: &str,
    size: u64,
    context: &ReviewContext,
    config: &PerFileLintConfig<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let fs = config.fs().as_ref();
    let directories: Vec<&str> = path
        .parent()
        .and_then(|dir| dir.strip_prefix(&context.root).ok())
        .map(|dir| {
            dir.components()
                .filter_map(|part| part.as_os_str().to_str())
                .collect()
        })
        .unwrap_or_default();

    // A file the service never reads gets no other finding. CC-RV-001 itself
    // is reported only when every skipped name on the path is a test code
    // directory: under `vendor/`, `fixtures/`, `examples/` and the like the
    // file is rarely this repository's own instructions.
    let skipped: Vec<&str> = directories
        .iter()
        .copied()
        .filter(|name| {
            SKIPPED_DIRECTORIES
                .iter()
                .any(|skip| skip.eq_ignore_ascii_case(name))
        })
        .collect();
    if let Some(skipped_name) = skipped.first() {
        let own_test_code = skipped.iter().all(|name| {
            REPORTED_SKIPPED_DIRECTORIES
                .iter()
                .any(|reported| reported.eq_ignore_ascii_case(name))
        });
        if own_test_code && config.is_rule_enabled("CC-RV-001") {
            diagnostics.push(
                Diagnostic::info(
                    path.to_path_buf(),
                    1,
                    0,
                    "CC-RV-001",
                    t!("rules.cc_rv_001.message", dir = *skipped_name),
                )
                .with_suggestion(t!("rules.cc_rv_001.suggestion")),
            );
        }
        return;
    }

    // CC-RV-002: the subdirectory files share one budget, so a file larger
    // than the whole budget never fits.
    if size > SUBDIRECTORY_BUDGET_BYTES && config.is_rule_enabled("CC-RV-002") {
        diagnostics.push(
            Diagnostic::warning(
                path.to_path_buf(),
                1,
                0,
                "CC-RV-002",
                t!("rules.cc_rv_002.subdirectory_message", size = size),
            )
            .with_suggestion(t!("rules.cc_rv_002.subdirectory_suggestion")),
        );
    }

    // CC-RV-003: "An `@` line in an included file or in a subdirectory
    // `REVIEW.md` stays as plain text". Reported when the line names a file
    // that exists, which shows an include was meant.
    if config.is_rule_enabled("CC-RV-003") {
        for include in include_lines(content) {
            let names_file = match classify(include.target) {
                Target::Skill | Target::Subdirectory => {
                    fs.is_file(&context.root.join(include.target))
                }
                Target::Name => {
                    path.parent()
                        .is_some_and(|dir| fs.is_file(&dir.join(include.target)))
                        || fs.is_file(&context.root.join(include.target))
                }
                Target::Other => false,
            };
            if names_file {
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        include.line,
                        1,
                        "CC-RV-003",
                        t!("rules.cc_rv_003.nested_message", name = include.target),
                    )
                    .with_suggestion(t!("rules.cc_rv_003.nested_suggestion")),
                );
            }
        }
    }
}

/// CC-RV-002, CC-RV-003 and CC-RV-004 for the root `REVIEW.md`.
fn check_root(
    path: &Path,
    content: &str,
    size: u64,
    context: &ReviewContext,
    config: &PerFileLintConfig<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let fs = config.fs().as_ref();
    let root = context.root.as_path();
    let includes_enabled = config.is_rule_enabled("CC-RV-003");
    let bytes_enabled = config.is_rule_enabled("CC-RV-002");
    let mut warn = |enabled: bool, rule: &str, line: usize, message: String, suggestion: String| {
        if enabled {
            diagnostics.push(
                Diagnostic::warning(path.to_path_buf(), line, 1, rule, message)
                    .with_suggestion(suggestion),
            );
        }
    };

    let siblings = file_names(root, fs);
    // Bytes of REVIEW.md plus the files included so far.
    let mut total = size;
    // Different files included so far; a repeated skill line counts again.
    let mut included = 0usize;
    // The ninth include is reported once, at the first file that is dropped.
    let mut too_many_reported = false;
    let mut seen: HashSet<&str> = HashSet::new();
    let mut links = repository_link_count(content);

    for include in include_lines(content) {
        let name = include.target;
        // The file this line would include, with its size.
        let file = match classify(name) {
            Target::Other => continue,
            Target::Subdirectory => {
                // "a path into a subdirectory such as `@docs/review-rules.md`
                // isn't included". Reported when the path names a file.
                if fs.is_file(&root.join(name)) {
                    let file_name = name.rsplit('/').next().unwrap_or(name);
                    warn(
                        includes_enabled,
                        "CC-RV-003",
                        include.line,
                        t!("rules.cc_rv_003.subdirectory_path_message", name = name).to_string(),
                        t!(
                            "rules.cc_rv_003.subdirectory_path_suggestion",
                            file = file_name
                        )
                        .to_string(),
                    );
                }
                continue;
            }
            Target::Skill => {
                let skill = root.join(name);
                // "If the file or a folder in its path is a symbolic link,
                // replace the link with a copy." Checked first, so a link is
                // reported without being followed.
                if skill
                    .ancestors()
                    .take_while(|part| *part != root)
                    .any(|part| fs.is_symlink(part))
                {
                    warn(
                        includes_enabled,
                        "CC-RV-003",
                        include.line,
                        t!("rules.cc_rv_003.skill_symlink_message", name = name).to_string(),
                        t!("rules.cc_rv_003.skill_symlink_suggestion").to_string(),
                    );
                    continue;
                }
                // "a path of this form that matches no file is skipped and
                // counted"
                if !fs.is_file(&skill) {
                    warn(
                        includes_enabled,
                        "CC-RV-003",
                        include.line,
                        t!("rules.cc_rv_003.skill_missing_message", name = name).to_string(),
                        t!("rules.cc_rv_003.skill_missing_suggestion").to_string(),
                    );
                    // "skipped and counted": the line still takes one of the
                    // eight places, so an include after it can be the ninth.
                    included += 1;
                    continue;
                }
                skill
            }
            Target::Name => {
                if siblings.iter().any(|sibling| sibling == name) {
                    // A file included again is the same file, not a new one.
                    // A symbolic link is not followed: the page does not say
                    // how the service treats one beside `REVIEW.md`.
                    if !seen.insert(name) || fs.is_symlink(&root.join(name)) {
                        continue;
                    }
                    root.join(name)
                } else {
                    // "A line whose name matches no file beside `REVIEW.md`
                    // stays in `REVIEW.md` as plain text". A handle such as
                    // `@alice` is a mention, so only a name that differs from
                    // a file by case, or ends in `.md`, is reported.
                    if let Some(actual) = siblings
                        .iter()
                        .find(|sibling| sibling.eq_ignore_ascii_case(name))
                    {
                        warn(
                            includes_enabled,
                            "CC-RV-003",
                            include.line,
                            t!(
                                "rules.cc_rv_003.case_message",
                                name = name,
                                actual = actual.as_str()
                            )
                            .to_string(),
                            t!("rules.cc_rv_003.case_suggestion", actual = actual.as_str())
                                .to_string(),
                        );
                    } else if name.to_ascii_lowercase().ends_with(".md") {
                        warn(
                            includes_enabled,
                            "CC-RV-003",
                            include.line,
                            t!("rules.cc_rv_003.missing_message", name = name).to_string(),
                            t!("rules.cc_rv_003.missing_suggestion").to_string(),
                        );
                    }
                    continue;
                }
            }
        };
        let is_skill = matches!(classify(name), Target::Skill);

        // "include at most eight different files"
        included += 1;
        if included > MAX_INCLUDES {
            // Not "exactly the ninth": a missing skill line can take the
            // ninth place itself, and the next file is still dropped.
            if !too_many_reported {
                too_many_reported = true;
                warn(
                    includes_enabled,
                    "CC-RV-003",
                    include.line,
                    t!("rules.cc_rv_003.too_many_message", name = name).to_string(),
                    t!("rules.cc_rv_003.too_many_suggestion").to_string(),
                );
            }
            continue;
        }

        let Ok(metadata) = fs.metadata(&file) else {
            continue;
        };
        // "keep `SKILL.md` at 30,000 bytes or less, frontmatter included"
        if is_skill && metadata.len > SKILL_INCLUDE_MAX_BYTES {
            warn(
                bytes_enabled,
                "CC-RV-002",
                include.line,
                t!(
                    "rules.cc_rv_002.skill_message",
                    name = name,
                    size = metadata.len
                )
                .to_string(),
                t!("rules.cc_rv_002.skill_suggestion").to_string(),
            );
            continue;
        }
        // "A file that would reach the byte limit is skipped whole"
        if total + metadata.len >= ROOT_BUDGET_BYTES {
            warn(
                bytes_enabled,
                "CC-RV-002",
                include.line,
                t!(
                    "rules.cc_rv_002.combined_message",
                    name = name,
                    total = total + metadata.len
                )
                .to_string(),
                t!("rules.cc_rv_002.combined_suggestion").to_string(),
            );
            continue;
        }
        total += metadata.len;
        // Links in a skill file don't count toward the link limit.
        if !is_skill && let Ok(included_content) = fs.read_to_string(&file) {
            links += repository_link_count(&included_content);
        }
    }

    // CC-RV-004
    if links > MAX_REPOSITORY_LINKS {
        warn(
            config.is_rule_enabled("CC-RV-004"),
            "CC-RV-004",
            1,
            t!("rules.cc_rv_004.message", count = links).to_string(),
            t!("rules.cc_rv_004.suggestion").to_string(),
        );
    }
}
