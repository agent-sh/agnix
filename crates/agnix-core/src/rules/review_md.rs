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

/// Names, besides [`SKIPPED_DIRECTORIES`], of directories that hold
/// scaffolding, test data or build output. Code Review's list is for where
/// it skips a `REVIEW.md`; the Kiro checks ask where a project of this
/// repository lives, so they also leave out `templates/`, `e2e/`, `dist/`
/// and the like. Whole names only: `build-tools` or `my-starter-app` can be
/// a project.
const SIDE_DIRECTORY_NAMES: &[&str] = &[
    // Scaffolding that is copied out, not used in place
    "template",
    "templates",
    "scaffold",
    "scaffolds",
    "scaffolding",
    "boilerplate",
    "boilerplates",
    "skeleton",
    "skeletons",
    "starter",
    "starters",
    "blueprint",
    "blueprints",
    // Test data and test suites
    "fixture",
    "e2e",
    "mock",
    "mocks",
    "__mocks__",
    // Build output
    "dist",
    "build",
    "out",
    "output",
    "target",
    "coverage",
    "tmp",
    "temp",
];

/// Words that mark such a directory as a part of its name too, between `-`,
/// `_`, `.` and spaces: `test-fixtures`, `integration-tests`, `e2e_suite`,
/// `project-templates`. Only words that cannot be mistaken are listed. A
/// part such as `build`, `demo`, `vendor`, `starter`, `test` or `example`
/// is not: `build-tools`, `demo-app`, `vendor-portal`, `my-starter-app`,
/// `test-platform` and `example.com` can each be a project of this
/// repository.
const SIDE_DIRECTORY_PARTS: &[&str] = &["tests", "fixture", "fixtures", "e2e", "templates"];

/// Whether a directory with this name holds test data, examples, scaffolding,
/// build output or other people's code rather than a project of this
/// repository: the name is one of [`SKIPPED_DIRECTORIES`] or
/// [`SIDE_DIRECTORY_NAMES`], or a part of it is one of
/// [`SIDE_DIRECTORY_PARTS`], ignoring case.
fn is_side_directory(name: &str) -> bool {
    let among =
        |names: &[&str], word: &str| names.iter().any(|name| name.eq_ignore_ascii_case(word));
    among(SKIPPED_DIRECTORIES, name)
        || among(SIDE_DIRECTORY_NAMES, name)
        || name
            .split(['-', '_', '.', ' '])
            .any(|part| among(SIDE_DIRECTORY_PARTS, part))
}

/// What a `REVIEW.md` belongs to: the repository root it is resolved
/// against and the tools that read it there.
pub(crate) struct ReviewContext {
    /// The repository root.
    pub(crate) root: PathBuf,
    /// Claude Code is in use: its Code Review service reads the file.
    pub(crate) claude: bool,
    /// What is known about Kiro; read with [`ReviewContext::kiro`].
    kiro: KiroUse,
}

/// What is known about Kiro in a repository.
#[derive(Clone, Copy, PartialEq, Eq)]
enum KiroUse {
    /// Kiro is selected, or a `.kiro/` between the file and the root or a
    /// workflow that runs the reviewer action shows it.
    Shown,
    /// Another tool is selected, or the pinned Kiro CLI has no reviewer.
    Absent,
    /// Neither: only a Kiro project below the root can still show it. That
    /// takes a search of the repository, which waits until the answer is
    /// needed.
    Unsearched,
}

impl ReviewContext {
    /// Whether `path` sits directly in the repository root.
    pub(crate) fn is_root_file(&self, path: &Path) -> bool {
        absolute(path).parent().is_some_and(|dir| dir == self.root)
    }

