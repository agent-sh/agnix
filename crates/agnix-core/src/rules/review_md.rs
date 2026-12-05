//! REVIEW.md: repository review instructions.
//!
//! Two tools read the file:
//!
//! - Claude Code's Code Review reads `REVIEW.md` at the repository root and in
//!   most subdirectories (code.claude.com/docs/en/code-review-customize, read
//!   2026-12-05).
//! - Kiro Reviewer reads the root `REVIEW.md` (kirodotdev/kiro-reviewer-action:
//!   README, and `src/limits.ts` at v0.0.2).
//!
//! `REVIEW.md` is a common file name, so the file gets this type, and these
//! rules run, only in a repository that shows the tool is in use (see
//! [`review_context`]).
//!
//! - CC-RV-001 (MEDIUM): subdirectory REVIEW.md in a directory Code Review skips
//! - CC-RV-002 (MEDIUM): REVIEW.md or an included file over a byte limit
//! - CC-RV-003 (MEDIUM): include line that Code Review leaves as plain text or skips
//! - CC-RV-004 (MEDIUM): more than 64 repository links, which drops the root REVIEW.md
//! - KR-RV-001 (HIGH): root REVIEW.md over Kiro Reviewer's 131,072 bytes

use crate::{
    config::{LintConfig, PerFileLintConfig, TargetTool},
    diagnostics::Diagnostic,
    fs::FileSystem,
    parsers::markdown::{extract_markdown_links, mask_code_and_html_comments},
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
/// ("limited to 128 KB" in its README); `checkLimit` fails when the size
/// is greater.
const KIRO_REVIEW_MD_MAX_BYTES: u64 = 131_072;
/// The action the Kiro limit comes from, as a workflow names it.
const KIRO_REVIEWER_ACTION: &str = "kirodotdev/kiro-reviewer-action";
/// Workflow files larger than this are not read when looking for the action.
const WORKFLOW_READ_LIMIT_BYTES: u64 = 262_144;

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

/// What a `REVIEW.md` belongs to: the repository root it is resolved
/// against and the tools that read it there.
pub(crate) struct ReviewContext {
    /// The repository root.
    pub(crate) root: PathBuf,
    /// Claude Code is in use: its Code Review reads the file.
    pub(crate) claude: bool,
    /// Kiro is in use: Kiro Reviewer reads the root file.
    pub(crate) kiro: bool,
}

/// The repository a `REVIEW.md` belongs to and the review tools in use
/// there, or `None` when the root is unknown or no such tool shows.
///
/// The root is the project root of the run, or else the nearest directory
/// above the file that holds `.git`. A tool is in use when it is a selected
/// tool, or nothing is selected and the repository shows it between the file
/// and the root: `.claude/` or `CLAUDE.md` for Claude Code; `.kiro/`, or a
/// workflow that runs kiro-reviewer-action, for Kiro. This mirrors how the
/// Kiro and Windsurf AGENTS.md checks decide.
pub(crate) fn review_context(
    path: &Path,
    config: &LintConfig,
    project_root: Option<&Path>,
) -> Option<ReviewContext> {
    let fs = config.fs().as_ref();
    let root = repository_root(path, fs, project_root)?;
    let (claude, kiro) = review_tools(path, &root, config);
    (claude || kiro).then_some(ReviewContext { root, claude, kiro })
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
    (claude, kiro || runs_kiro_reviewer_action(root, fs))
}

/// Whether a workflow under `.github/workflows/` names kiro-reviewer-action.
fn runs_kiro_reviewer_action(root: &Path, fs: &dyn FileSystem) -> bool {
    let Ok(entries) = fs.read_dir(&root.join(".github").join("workflows")) else {
        return false;
    };
    entries.iter().any(|entry| {
        entry.metadata.is_file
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
    /// `./`, `../`, absolute and backslash paths: the page does not say what
    /// happens, so they are not reported.
    Other,
}

fn classify(target: &str) -> Target {
    if target.starts_with("./")
        || target.starts_with("../")
        || target.starts_with('/')
        || target.contains('\\')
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

/// Markdown links that count toward the limit of 64: "Links to `http`,
/// `https`, or `mailto` addresses and to `#` anchors don't count". Images
/// are left out, since the page speaks of links only.
fn repository_link_count(content: &str) -> usize {
    extract_markdown_links(content)
        .iter()
        .filter(|link| {
            let url = link.url.to_ascii_lowercase();
            !link.is_image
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
        let project_root = config.root_dir().map(PathBuf::as_path);
        let Some(context) = review_context(path, config, project_root) else {
            return diagnostics;
        };
        let is_root = path.parent().is_some_and(|dir| dir == context.root);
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
        // default, fails the job.
        if context.kiro
            && is_root
            && size > KIRO_REVIEW_MD_MAX_BYTES
            && config.is_rule_enabled("KR-RV-001")
        {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    1,
                    0,
                    "KR-RV-001",
                    t!("rules.kr_rv_001.message", size = size),
                )
                .with_suggestion(t!("rules.kr_rv_001.suggestion")),
            );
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

    // CC-RV-001: a file Code Review never reads gets this finding only.
    if let Some(skipped) = directories.iter().find(|name| {
        SKIPPED_DIRECTORIES
            .iter()
            .any(|skip| skip.eq_ignore_ascii_case(name))
    }) {
        if config.is_rule_enabled("CC-RV-001") {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    1,
                    0,
                    "CC-RV-001",
                    t!("rules.cc_rv_001.message", dir = *skipped),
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
                    continue;
                }
                // "If the file or a folder in its path is a symbolic link,
                // replace the link with a copy."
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
                skill
            }
            Target::Name => {
                if siblings.iter().any(|sibling| sibling == name) {
                    // A file included again is the same file, not a new one.
                    if !seen.insert(name) {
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
            if included == MAX_INCLUDES + 1 {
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