    /// Whether Kiro is in use, and the pinned Kiro CLI, if any, has the
    /// reviewer: Kiro reviewer reads the root file. This looks for a Kiro
    /// project below the root when nothing cheaper has settled it, so
    /// callers ask it last, after the checks that cost nothing.
    pub(crate) fn kiro(&self, config: &LintConfig) -> bool {
        match self.kiro {
            KiroUse::Shown => true,
            KiroUse::Absent => false,
            KiroUse::Unsearched => has_kiro_project_below(&self.root, config),
        }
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
///
/// The project below the root is looked for only where its answer is used.
/// Without Claude Code only Kiro reviewer can read a `REVIEW.md`, and it
/// reads the root one alone, so only that file asks. With Claude Code the
/// context exists either way and [`ReviewContext::kiro`] asks when a check
/// needs it.
pub(crate) fn review_context(
    path: &Path,
    config: &LintConfig,
    project_root: Option<&Path>,
) -> Option<ReviewContext> {
    let path = absolute(path);
    let path = path.as_ref();
    let root = repository_root(path, config.fs().as_ref(), project_root)?;
    let mut context = context_in(root, path, config);
    if !context.claude && context.kiro == KiroUse::Unsearched {
        context.kiro = if context.is_root_file(path) && context.kiro(config) {
            KiroUse::Shown
        } else {
            KiroUse::Absent
        };
    }
    (context.claude || context.kiro == KiroUse::Shown).then_some(context)
}

/// The tools in use around `path` in the repository at `root` (both
/// absolute), without the search for a Kiro project below the root.
fn context_in(root: PathBuf, path: &Path, config: &LintConfig) -> ReviewContext {
    let (claude, kiro) = review_tools(path, &root, config);
    // Kiro reviewer arrived in Kiro CLI 3.8.1; an older pin has no reviewer.
    // A pin is older only when every release it names is: `3.8`, `3` and
    // `latest` can all name 3.8.1.
    let no_reviewer = || {
        config.get_kiro_version().is_some_and(|pin| {
            // `3.x` is how the Kiro rules ask users to name the V3 line.
            let pin = pin.trim().trim_start_matches(['v', 'V']);
            super::version_pin::pin_before(pin.trim_end_matches(".x"), (3, 8, 1))
        })
    };
    let kiro = if kiro != KiroUse::Absent && no_reviewer() {
        KiroUse::Absent
    } else {
        kiro
    };
    ReviewContext { root, claude, kiro }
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
    review_context(path, config, project_root).is_some_and(|context| {
        context.claude || (context.is_root_file(path) && context.kiro(config))
    })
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
/// which decide like KR-RV-001 (`REVIEW.md`, [`review_context`]).
///
/// Kiro reviewer reads its files from the repository root only: the action
/// requires "the repository root (git rev-parse --show-toplevel)" and runs
/// `git show <merge-base>:REVIEW_RULES.yaml` there
/// (kiro-reviewer-action `src/collect/git.ts` at 38343df). A copy below the
/// root is reported as unread unless its folder is not part of this
/// repository's own sources ([`is_repository_source`]), where it is rarely
/// this repository's rule file.
pub(crate) fn kiro_reviewer_placement(
    path: &Path,
    config: &LintConfig,
) -> Option<KiroReviewerPlacement> {
    let located = absolute(path);
    let project_root = config.root_dir().map(PathBuf::as_path);
    let root = repository_root(&located, config.fs().as_ref(), project_root)?;
    let folder = located.parent()?.strip_prefix(&root).ok()?.to_path_buf();
    let at_root = folder.as_os_str().is_empty();
    // What the folder settles comes first: it takes a few lookups, while
    // Kiro use can take a search of the repository.
    if !at_root && !is_repository_source(&root, &folder, config) {
        return None;
    }
    if !context_in(root, &located, config).kiro(config) {
        return None;
    }
    Some(if at_root {
        KiroReviewerPlacement::Root
    } else {
        KiroReviewerPlacement::BelowRoot(folder)
    })
}

/// Whether `folder`, given relative to the repository root, belongs to this
/// repository's own sources. It does not when a directory on the way
///
/// - has the name of test data, examples, scaffolding, build output or other
///   people's code ([`is_side_directory`]),
/// - is another repository, with a `.git` entry and a root of its own,
/// - is kept out of the project walk by the `exclude` or `[files] exclude`
///   patterns of the configuration, or
/// - is ignored by a `.gitignore` above it, as the project walk skips it.
fn is_repository_source(root: &Path, folder: &Path, config: &LintConfig) -> bool {
    let fs = config.fs().as_ref();
    let excluded = ExcludedDirectories::new(root, config);
    let mut ignores = IgnoreFiles::default().with(root, fs);
    let mut dir = root.to_path_buf();
    for part in folder.components() {
        dir.push(part);
        let side = part.as_os_str().to_str().is_some_and(is_side_directory);
        if side || fs.exists(&dir.join(".git")) || excluded.contains(&dir) || ignores.ignore(&dir) {
            return false;
        }
        ignores = ignores.with(&dir, fs);
    }
    true
}

/// Whether `dir`, below the repository root, or a directory above it below
/// the root, is matched by the `exclude` patterns of the configuration or
/// ignored by a `.gitignore` ([`IgnoreFiles`]).
fn is_left_out(root: &Path, dir: &Path, config: &LintConfig) -> bool {
    let Ok(below) = dir.strip_prefix(root) else {
        return false;
    };
    let fs = config.fs().as_ref();
    let excluded = ExcludedDirectories::new(root, config);
    let mut ignores = IgnoreFiles::default().with(root, fs);
    let mut at = root.to_path_buf();
    for part in below.components() {
        at.push(part);
        if excluded.contains(&at) || ignores.ignore(&at) {
            return true;
        }
        ignores = ignores.with(&at, fs);
    }
    false
}

/// The directories the configuration keeps out of a project walk: the
/// `exclude` and `[files] exclude` patterns, matched as the walker matches
/// them (`node_modules/**`, `.git/**` and `target/**` by default).
struct ExcludedDirectories<'a> {
    root: &'a Path,
    patterns: Vec<crate::pipeline::ExcludePattern>,
}

impl<'a> ExcludedDirectories<'a> {
    fn new(root: &'a Path, config: &LintConfig) -> Self {
        Self {
            root,
            patterns: crate::pipeline::compile_excludes_lenient(config),
        }
    }

    fn contains(&self, dir: &Path) -> bool {
        crate::pipeline::should_prune_dir(
            &crate::pipeline::normalize_rel_path(dir, self.root),
            &self.patterns,
        )
    }
}

/// The `.gitignore` files from the repository root down to one directory,
/// so that a build output directory is not searched for a Kiro project.
///
/// Honored: the `.gitignore` in the repository root and in each directory
/// between the root and the directory judged, with Git's rules (the nearer
/// file wins, `!pattern` takes a directory back in), whether or not the root
/// is a Git repository. Not read: a `.gitignore` above the repository root,
/// `.ignore` files, `.git/info/exclude` and the global ignore file
/// (`core.excludesFile`).
///
/// This is close to the project walk, not the same. The walk
/// (`ignore::WalkBuilder` in the pipeline) applies `.gitignore` only inside
/// a Git repository and also reads parent `.gitignore` files and `.ignore`
/// files; like this, it does not read `.git/info/exclude` or the global
/// ignore file. Without the `filesystem` feature there is no walk
/// and nothing is read here.
#[derive(Clone, Default)]
struct IgnoreFiles {
    #[cfg(feature = "filesystem")]
    files: Vec<std::sync::Arc<ignore::gitignore::Gitignore>>,
}

#[cfg(feature = "filesystem")]
impl IgnoreFiles {
    /// These files and the `.gitignore` of `dir`, if it has one.
    fn with(&self, dir: &Path, fs: &dyn FileSystem) -> Self {
        let Ok(text) = fs.read_to_string(&dir.join(".gitignore")) else {
            return self.clone();
        };
        let mut builder = ignore::gitignore::GitignoreBuilder::new(dir);
        for line in text.lines() {
            // A line Git cannot read as a pattern ignores nothing.
            let _ = builder.add_line(None, line);
        }
        let Ok(file) = builder.build() else {
            return self.clone();
        };
        let mut files = self.files.clone();
        files.push(std::sync::Arc::new(file));
        Self { files }
    }

    /// Whether the directory `dir` is ignored: the nearest file with a
    /// pattern for it decides, and `!pattern` takes it back in.
    fn ignore(&self, dir: &Path) -> bool {
        for file in self.files.iter().rev() {
            let matched = file.matched(dir, true);
            if matched.is_ignore() {
                return true;
            }
            if matched.is_whitelist() {
                return false;
            }
        }
        false
    }
}

#[cfg(not(feature = "filesystem"))]
impl IgnoreFiles {
    fn with(&self, _dir: &Path, _fs: &dyn FileSystem) -> Self {
        self.clone()
    }

    fn ignore(&self, _dir: &Path) -> bool {
        false
    }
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

fn review_tools(path: &Path, root: &Path, config: &LintConfig) -> (bool, KiroUse) {
    let tools = config.tools();
    if !tools.is_empty() {
        let selected = |name: &str| tools.iter().any(|tool| tool.eq_ignore_ascii_case(name));
        let kiro = if selected("kiro") {
            KiroUse::Shown
        } else {
            KiroUse::Absent
        };
        return (selected("claude-code"), kiro);
    }
    match config.target() {
        TargetTool::ClaudeCode => return (true, KiroUse::Absent),
        TargetTool::Kiro => return (false, KiroUse::Shown),
        TargetTool::Generic => {}
        _ => return (false, KiroUse::Absent),
    }
    let fs = config.fs().as_ref();
    let mut claude = false;
    let mut kiro = false;
    for dir in path.ancestors().skip(1) {
        claude = claude || fs.is_dir(&dir.join(".claude")) || fs.is_file(&dir.join("CLAUDE.md"));
        // A `.kiro` in the root counts as it is, as it has since 0.64.0. One
        // below the root counts when it is committed: not ignored by Git and
        // not excluded by the configuration, as in the search below the root.
        let project = dir.join(".kiro");
        kiro =
            kiro || (fs.is_dir(&project) && (dir == root || !is_left_out(root, &project, config)));
        if dir == root {
            break;
        }
    }
    let kiro = if kiro || runs_kiro_reviewer_action(root, fs) {
        KiroUse::Shown
    } else {
        KiroUse::Unsearched
    };
    (claude, kiro)
}

/// Whether a repository root has a Kiro project below it, found out once per
/// validation run: every `REVIEW.md` and `REVIEW_RULES.yaml` of a repository
/// asks the same question, in type detection and again in its validator.
/// Each root has its own cell, so parallel validators search it once.
/// `LintConfig::for_validation_run` makes a fresh one, like the skill version
/// cache; a configuration without a run searches on every call.
#[derive(Default)]
pub(crate) struct KiroProjectCache(
    std::sync::Mutex<std::collections::HashMap<PathBuf, std::sync::Arc<std::sync::OnceLock<bool>>>>,
);

impl KiroProjectCache {
    fn has_project_below(&self, root: &Path, search: impl FnOnce() -> bool) -> bool {
        let cell = self
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .entry(root.to_path_buf())
            .or_default()
            .clone();
        *cell.get_or_init(search)
    }
}

/// Whether a project below the repository root has a `.kiro` directory, as in
/// a monorepo where Kiro works in `packages/api`. Kiro reviewer still reads
/// `REVIEW.md` and `REVIEW_RULES.yaml` from the repository root there ("add a
/// `REVIEW_RULES.yaml` file at the repository root"; a matching pull request
/// "is reviewed in full, not just the files under `services/payments/`"), so
/// such a project shows Kiro use for the root files.
fn has_kiro_project_below(root: &Path, config: &LintConfig) -> bool {
    match config.kiro_project_cache() {
        Some(cache) => cache.has_project_below(root, || find_kiro_project_below(root, config)),
        None => find_kiro_project_below(root, config),
    }
}

/// The search behind [`has_kiro_project_below`]. It is bounded:
/// [`KIRO_PROJECT_SEARCH_DEPTH`] levels and
/// [`KIRO_PROJECT_SEARCH_DIRECTORIES`] directories. It does not enter
///
/// - hidden directories and symbolic links,
/// - directories of test data, examples, scaffolding, build output and other
///   people's code ([`is_side_directory`]), so a fixture's or a template's
///   `.kiro` does not count,
/// - another repository (a submodule or a nested clone, which has a `.git`
///   entry): its `.kiro` belongs to that repository, and
///   [`kiro_reviewer_placement`] treats the folder the same way,
/// - what the `exclude` and `[files] exclude` patterns of the configuration
///   match and what a `.gitignore` in the root or on the way ignores
///   ([`IgnoreFiles`] says which files are read). A `.kiro` that is itself
///   matched or ignored does not count either.
fn find_kiro_project_below(root: &Path, config: &LintConfig) -> bool {
    let fs = config.fs().as_ref();
    let excluded = ExcludedDirectories::new(root, config);
    let named = |entry: &crate::fs::DirEntry, name: &str| {
        entry.path.file_name().is_some_and(|found| found == name)
    };
    let mut level = vec![(
        root.to_path_buf(),
        std::sync::Arc::new(IgnoreFiles::default()),
    )];
    let mut read = 0usize;
    for depth in 0..KIRO_PROJECT_SEARCH_DEPTH {
        let mut next = Vec::new();
        for (dir, ignores) in &level {
            if read == KIRO_PROJECT_SEARCH_DIRECTORIES {
                return false;
            }
            read += 1;
            let Ok(mut entries) = fs.read_dir(dir) else {
                continue;
            };
            if depth > 0 && entries.iter().any(|entry| named(entry, ".git")) {
                continue;
            }
            let ignores = if entries
                .iter()
                .any(|entry| entry.metadata.is_file && named(entry, ".gitignore"))
            {
                std::sync::Arc::new(ignores.with(dir, fs))
            } else {
                std::sync::Arc::clone(ignores)
            };
            entries.sort_by(|a, b| a.path.cmp(&b.path));
            for entry in entries {
                if !entry.metadata.is_dir || fs.is_symlink(&entry.path) {
                    continue;
                }
                let Some(name) = entry.path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                let left_out = excluded.contains(&entry.path) || ignores.ignore(&entry.path);
                // A `.kiro` that Git ignores or the configuration excludes is
                // not committed: a CI checkout does not have it, and Kiro
                // reviewer reads committed files.
                if name == ".kiro" && !left_out {
                    return true;
                }
                if name.starts_with('.') || is_side_directory(name) || left_out {
                    continue;
                }
                next.push((entry.path, std::sync::Arc::clone(&ignores)));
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
        // Kiro use is asked last: it can take a search of the repository.
        if is_root
            && size > KIRO_REVIEW_MD_MAX_BYTES
            && config.is_rule_enabled("KR-RV-001")
            && context.kiro(config)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::LintResult;
    use crate::fs::{DirEntry, FileMetadata, MockFileSystem};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A file system that counts the directories it lists, to see how often
    /// the search for a Kiro project runs.
    #[derive(Debug, Default)]
    struct Counting {
        inner: MockFileSystem,
        listed: AtomicUsize,
    }

    impl Counting {
        fn listed(&self) -> usize {
            self.listed.load(Ordering::Relaxed)
        }
    }

    impl FileSystem for Counting {
        fn exists(&self, path: &Path) -> bool {
            self.inner.exists(path)
        }
        fn is_file(&self, path: &Path) -> bool {
            self.inner.is_file(path)
        }
        fn is_dir(&self, path: &Path) -> bool {
            self.inner.is_dir(path)
        }
        fn is_symlink(&self, path: &Path) -> bool {
            self.inner.is_symlink(path)
        }
        fn metadata(&self, path: &Path) -> std::io::Result<FileMetadata> {
            self.inner.metadata(path)
        }
        fn symlink_metadata(&self, path: &Path) -> std::io::Result<FileMetadata> {
            self.inner.symlink_metadata(path)
        }
        fn read_to_string(&self, path: &Path) -> LintResult<String> {
            self.inner.read_to_string(path)
        }
        fn write(&self, path: &Path, content: &str) -> LintResult<()> {
            self.inner.write(path, content)
        }
        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            self.inner.canonicalize(path)
        }
        fn read_dir(&self, path: &Path) -> std::io::Result<Vec<DirEntry>> {
            self.listed.fetch_add(1, Ordering::Relaxed);
            self.inner.read_dir(path)
        }
    }

    const ROOT: &str = "/repo";

    /// A repository at /repo with a `.git` folder, these directories and
    /// these files. Each is added with the directories above it, as the mock
    /// file system lists only what it was given.
    fn repo(directories: &[&str], files: &[(&str, &str)]) -> (Arc<Counting>, LintConfig) {
        let fs = Arc::new(Counting::default());
        let add_dirs = |directory: &str| {
            let mut path = ROOT.to_string();
            fs.inner.add_dir(&path);
            for part in directory.split('/').filter(|part| !part.is_empty()) {
                path = format!("{path}/{part}");
                fs.inner.add_dir(&path);
            }
        };
        add_dirs(".git");
        for directory in directories {
            add_dirs(directory);
        }
        for (file, content) in files {
            add_dirs(file.rsplit_once('/').map_or("", |(directory, _)| directory));
            fs.inner.add_file(format!("{ROOT}/{file}"), *content);
        }
        let mut config = LintConfig::default();
        config.set_fs(fs.clone());
        config.set_root_dir(ROOT.into());
        (fs, config)
    }

    fn root() -> Option<&'static Path> {
        Some(Path::new(ROOT))
    }

    fn found(directories: &[&str], files: &[(&str, &str)]) -> bool {
        let (_, config) = repo(directories, files);
        has_kiro_project_below(Path::new(ROOT), &config)
    }

    fn placement(path: &str, config: &LintConfig) -> Option<KiroReviewerPlacement> {
        kiro_reviewer_placement(Path::new(path), config)
    }

    fn below(folder: &str) -> Option<KiroReviewerPlacement> {
        Some(KiroReviewerPlacement::BelowRoot(PathBuf::from(folder)))
    }

    #[test]
    fn side_directories_by_name_and_by_part() {
        // Whole names, ignoring case.
        for name in [
            "tests",
            "Fixtures",
            "templates",
            "Template",
            "starter",
            "e2e",
            "dist",
            "build",
            "target",
            "output",
            "node_modules",
            "third_party",
            "vendor",
            "examples",
            "demo",
            "__mocks__",
        ] {
            assert!(is_side_directory(name), "{name}");
        }
        // A part of the name, for the few words that cannot be mistaken.
        for name in [
            "test-fixtures",
            "integration-tests",
            "e2e_suite",
            "e2e-tests",
            "project-templates",
            "api.fixture",
            "Unit_Tests",
        ] {
            assert!(is_side_directory(name), "{name}");
        }
        // Any other listed word as a part is a project name like any other.
        for name in [
            "build-tools",
            "my-starter-app",
            "output-service",
            "vendor-portal",
            "external-api",
            "test-platform",
            "demo-app",
            "sample-service",
            "pods-operator",
            "example.com",
            "starter.template",
            "mock-server",
            "dist-tools",
        ] {
            assert!(!is_side_directory(name), "{name}");
        }
        // A listed word inside a longer word does not count.
        for name in [
            "packages", "api", "services", "contest", "outreach", "builder", "latest", "attest",
            "web", "src", "docs",
        ] {
            assert!(!is_side_directory(name), "{name}");
        }
    }

    #[test]
    fn kiro_project_search_finds_a_project_of_this_repository() {
        assert!(found(&["packages/api/.kiro", "packages/web/src"], &[]));
        assert!(found(&["apps/web/.kiro"], &[]));
        assert!(found(&["services/payments/api/.kiro"], &[]));
        // The fifth level is not searched.
        assert!(!found(&["org/services/payments/api/.kiro"], &[]));
        // Names that only contain a listed word are entered.
        assert!(found(&["contest/.kiro"], &[]));
        assert!(found(&["builder/app/.kiro"], &[]));
        assert!(!found(&["packages/api/src", "docs"], &[]));
    }

    #[test]
    fn kiro_project_search_stays_out_of_another_repository() {
        // A nested clone: its .kiro belongs to that repository.
        assert!(!found(&["libs/tool/.git", "libs/tool/.kiro"], &[]));
        assert!(!found(&["libs/tool/.git", "libs/tool/app/.kiro"], &[]));
        // A submodule has a .git file.
        assert!(!found(
            &["libs/tool/.kiro"],
            &[("libs/tool/.git", "gitdir: ../../.git/modules/tool\n")],
        ));
        // A project beside it still counts.
        assert!(found(
            &["libs/tool/.git", "libs/tool/.kiro", "packages/api/.kiro"],
            &[],
        ));
    }

    #[test]
    fn kiro_project_search_stays_out_of_side_directories() {
        for directory in [
            "templates/service/.kiro",
            "test-fixtures/app/.kiro",
            "e2e/app/.kiro",
            "dist/app/.kiro",
            "build/app/.kiro",
            "target/debug/app/.kiro",
            "integration-tests/app/.kiro",
            "project_templates/app/.kiro",
            "Examples/app/.kiro",
            "packages/e2e-tests/.kiro",
            "tests/fixtures/app/.kiro",
            "vendor/tool/.kiro",
            ".cache/app/.kiro",
        ] {
            assert!(!found(&[directory], &[]), "{directory}");
        }
        // A project whose name only has a listed word as a part is entered.
        for directory in [
            "build-tools/.kiro",
            "my-starter-app/.kiro",
            "output-service/.kiro",
            "vendor-portal/.kiro",
            "external-api/.kiro",
            "test-platform/.kiro",
            "demo-app/.kiro",
            "sample-service/.kiro",
            "pods-operator/.kiro",
            "example.com/.kiro",
            "packages/starter-template/.kiro",
        ] {
            assert!(found(&[directory], &[]), "{directory}");
        }
    }

    #[test]
    fn kiro_project_search_stays_out_of_what_the_configuration_excludes() {
        let (_, mut config) = repo(&["legacy/app/.kiro"], &[]);
        assert!(has_kiro_project_below(Path::new(ROOT), &config));
        config.set_exclude(vec!["legacy/**".to_string()]);
        assert!(!has_kiro_project_below(Path::new(ROOT), &config));

        let (_, mut config) = repo(&["archive/app/.kiro"], &[]);
        config.files_mut().exclude = vec!["archive/**".to_string()];
        assert!(!has_kiro_project_below(Path::new(ROOT), &config));

        // `*` stays in one directory in `[files].exclude`, as in the walk.
        let (_, mut config) = repo(&["archive/old/app/.kiro"], &[]);
        config.files_mut().exclude = vec!["archive/*/app/.kiro".to_string()];
        assert!(!has_kiro_project_below(Path::new(ROOT), &config));
        config.files_mut().exclude = vec!["archive/*/.kiro".to_string()];
        assert!(has_kiro_project_below(Path::new(ROOT), &config));

        // A pattern for another directory changes nothing.
        let (_, mut config) = repo(&["packages/api/.kiro"], &[]);
        config.set_exclude(vec!["legacy/**".to_string()]);
        assert!(has_kiro_project_below(Path::new(ROOT), &config));
    }

    #[cfg(feature = "filesystem")]
    #[test]
    fn kiro_project_search_stays_out_of_what_git_ignores() {
        // Build output that no name gives away.
        assert!(found(&["public/app/.kiro"], &[]));
        assert!(!found(
            &["public/app/.kiro"],
            &[(".gitignore", "# output\npublic/\n")],
        ));
        // A .gitignore below the root counts for its own directory.
        assert!(!found(
            &["packages/api/gen/client/.kiro"],
            &[("packages/api/.gitignore", "gen/\n")],
        ));
        // The nearer file takes a directory back in.
        assert!(found(
            &["packages/gen/app/.kiro"],
            &[(".gitignore", "gen/\n"), ("packages/.gitignore", "!gen/\n")],
        ));
        // Patterns for other things change nothing.
        assert!(found(
            &["packages/api/.kiro"],
            &[(".gitignore", "*.log\nnode_modules/\n/coverage-report/\n")],
        ));
    }

    #[cfg(feature = "filesystem")]
    #[test]
    fn an_ignored_kiro_directory_below_the_root_does_not_count() {
        let ignored: &[(&str, &str)] = &[(".gitignore", ".kiro/\n")];
        let ignored_in_project: &[(&str, &str)] = &[("packages/api/.gitignore", "/.kiro\n")];
        // The search: an ignored .kiro is not in a CI checkout.
        assert!(found(&["packages/api/.kiro"], &[]));
        assert!(!found(&["packages/api/.kiro"], ignored));
        assert!(!found(&["packages/api/.kiro"], ignored_in_project));
        // Another project's committed .kiro still counts.
        assert!(found(
            &["packages/api/.kiro", "packages/web/.kiro"],
            ignored_in_project,
        ));
        // Between the file and the root it is the same.
        let (_, config) = repo(&["packages/api/.kiro"], &[]);
        assert_eq!(
            placement("/repo/packages/api/REVIEW_RULES.yaml", &config),
            below("packages/api")
        );
        let (_, config) = repo(&["packages/api/.kiro"], ignored);
        assert_eq!(
            placement("/repo/packages/api/REVIEW_RULES.yaml", &config),
            None
        );
        assert_eq!(placement("/repo/REVIEW_RULES.yaml", &config), None);
        // In the repository root an ignored .kiro counts, as it has since
        // 0.64.0.
        let (_, config) = repo(&[".kiro"], ignored);
        assert_eq!(
            placement("/repo/REVIEW_RULES.yaml", &config),
            Some(KiroReviewerPlacement::Root)
        );
        assert_eq!(
            placement("/repo/docs/REVIEW_RULES.yaml", &config),
            below("docs")
        );
        assert!(is_review_instructions(
            Path::new("/repo/REVIEW.md"),
            &config,
            root()
        ));
    }

    #[test]
    fn an_excluded_kiro_directory_below_the_root_does_not_count() {
        let (_, mut config) = repo(&["packages/api/.kiro"], &[]);
        config.set_exclude(vec!["**/.kiro/**".to_string()]);
        assert!(!has_kiro_project_below(Path::new(ROOT), &config));
        assert_eq!(
            placement("/repo/packages/api/REVIEW_RULES.yaml", &config),
            None
        );
        // In the repository root it counts.
        let (_, mut config) = repo(&[".kiro"], &[]);
        config.set_exclude(vec![".kiro/**".to_string()]);
        assert_eq!(
            placement("/repo/REVIEW_RULES.yaml", &config),
            Some(KiroReviewerPlacement::Root)
        );
    }

    #[test]
    fn kiro_project_search_runs_once_per_validation_run() {
        let (fs, config) = repo(&["packages/api/.kiro", "packages/web/src", "docs"], &[]);
        let review = Path::new("/repo/REVIEW.md");
        // Without a run every question searches again.
        assert!(is_review_instructions(review, &config, root()));
        let one_search = fs.listed();
        assert!(one_search > 0);
        assert!(is_review_instructions(review, &config, root()));
        assert_eq!(fs.listed(), 2 * one_search);

        // In a run the first question searches, in type detection or in a
        // validator, and the others reuse the answer.
        let run = config.for_validation_run();
        let before = fs.listed();
        assert!(is_review_instructions(review, &run, root()));
        assert_eq!(fs.listed(), before + one_search);
        for _ in 0..3 {
            assert!(is_review_instructions(review, &run, root()));
            assert!(review_context(review, &run, root()).unwrap().kiro(&run));
            assert_eq!(
                placement("/repo/REVIEW_RULES.yaml", &run),
                Some(KiroReviewerPlacement::Root)
            );
            assert_eq!(
                placement("/repo/packages/web/REVIEW_RULES.yaml", &run),
                below("packages/web")
            );
        }
        assert_eq!(fs.listed(), before + one_search);

        // The next run asks again: the repository may have changed.
        let next = config.for_validation_run();
        assert!(is_review_instructions(review, &next, root()));
        assert_eq!(fs.listed(), before + 2 * one_search);

        // A search that finds nothing is remembered as well.
        let (fs, config) = repo(&["packages/api/src", "docs"], &[]);
        let run = config.for_validation_run();
        assert!(!is_review_instructions(review, &run, root()));
        let one_search = fs.listed();
        assert!(one_search > 0);
        assert!(!is_review_instructions(review, &run, root()));
        assert_eq!(placement("/repo/REVIEW_RULES.yaml", &run), None);
        assert_eq!(placement("/repo/docs/REVIEW_RULES.yaml", &run), None);
        assert_eq!(fs.listed(), one_search);
    }

    #[test]
    fn kiro_project_search_runs_only_when_its_answer_is_used() {
        // Claude Code shows: a REVIEW.md is review instructions wherever it
        // sits, and nothing asks about Kiro until a check needs it.
        let (fs, config) = repo(&[".claude", "packages/api/.kiro", "services/billing"], &[]);
        for path in ["/repo/REVIEW.md", "/repo/services/billing/REVIEW.md"] {
            assert!(is_review_instructions(Path::new(path), &config, root()));
            assert!(review_context(Path::new(path), &config, root()).is_some());
        }
        assert_eq!(fs.listed(), 0);
        let context = review_context(Path::new("/repo/REVIEW.md"), &config, root()).unwrap();
        assert!(context.kiro(&config));
        assert!(fs.listed() > 0);

        // Without Claude Code only the root REVIEW.md asks: Kiro reviewer
        // reads no other.
        let (fs, config) = repo(&["packages/api/.kiro", "services/billing"], &[]);
        let below_root = Path::new("/repo/services/billing/REVIEW.md");
        assert!(review_context(below_root, &config, root()).is_none());
        assert!(!is_review_instructions(below_root, &config, root()));
        assert_eq!(fs.listed(), 0);
        assert!(is_review_instructions(
            Path::new("/repo/REVIEW.md"),
            &config,
            root()
        ));
        assert!(fs.listed() > 0);

        // Settled without a search: another selected tool, a Kiro CLI
        // without the reviewer, a .kiro at the root, and a REVIEW_RULES.yaml
        // in a folder that is not this repository's own source.
        let (fs, mut config) = repo(&["packages/api/.kiro"], &[]);
        config.set_tools(vec!["claude-code".to_string()]);
        assert_eq!(placement("/repo/REVIEW_RULES.yaml", &config), None);
        assert_eq!(placement("/repo/docs/REVIEW_RULES.yaml", &config), None);
        assert_eq!(fs.listed(), 0);

        let (fs, mut config) = repo(&["packages/api/.kiro"], &[]);
        config.tool_versions_mut().kiro = Some("3.8.0".to_string());
        assert_eq!(placement("/repo/REVIEW_RULES.yaml", &config), None);
        assert!(!is_review_instructions(
            Path::new("/repo/REVIEW.md"),
            &config,
            root()
        ));
        assert_eq!(fs.listed(), 0);

        let (fs, config) = repo(&[".kiro", "packages/api/.kiro"], &[]);
        assert_eq!(
            placement("/repo/REVIEW_RULES.yaml", &config),
            Some(KiroReviewerPlacement::Root)
        );
        assert_eq!(
            placement("/repo/docs/REVIEW_RULES.yaml", &config),
            below("docs")
        );
        assert_eq!(fs.listed(), 0);

        let (fs, config) = repo(&["packages/api/.kiro", "tests/fixtures/review"], &[]);
        assert_eq!(
            placement("/repo/tests/fixtures/review/REVIEW_RULES.yaml", &config),
            None
        );
        assert_eq!(fs.listed(), 0);
    }

    #[test]
    fn a_copy_below_the_root_is_placed_only_in_the_sources_of_this_repository() {
        let (_, mut config) = repo(
            &[
                "packages/api/.kiro",
                "libs/tool/.git",
                "public/site",
                "legacy/app",
            ],
            &[(".gitignore", "public/\n")],
        );
        config.set_exclude(vec!["legacy/**".to_string()]);
        for folder in [
            "packages/api",
            "packages/web",
            "docs",
            ".github",
            "build-tools",
            "demo-app/src",
            "example.com",
        ] {
            assert_eq!(
                placement(&format!("/repo/{folder}/REVIEW_RULES.yaml"), &config),
                below(folder),
                "{folder}"
            );
        }
        let mut left_alone = vec![
            // Scaffolding, test data and build output, by name.
            "templates/service",
            "packages/api/test-fixtures",
            "e2e/app",
            "dist",
            "packages/api/build/out",
            "examples/basic",
            // Another repository.
            "libs/tool",
            "libs/tool/sub",
            // Kept out of the project walk by the configuration.
            "legacy/app",
        ];
        if cfg!(feature = "filesystem") {
            // Ignored by Git.
            left_alone.push("public/site");
        }
        for folder in left_alone {
            assert_eq!(
                placement(&format!("/repo/{folder}/REVIEW_RULES.yaml"), &config),
                None,
                "{folder}"
            );
        }
    }
}
