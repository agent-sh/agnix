#![allow(clippy::collapsible_if, clippy::let_and_return)]
//! agnix CLI - The nginx of agent configs

#[cfg(target_os = "linux")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

rust_i18n::i18n!("locales", fallback = "en");

mod json;
mod locale;
mod sarif;
#[cfg(feature = "telemetry")]
pub mod telemetry;
#[cfg(not(feature = "telemetry"))]
mod telemetry_stub;
mod tools;
mod watch;
#[cfg(not(feature = "telemetry"))]
use telemetry_stub as telemetry;

use agnix_core::{
    ValidationOutcome, ValidationResult, ValidatorRegistry, apply_fixes_with_report,
    config::{LintConfig, TargetTool},
    diagnostics::{Diagnostic, DiagnosticLevel, FileError, FixConfidenceTier, LintError},
    eval::{EvalFormat, evaluate_manifest_file},
    fixes::{FixApplyMode, FixApplyOptions, FixReport},
    generate_schema, validate_file_with_registry, validate_paths_with_registry, validate_project,
    without_excluded_files,
};
use clap::{Parser, Subcommand, ValueEnum};
use colored::*;
use rust_i18n::t;
use similar::{ChangeTag, TextDiff};
use std::collections::{HashMap, HashSet};
use std::env;
use std::path::{Component, Path, PathBuf};
use std::process;
use std::time::Instant;

#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum OutputFormat {
    #[default]
    Text,
    Json,
    Sarif,
    Github,
}

/// CLI target argument enum with kebab-case names for command line ergonomics.
/// Separate from TargetTool (which uses PascalCase for config file serialization).
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum TargetArg {
    Pi,
    #[value(alias = "agy")]
    Antigravity,
    #[value(alias = "grok")]
    GrokCode,
    #[value(alias = "oh-my-pi")]
    Omp,
    #[default]
    Generic,
    #[value(name = "claude-code")]
    ClaudeCode,
    Cursor,
    Codex,
    Kiro,
}

/// Apply `--target`: a specific tool selects that tool's rules, the same as
/// `tools = ["<tool>"]`. It sets the tools list rather than the deprecated
/// `target` config field, so no warning names a field the user never wrote,
/// and the default `generic` leaves the loaded config untouched.
fn apply_cli_target(config: &mut LintConfig, target: TargetArg) {
    if let Some(tool) = TargetTool::from(target).tool_name() {
        config.set_tools(vec![tool.to_string()]);
    }
}

impl From<TargetArg> for TargetTool {
    fn from(arg: TargetArg) -> Self {
        match arg {
            TargetArg::Pi => TargetTool::Pi,
            TargetArg::Antigravity => TargetTool::Antigravity,
            TargetArg::GrokCode => TargetTool::GrokCode,
            TargetArg::Omp => TargetTool::Omp,
            TargetArg::Generic => TargetTool::Generic,
            TargetArg::ClaudeCode => TargetTool::ClaudeCode,
            TargetArg::Cursor => TargetTool::Cursor,
            TargetArg::Codex => TargetTool::Codex,
            TargetArg::Kiro => TargetTool::Kiro,
        }
    }
}

#[derive(Parser)]
#[command(name = "agnix")]
#[command(author, version, about, long_about = None)]
#[command(
    about = "The nginx of agent configs",
    long_about = "Validate agent specifications across Claude Code, Cursor, Codex, and beyond.\n\nValidates: Skills • MCP • Hooks • Memory • Plugins"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Paths to validate (defaults to current directory).
    ///
    /// Accepts one or more files or directories. When multiple paths are
    /// passed (e.g. from a pre-commit hook), only those paths are checked
    /// instead of the full project walk.
    #[arg(default_value = ".", num_args = 1..)]
    paths: Vec<PathBuf>,

    /// Strict mode (treat warnings as errors)
    #[arg(short, long)]
    strict: bool,

    /// Validate for one tool only, like `tools = ["<tool>"]` in .agnix.toml (generic runs every rule)
    #[arg(short, long, value_enum, default_value_t = TargetArg::Generic)]
    target: TargetArg,

    /// Config file path
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Ignore inline suppression comments, useful for CI validation.
    #[arg(long)]
    ignore_inline_suppressions: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Apply automatic fixes marked safe
    #[arg(long, group = "fix_mode")]
    fix: bool,

    /// Show what would be fixed without modifying files
    #[arg(long)]
    dry_run: bool,

    /// Apply only safe (HIGH certainty) fixes
    #[arg(long, group = "fix_mode")]
    fix_safe: bool,

    /// Apply all fixes, including medium and LOW-confidence ones
    #[arg(long, group = "fix_mode")]
    fix_unsafe: bool,

    /// Show proposed fixes inline in text output
    #[arg(long)]
    show_fixes: bool,

    /// Output format (text, json, sarif, or github)
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,

    /// Watch mode - re-validate on file changes
    #[arg(short, long)]
    watch: bool,

    /// Set output locale (e.g., en, es, zh-CN)
    #[arg(long)]
    locale: Option<String>,

    /// List supported locales and exit
    #[arg(long)]
    list_locales: bool,

    /// Maximum number of files to validate (security limit)
    /// Default: 10,000. Set to 0 to disable the limit (not recommended).
    #[arg(long)]
    max_files: Option<usize>,
}

/// Output format for evaluation results
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum EvalOutputFormat {
    #[default]
    Markdown,
    Json,
    Csv,
}

/// Output format for `agnix explain`.
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum ExplainOutputFormat {
    #[default]
    Text,
    Json,
}

impl From<EvalOutputFormat> for EvalFormat {
    fn from(f: EvalOutputFormat) -> Self {
        match f {
            EvalOutputFormat::Markdown => EvalFormat::Markdown,
            EvalOutputFormat::Json => EvalFormat::Json,
            EvalOutputFormat::Csv => EvalFormat::Csv,
        }
    }
}

/// Telemetry action for the CLI subcommand.
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub enum TelemetryAction {
    /// Show current telemetry status
    #[default]
    Status,
    /// Enable telemetry (opt-in)
    Enable,
    /// Disable telemetry
    Disable,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate agent configs
    Validate {
        /// Paths to validate (one or more files/directories)
        #[arg(default_value = ".", num_args = 1..)]
        paths: Vec<PathBuf>,
    },

    /// Initialize config file
    Init {
        /// Output path for config
        #[arg(default_value = ".agnix.toml")]
        output: PathBuf,

        /// Replace the file if it already exists
        #[arg(long)]
        force: bool,
    },

    /// Evaluate rule efficacy against labeled test cases
    Eval {
        /// Path to evaluation manifest (YAML file)
        path: PathBuf,

        /// Output format (markdown, json, csv)
        #[arg(long, short, value_enum, default_value_t = EvalOutputFormat::Markdown)]
        format: EvalOutputFormat,

        /// Filter to specific rule prefix (e.g., "AS-", "MCP-")
        #[arg(long)]
        filter: Option<String>,

        /// Show detailed results for each case
        #[arg(long, short)]
        verbose: bool,
    },

    /// Explain a validation rule by ID
    Explain {
        /// Rule ID to explain (e.g., AS-001 or MCP-008)
        rule: String,

        /// Output format (text or json)
        #[arg(long, short, value_enum, default_value_t = ExplainOutputFormat::Text)]
        format: ExplainOutputFormat,
    },

    /// Manage telemetry settings (opt-in usage analytics)
    Telemetry {
        /// Action to perform (status, enable, disable)
        #[arg(value_enum, default_value_t = TelemetryAction::Status)]
        action: TelemetryAction,
    },

    /// Output JSON Schema for configuration files
    Schema {
        /// Output file path (defaults to stdout, or `schemas/agnix.json` with --fix)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Regenerate the schema file in place iff it differs from the current
        /// binary's output. Silent when unchanged, prints a notice when it writes.
        ///
        /// Designed for pre-commit hooks: the hook calls `agnix schema --fix`,
        /// pre-commit fails automatically if the working tree has a post-hook
        /// diff. Defaults `--output` to `schemas/agnix.json` when that flag is
        /// absent.
        #[arg(long)]
        fix: bool,
    },

    /// Check or detect tool versions against `[tool_versions]` in `.agnix.toml`
    #[command(subcommand)]
    Tools(ToolsCommand),
}

/// `agnix tools` subcommands.
///
/// Keeps version pins in `.agnix.toml` honest by cross-referencing them
/// against the CLIs actually installed on PATH.
#[derive(Subcommand)]
enum ToolsCommand {
    /// Compare pinned versions in .agnix.toml against installed CLIs on PATH
    Check {
        /// Exit non-zero when drift or missing CLI is detected. Without this
        /// flag, drift is reported as a warning and the command always exits 0.
        /// Useful in pre-commit or CI when you want to gate on version pin
        /// correctness.
        #[arg(long)]
        strict: bool,
    },
    /// Detect installed tool versions and emit a [tool_versions] TOML snippet
    Detect {
        /// Merge the detected versions into `.agnix.toml`'s [tool_versions]
        /// section in place. Preserves comments, blank lines, and unrelated
        /// keys inside the section. Appends the section if absent.
        #[arg(long)]
        write: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    // Handle --list-locales before anything else
    if cli.list_locales {
        locale::print_supported_locales();
        return;
    }

    // Initialize locale (--locale flag > env var > system locale > "en")
    // Config locale will be applied later when config is loaded
    locale::init(cli.locale.as_deref(), None);

    // Initialize tracing for verbose mode (only for text output to avoid corrupting JSON/SARIF)
    if cli.verbose && matches!(cli.format, OutputFormat::Text) {
        use tracing_subscriber::{EnvFilter, fmt, prelude::*};

        let filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("agnix=debug,agnix_core=debug"));

        tracing_subscriber::registry()
            .with(
                fmt::layer()
                    .with_target(true)
                    .with_level(true)
                    .with_writer(std::io::stderr),
            )
            .with(filter)
            .init();

        tracing::debug!("Verbose mode enabled");
    }

    // Load config early for watch mode to apply config-based locale
    // Watch mode doesn't allow format or fix flags, so we can safely load config here
    if cli.watch {
        let primary = primary_path(&cli.paths);
        let config_path = resolve_config_path(primary, cli.config.as_ref());
        let config = match load_config_or_default(config_path.as_ref()) {
            Ok(config) => config,
            Err(e) => {
                eprintln!("{} {}", t!("cli.error_label").red().bold(), e);
                process::exit(1);
            }
        };

        // Re-initialize locale if config specifies one and no --locale flag was given
        if cli.locale.is_none() {
            if let Some(config_locale) = config.locale() {
                locale::init(None, Some(config_locale));
            }
        }
    }

    let result = match &cli.command {
        Some(Commands::Validate { paths }) => validate_command(paths, &cli),
        Some(Commands::Init { output, force }) => init_command(output, *force),
        Some(Commands::Eval {
            path,
            format,
            filter,
            verbose,
        }) => eval_command(path, *format, filter.as_deref(), *verbose),
        Some(Commands::Explain { rule, format }) => explain_command(rule, *format),
        Some(Commands::Telemetry { action }) => telemetry_command(*action),
        Some(Commands::Schema { output, fix }) => schema_command(output.as_ref(), *fix),
        Some(Commands::Tools(subcmd)) => tools_command(subcmd, &cli),
        None => validate_command(&cli.paths, &cli),
    };

    if let Err(e) = result {
        eprintln!("{} {}", t!("cli.error_label").red().bold(), e);
        process::exit(1);
    }
}

/// Pick a representative path for config resolution, SARIF roots, etc.
///
/// When the user passes multiple paths (common with pre-commit, which expands
/// the changed files into positional args), we still need a single path for
/// things like finding `.agnix.toml` or the git root. The first path is a
/// reasonable default; when no paths are given we fall back to `.`.
fn primary_path(paths: &[PathBuf]) -> &Path {
    paths
        .first()
        .map(PathBuf::as_path)
        .unwrap_or_else(|| Path::new("."))
}

fn format_paths_for_display(paths: &[PathBuf]) -> String {
    match paths.len() {
        0 => ".".to_string(),
        1 => paths[0].display().to_string(),
        _ => format!("{} paths", paths.len()),
    }
}

fn load_config_or_default(path: Option<&PathBuf>) -> anyhow::Result<LintConfig> {
    match path {
        Some(path) => LintConfig::load(path).map_err(|error| {
            anyhow::anyhow!(
                "{}",
                t!(
                    "core.config.load_error",
                    path = path.display().to_string(),
                    error = error.to_string()
                )
            )
        }),
        None => Ok(LintConfig::default()),
    }
}

/// Dispatch validation across one or more paths.
///
/// - A single directory path uses the full project walk (`validate_project`).
/// - Otherwise each path is handled individually: files run through
///   `validate_file_with_registry`, directories fall back to the project walk.
///
/// This lets pre-commit style invocations like
/// `agnix --strict AGENTS.md CLAUDE.md` check only the changed files instead
/// of rescanning the entire repo.
///
/// Before iterating we resolve a workspace root (see [`resolve_batch_root`])
/// and set it on a cloned `LintConfig` so per-file validators see the same
/// `[files]` include/exclude semantics they'd see during a full project walk.
/// Both exclude lists apply to named files too (see [`ExcludeLists`]).
/// Files have to be absolute (see [`absolute_files`]) for patterns to match.
/// The aggregate `files_checked` count is also bounded by
/// `max_files_to_validate` so a large file list from pre-commit can't bypass
/// the DoS guard.
///
/// `config_path` is the file `config` was loaded from. `config_override` is the
/// one given with `--config`.
fn run_validation(
    paths: &[PathBuf],
    config: &LintConfig,
    config_path: Option<&Path>,
    config_override: Option<&PathBuf>,
) -> anyhow::Result<ValidationResult> {
    use agnix_core::{CoreError, ValidationError};

    // Surface the same RootNotFound error as validate_project for paths that
    // don't exist, so CLI behaviour stays consistent.
    for path in paths {
        if !path.exists() {
            return Err(CoreError::Validation(ValidationError::RootNotFound {
                path: path.clone(),
            })
            .into());
        }
    }

    // Resolve a workspace root so per-file validators can apply relative
    // `[files]` patterns and so diagnostics use a stable base path.
    let mut config = config.for_validation_run();
    let root = resolve_batch_root(paths);
    let names_files = paths.iter().any(|path| path.is_file());
    let given = names_files && config_override.is_some();
    if let Some(dir) = config_path.and_then(|path| resolve_pattern_root(path, &root, given)) {
        config.set_pattern_root(dir);
    }
    config.set_root_dir(root);

    if paths.len() == 1 && paths[0].is_dir() {
        return Ok(validate_project(&paths[0], &config)?);
    }

    let mut registry = ValidatorRegistry::with_defaults();
    for name in &config.rules().disabled_validators {
        registry.disable_validator_owned(name);
    }

    let exclude_lists = ExcludeLists::load(paths, &config, config_path, config_override)?;
    let paths = &exclude_lists.keep_named()?;
    if paths.iter().any(|path| path.is_dir()) {
        let mut result = validate_paths_with_registry(paths, &config, &registry)?;
        // The walk knows one config. Leave out what the others exclude.
        let found = result.diagnostics.iter().map(|d| d.file.clone()).collect();
        let kept = exclude_lists.keep_found(found)?;
        result.diagnostics.retain(|d| kept.contains(&d.file));
        return Ok(result);
    }

    // The exclude lists have been applied. The one of the run's config must not
    // hide a file that another config governs.
    let mut other_config = config.clone();
    other_config.files_mut().exclude.clear();
    let max_files = config.max_files_to_validate();
    let mut diagnostics = Vec::new();
    let mut files_checked = 0usize;
    for path in paths {
        let config = match exclude_lists.governed_by_run_config(path) {
            true => &config,
            false => &other_config,
        };
        if let Some(limit) = max_files {
            if files_checked >= limit {
                return Err(CoreError::Validation(ValidationError::TooManyFiles {
                    count: files_checked,
                    limit,
                })
                .into());
            }
        }
        match validate_file_with_registry(path, config, &registry)? {
            ValidationOutcome::Success(d) => {
                files_checked += 1;
                diagnostics.extend(d);
            }
            ValidationOutcome::Skipped => {}
            ValidationOutcome::IoError(err) => {
                // Propagate so JSON/SARIF consumers see the failure in exit
                // code and text consumers get a clear error instead of a
                // silent warning that still exits 0.
                return Err(CoreError::File(err).into());
            }
            _ => {}
        }
    }
    Ok(ValidationResult::new(diagnostics, files_checked))
}

/// Markers that identify a workspace root. `.git` is matched as a directory or
/// a file so git worktrees and submodules resolve to their own root, matching
/// how `agnix-core` walks for a repo root when no root is configured.
const PROJECT_ROOT_MARKERS: [&str; 2] = [".git", ".agnix.toml"];

/// Resolve the workspace root for an explicit list of paths.
///
/// The root must not depend on argument order. Deriving it from the first path
/// made `CLAUDE.md`'s root-relative `@imports` look like they escaped the
/// project whenever a file in a subdirectory came first, and pre-commit passes
/// the staged files as positional args in sorted order, so `.claude/...` sorted
/// ahead of `CLAUDE.md` and became the root (#1368).
///
/// The deepest common ancestor of every path is order-independent. Walking up
/// from there to the nearest project marker keeps a partial file list on the
/// same root a full project walk would use, so the result also doesn't depend
/// on which files a given commit happens to touch. With no marker anywhere
/// above the paths, the common ancestor is used as-is.
fn resolve_batch_root(paths: &[PathBuf]) -> PathBuf {
    let mut common: Option<PathBuf> = None;
    for path in paths {
        let dir = if path.is_dir() {
            path.clone()
        } else {
            match path.parent() {
                // A bare filename has an empty parent, which means cwd.
                Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
                _ => PathBuf::from("."),
            }
        };
        let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
        common = Some(match common {
            Some(current) => common_ancestor(&current, &dir),
            None => dir,
        });
    }

    // No paths, or paths with nothing in common (separate mounts, different
    // Windows drives): fall back to cwd rather than to the filesystem root.
    let common = common
        .filter(|dir| dir.components().next().is_some())
        .unwrap_or_else(|| std::fs::canonicalize(".").unwrap_or_else(|_| PathBuf::from(".")));

    find_project_root(&common).unwrap_or(common)
}

/// The folder that the patterns of the config file `path` are relative to, when
/// that is not the workspace `root` but holds it.
///
/// A nested repository has its own root, while the config file may lie in the
/// outer one. A config file `given` with `--config` for named files can be kept
/// anywhere. When its folder does not hold them, its patterns are read from the
/// project agnix runs in.
fn resolve_pattern_root(path: &Path, root: &Path, given: bool) -> Option<PathBuf> {
    let holds_root = |dir: &PathBuf| root.starts_with(dir);
    let own = config_dir(path).filter(holds_root);
    own.or_else(|| running_project().filter(|dir| given && holds_root(dir)))
}

/// The project agnix runs in, or the working directory without a marker.
fn running_project() -> Option<PathBuf> {
    let cwd = std::fs::canonicalize(".").ok()?;
    Some(find_project_root(&cwd).unwrap_or(cwd))
}

/// The folder of a `.agnix.toml`.
fn config_dir(path: &Path) -> Option<PathBuf> {
    if path.file_name()? != ".agnix.toml" {
        return None;
    }
    let dir = path.parent().filter(|dir| !dir.as_os_str().is_empty());
    std::fs::canonicalize(dir.unwrap_or(Path::new("."))).ok()
}

/// The exclude lists of a run. The config that governs a named path decides
/// which files of it are left out.
///
/// Only one config decides which rules run, and which one depends on the first
/// path. What `--fix` may edit and which findings are shown must not, so each
/// path keeps the exclude lists it has when it is named alone. Their patterns
/// are read from the folder of their own config file.
struct ExcludeLists {
    /// Each config, as often as there are folders its patterns can be relative
    /// to.
    configs: Vec<Vec<LintConfig>>,
    /// Every named path with the index of its config.
    governed: Vec<(PathBuf, usize)>,
}

impl ExcludeLists {
    fn load(
        paths: &[PathBuf],
        config: &LintConfig,
        config_path: Option<&Path>,
        config_override: Option<&PathBuf>,
    ) -> anyhow::Result<Self> {
        let mut run_config = config.clone();
        if config_override.is_some() {
            // A config given with `--config` can be kept beside the files. Its
            // patterns count from its own folder and from the project agnix
            // runs in, as in the walk of that project.
            let mut in_project = config.clone();
            if let Some(project) = running_project() {
                in_project.set_pattern_root(project);
            }
            if let Some(dir) = config_path.and_then(config_dir) {
                run_config.set_pattern_root(dir);
            }
            return Ok(Self {
                configs: vec![vec![run_config, in_project]],
                governed: paths.iter().map(|path| (path.clone(), 0)).collect(),
            });
        }
        if let Some(dir) = config_path.and_then(config_dir) {
            run_config.set_pattern_root(dir);
        }
        let mut configs = vec![vec![run_config]];
        let mut sources = vec![config_path.map(Path::to_path_buf)];
        let mut by_folder: HashMap<&Path, usize> = HashMap::new();
        let mut governed = Vec::new();
        for path in paths {
            let folder = match path.is_dir() {
                true => path,
                false => path.parent().unwrap_or(path),
            };
            let index = match by_folder.get(folder) {
                Some(index) => *index,
                None => {
                    let source = resolve_config_path(path, None);
                    match sources.iter().position(|known| *known == source) {
                        Some(index) => index,
                        None => {
                            // Without a config file the default excludes
                            // count, from the root.
                            let mut other = load_config_or_default(source.as_ref())?;
                            if let Some(root) = config.root_dir() {
                                other.set_root_dir(root.to_path_buf());
                            }
                            if let Some(dir) = source.as_deref().and_then(config_dir) {
                                other.set_pattern_root(dir);
                            }
                            configs.push(vec![other]);
                            sources.push(source);
                            configs.len() - 1
                        }
                    }
                }
            };
            by_folder.insert(folder, index);
            governed.push((path.clone(), index));
        }
        Ok(Self { configs, governed })
    }

    /// Whether the config of the run is the one that governs this named path.
    fn governed_by_run_config(&self, path: &Path) -> bool {
        self.governed
            .iter()
            .any(|(named, index)| *index == 0 && named == path)
    }

    /// The named paths without the files that are excluded.
    fn keep_named(&self) -> agnix_core::LintResult<Vec<PathBuf>> {
        let kept = self.keep(&self.governed)?;
        let named = self.governed.iter().map(|(path, _)| path);
        Ok(named.filter(|path| kept.contains(*path)).cloned().collect())
    }

    /// Those of the files `found` in named folders that are not excluded.
    fn keep_found(&self, found: HashSet<PathBuf>) -> agnix_core::LintResult<HashSet<PathBuf>> {
        let folders: Vec<(PathBuf, usize)> = self
            .governed
            .iter()
            .filter(|(path, _)| path.is_dir())
            .filter_map(|(path, index)| Some((std::fs::canonicalize(path).ok()?, *index)))
            .collect();
        // The innermost named folder that holds the file. A file that was
        // named itself has been through `keep_named`.
        let governing = |file: &Path| {
            let folder = std::fs::canonicalize(file.parent()?).ok()?;
            folders
                .iter()
                .filter(|(named, _)| folder.starts_with(named))
                .max_by_key(|(named, _)| named.components().count())
                .map(|(_, index)| *index)
        };
        let named: HashSet<&PathBuf> = self.governed.iter().map(|(path, _)| path).collect();
        let mut kept = HashSet::new();
        let mut governed = Vec::new();
        for file in found {
            match governing(&file) {
                Some(index) if !named.contains(&file) => governed.push((file, index)),
                _ => {
                    kept.insert(file);
                }
            }
        }
        kept.extend(self.keep(&governed)?);
        Ok(kept)
    }

    fn keep(&self, governed: &[(PathBuf, usize)]) -> agnix_core::LintResult<HashSet<PathBuf>> {
        let mut kept = HashSet::new();
        for (index, configs) in self.configs.iter().enumerate() {
            let paths = governed.iter().filter(|(_, of)| *of == index);
            let paths: Vec<PathBuf> = paths.map(|(path, _)| path.clone()).collect();
            let paths = configs.iter().try_fold(paths, |paths, config| {
                without_excluded_files(&paths, config)
            })?;
            kept.extend(paths);
        }
        Ok(kept)
    }
}

/// `paths` with every file as an absolute path, so that config patterns and
/// report paths do not depend on the working directory. Also returns the folder
/// that each relative path starts in.
///
/// Links keep their own path, because rules tell a linked copy from the
/// original. Only the part up to the last `..` is resolved: patterns cannot
/// match it. Directories are left as given: the walk resolves them itself.
fn absolute_files(paths: &[PathBuf]) -> (Vec<PathBuf>, HashMap<PathBuf, PathBuf>) {
    // Canonical like the workspace root, which matters on Windows.
    let cwd = std::fs::canonicalize(".").unwrap_or_default();
    let mut named_from = HashMap::new();
    let files = paths
        .iter()
        .map(|path| {
            if !path.is_file() {
                return path.clone();
            }
            let parts: Vec<_> = path.components().collect();
            let climb = parts
                .iter()
                .rposition(|part| *part == Component::ParentDir)
                .map_or(0, |last| last + 1);
            let start = cwd.join(parts[..climb].iter().collect::<PathBuf>());
            let start = match climb {
                0 => cwd.clone(),
                _ => std::fs::canonicalize(&start).unwrap_or(start),
            };
            // Collecting the components drops `.` in the middle of a path.
            let rest: PathBuf = parts[climb..]
                .iter()
                .filter(|part| **part != Component::CurDir)
                .collect();
            let file = start.join(rest);
            if path.is_relative() {
                named_from.insert(file.clone(), start);
            }
            file
        })
        .collect();
    (files, named_from)
}

/// The folder that SARIF and GitHub paths are relative to: the repository agnix
/// runs in when it holds all `paths`, else the one of the first path.
///
/// A path counts where it is spelled. A link in this repository belongs to it,
/// wherever its target is.
fn resolve_report_root(paths: &[PathBuf]) -> PathBuf {
    let cwd = std::fs::canonicalize(".").unwrap_or_else(|_| PathBuf::from("."));
    let holds = |repo: &Path, path: &PathBuf| match path.is_dir() {
        true => std::fs::canonicalize(path).is_ok_and(|dir| dir.starts_with(repo)),
        false => path.starts_with(repo),
    };
    if let Some(repo) = sarif::find_git_root(&cwd)
        && paths.iter().all(|path| holds(&repo, path))
    {
        return repo;
    }
    let first = primary_path(paths);
    let dir = match first.is_file() {
        true => first.parent().unwrap_or(first),
        false => first,
    };
    sarif::find_git_root(dir).unwrap_or(cwd)
}

/// Deepest directory that is an ancestor of, or equal to, both paths.
fn common_ancestor(left: &Path, right: &Path) -> PathBuf {
    let mut shared = PathBuf::new();
    for (left_component, right_component) in left.components().zip(right.components()) {
        if left_component != right_component {
            break;
        }
        shared.push(left_component);
    }
    shared
}

/// Nearest ancestor of `dir`, including `dir` itself, holding a project marker.
fn find_project_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .filter(|ancestor| !ancestor.as_os_str().is_empty())
        .find(|ancestor| {
            PROJECT_ROOT_MARKERS
                .iter()
                .any(|marker| ancestor.join(marker).exists())
        })
        .map(Path::to_path_buf)
}

/// Print what is wrong in a config that loads, such as an unknown rule ID.
fn print_config_warnings(config: &LintConfig) {
    let config_warnings = config.validate();
    if config_warnings.is_empty() {
        return;
    }
    for warning in &config_warnings {
        eprintln!(
            "{} [{}] {}",
            t!("cli.config_warning_label").yellow().bold(),
            warning.field.dimmed(),
            warning.message
        );
        if let Some(suggestion) = &warning.suggestion {
            eprintln!("  {} {}", t!("cli.hint_label").cyan(), suggestion);
        }
    }
    eprintln!();
}

fn count_errors_warnings(diagnostics: &[Diagnostic]) -> (usize, usize) {
    let errors = diagnostics
        .iter()
        .filter(|d| d.level == DiagnosticLevel::Error)
        .count();
    let warnings = diagnostics
        .iter()
        .filter(|d| d.level == DiagnosticLevel::Warning)
        .count();
    (errors, warnings)
}

fn files_checked_text(files_checked: usize) -> std::borrow::Cow<'static, str> {
    if files_checked == 0 {
        t!("cli.no_files_checked")
    } else {
        t!(
            "cli.files_checked",
            count = files_checked,
            word = if files_checked == 1 {
                t!("cli.file_singular")
            } else {
                t!("cli.file_plural")
            }
        )
    }
}

/// The summary line that says how many files the findings come from.
fn print_files_checked(files_checked: usize) {
    let text = files_checked_text(files_checked);
    if files_checked == 0 {
        println!("  {}", text.yellow());
    } else {
        println!("  {text}");
    }
}

/// Text output for a run without findings. A run that checked nothing must not
/// read as a clean one.
fn print_clean_result(files_checked: usize) {
    let text = files_checked_text(files_checked);
    if files_checked == 0 {
        println!("{}", text.yellow().bold());
    } else {
        println!("{} ({text})", t!("cli.no_issues_found").green().bold());
    }
}

/// Number of diagnostics that applying fixes in this mode would change a file
/// for. It asks the fix engine, which picks between alternatives, drops fixes
/// that depend on others and never writes through a symlink.
fn count_fixable(diagnostics: &[Diagnostic], mode: FixApplyMode) -> usize {
    let candidates: Vec<Diagnostic> = diagnostics
        .iter()
        .filter(|diag| diag.has_fixes() && !diag.file.is_symlink())
        .cloned()
        .collect();
    let options = FixApplyOptions::new(true, mode);
    let results = agnix_core::apply_fixes_with_options(&candidates, options).unwrap_or_default();

    let mut applied: HashMap<(&Path, &str), usize> = HashMap::new();
    for result in &results {
        for description in &result.applied {
            *applied.entry((&result.path, description)).or_default() += 1;
        }
    }
    candidates
        .iter()
        .filter(|diag| {
            diag.fixes.iter().any(|fix| {
                match applied.get_mut(&(diag.file.as_path(), fix.description.as_str())) {
                    Some(left) if *left > 0 => {
                        *left -= 1;
                        true
                    }
                    _ => false,
                }
            })
        })
        .count()
}

#[tracing::instrument(skip(cli), fields(paths_count = paths.len()))]
fn validate_command(paths: &[PathBuf], cli: &Cli) -> anyhow::Result<()> {
    tracing::debug!("Starting validation");

    // Watch mode validation
    if cli.watch {
        if !matches!(cli.format, OutputFormat::Text) {
            return Err(anyhow::anyhow!("{}", t!("cli.watch_error_text_only")));
        }
        let should_fix = cli.fix || cli.fix_safe || cli.fix_unsafe || cli.dry_run;
        if should_fix {
            return Err(anyhow::anyhow!("{}", t!("cli.watch_error_fix")));
        }
        if paths.len() > 1 {
            return Err(anyhow::anyhow!("{}", t!("cli.watch_error_single_path")));
        }

        let path = primary_path(paths).to_path_buf();
        let path_for_watch = path.clone();
        let strict = cli.strict;
        let verbose = cli.verbose;
        let target = cli.target;
        let config_override = cli.config.clone();
        let ignore_inline_suppressions = cli.ignore_inline_suppressions;

        return watch::watch_and_validate(&path_for_watch, move || {
            run_single_validation(
                &path,
                strict,
                verbose,
                target,
                config_override.as_ref(),
                ignore_inline_suppressions,
            )
        });
    }

    let primary = primary_path(paths);
    let config_path = resolve_config_path(primary, cli.config.as_ref());
    tracing::debug!(config_path = ?config_path, "Resolved config path");

    let mut config = load_config_or_default(config_path.as_ref())?;

    // Re-initialize locale if config specifies one and no --locale flag was given
    if cli.locale.is_none() {
        if let Some(config_locale) = config.locale() {
            locale::init(None, Some(config_locale));
        }
    }

    apply_cli_target(&mut config, cli.target);
    if cli.ignore_inline_suppressions {
        config.set_ignore_inline_suppressions(true);
    }

    // Validate config semantics and display warnings on stderr. JSON carries
    // them in the report instead: released versions of the GitHub Action parse
    // stdout and stderr together, so one line here would cost them the report.
    if !matches!(cli.format, OutputFormat::Json) {
        print_config_warnings(&config);
    }

    // Apply --max-files override if specified
    if let Some(max_files) = cli.max_files {
        // 0 means disable the limit (not recommended for security)
        if max_files == 0 {
            eprintln!(
                "{} --max-files=0 disables file count protection. This may allow DoS via large projects.",
                "Warning:".yellow().bold()
            );
            config.set_max_files_to_validate(None);
        } else if max_files > 1_000_000 {
            // Warn on very high limits (>1M files is likely a mistake or attack)
            eprintln!(
                "{} --max-files={} is very high. Consider using the default (10,000) for better performance.",
                "Warning:".yellow().bold(),
                max_files
            );
            config.set_max_files_to_validate(Some(max_files));
        } else {
            config.set_max_files_to_validate(Some(max_files));
        }
    }
    let should_fix = cli.fix || cli.fix_safe || cli.fix_unsafe || cli.dry_run;
    if should_fix && !matches!(cli.format, OutputFormat::Text) {
        return Err(anyhow::anyhow!("{}", t!("cli.fix_error_text_only")));
    }

    let (files, named_from) = absolute_files(paths);
    config.set_named_from(named_from.clone());

    // Resolve absolute path for consistent relative output.
    // SARIF uses the git repository root so artifact URIs are relative to the
    // workspace root, which IDEs expect. Text/JSON use CWD for backwards compatibility.
    let base_path = if matches!(cli.format, OutputFormat::Sarif | OutputFormat::Github) {
        resolve_report_root(&files)
    } else {
        std::fs::canonicalize(".").unwrap_or_else(|_| PathBuf::from("."))
    };

    // For machine-readable output (JSON/SARIF), force English locale so that
    // diagnostic messages are always in English for tooling interoperability.
    // Save and restore the user's locale so that any subsequent stderr output
    // (e.g., error messages) remains in their chosen locale.
    let is_machine_output = matches!(
        cli.format,
        OutputFormat::Json | OutputFormat::Sarif | OutputFormat::Github
    );
    let saved_locale = if is_machine_output {
        let current = rust_i18n::locale().to_string();
        rust_i18n::set_locale("en");
        Some(current)
    } else {
        None
    };

    // In English like the rest of the report
    let json_config_warnings = if matches!(cli.format, OutputFormat::Json) {
        config.validate()
    } else {
        Vec::new()
    };

    // Time the validation for telemetry
    let validation_start = Instant::now();

    let ValidationResult {
        mut diagnostics,
        files_checked,
        ..
    } = run_validation(&files, &config, config_path.as_deref(), cli.config.as_ref())?;

    // Text and JSON name a file as it was passed, and other files from the
    // working directory. SARIF and GitHub need the path from the repository root.
    if matches!(cli.format, OutputFormat::Text | OutputFormat::Json)
        && paths.iter().all(|path| path.is_file())
    {
        let given: HashMap<_, _> = files.iter().zip(paths).collect();
        for diag in &mut diagnostics {
            if let Some(path) = given.get(&diag.file) {
                diag.file = path.to_path_buf();
            } else if !named_from.is_empty()
                && let Ok(path) = diag.file.strip_prefix(&base_path)
            {
                diag.file = path.to_path_buf();
            }
        }
    }

    // Restore user locale after validation so stderr messages use their language
    if let Some(ref locale) = saved_locale {
        rust_i18n::set_locale(locale);
    }

    let validation_duration = validation_start.elapsed();

    tracing::debug!(
        files_checked = files_checked,
        diagnostics_count = diagnostics.len(),
        "Validation complete"
    );

    // Record telemetry (non-blocking, respects opt-in)
    record_telemetry_event(&diagnostics, validation_duration);

    // Handle JSON output format
    if matches!(cli.format, OutputFormat::Json) {
        let mut json_output = json::diagnostics_to_json(&diagnostics, &base_path, files_checked);
        json_output.config_warnings = json_config_warnings.into_iter().map(Into::into).collect();
        let json_str = serde_json::to_string_pretty(&json_output)?;
        println!("{}", json_str);

        // Exit with error code if there are errors (use summary to avoid re-iterating)
        if json_output.summary.errors > 0 || (cli.strict && json_output.summary.warnings > 0) {
            process::exit(1);
        }
        return Ok(());
    }

    // Handle SARIF output format
    if matches!(cli.format, OutputFormat::Sarif) {
        let sarif = sarif::diagnostics_to_sarif(&diagnostics, &base_path);
        let json = serde_json::to_string_pretty(&sarif)?;
        println!("{}", json);

        // Exit with error code if there are errors
        let has_errors = diagnostics
            .iter()
            .any(|d| d.level == DiagnosticLevel::Error);
        let has_warnings = diagnostics
            .iter()
            .any(|d| d.level == DiagnosticLevel::Warning);

        if has_errors || (cli.strict && has_warnings) {
            process::exit(1);
        }
        return Ok(());
    }

    // Handle GitHub Actions annotation output format
    if matches!(cli.format, OutputFormat::Github) {
        print_github_annotations(&diagnostics, &base_path);

        let has_errors = diagnostics
            .iter()
            .any(|d| d.level == DiagnosticLevel::Error);
        let has_warnings = diagnostics
            .iter()
            .any(|d| d.level == DiagnosticLevel::Warning);

        if has_errors || (cli.strict && has_warnings) {
            process::exit(1);
        }
        return Ok(());
    }

    // Text output format
    println!(
        "{} {}",
        t!("cli.validating").cyan().bold(),
        format_paths_for_display(paths)
    );
    println!();

    if diagnostics.is_empty() {
        print_clean_result(files_checked);
        return Ok(());
    }

    let (errors, warnings) = count_errors_warnings(&diagnostics);
    let infos = diagnostics
        .iter()
        .filter(|d| d.level == DiagnosticLevel::Info)
        .count();
    let fixable_safe = count_fixable(&diagnostics, FixApplyMode::SafeOnly);
    let fixable = count_fixable(&diagnostics, FixApplyMode::All).max(fixable_safe);

    for diag in &diagnostics {
        let level_str = match diag.level {
            DiagnosticLevel::Error => "error".red().bold(),
            DiagnosticLevel::Warning => "warning".yellow().bold(),
            DiagnosticLevel::Info => "info".blue().bold(),
        };

        let fixable_marker = if diag.has_fixes() {
            format!(" {}", t!("cli.fixable")).green().to_string()
        } else {
            String::new()
        };

        println!(
            "{}:{}:{} {}: {}{}",
            diag.file.display().to_string().dimmed(),
            diag.line,
            diag.column,
            level_str,
            diag.message,
            fixable_marker
        );
        if let Some(frame) = render_code_frame(diag) {
            println!("{frame}");
        }

        if cli.verbose {
            println!("  {} {}", t!("cli.rule_label").dimmed(), diag.rule.dimmed());
            if let Some(ref meta) = diag.metadata {
                let tool_info = match &meta.applies_to_tool {
                    Some(tool) => tool.as_str().into(),
                    None => t!("cli.generic_tool"),
                };
                println!(
                    "  {} {} | {} {} | {} {}",
                    t!("cli.category_label").dimmed(),
                    meta.category,
                    t!("cli.severity_label").dimmed(),
                    meta.severity,
                    t!("cli.tool_label").dimmed(),
                    tool_info
                );
            }
            if let Some(suggestion) = &diag.suggestion {
                println!("  {} {}", t!("cli.help_label").cyan(), suggestion);
            }
            if let Some(assumption) = &diag.assumption {
                println!("  {} {}", t!("cli.note_label").yellow(), assumption);
            }
        }

        if cli.verbose || cli.show_fixes {
            for fix in &diag.fixes {
                let tier = confidence_tier_label(fix.confidence_tier());
                let confidence_pct = (fix.confidence_score() * 100.0).round() as i32;
                let mut qualifiers = Vec::new();
                if let Some(group) = fix.group.as_deref() {
                    qualifiers.push(format!("group={group}"));
                }
                if let Some(depends_on) = fix.depends_on.as_deref() {
                    qualifiers.push(format!("depends_on={depends_on}"));
                }
                let qualifier_text = if qualifiers.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", qualifiers.join(", "))
                };
                println!(
                    "  {} {} ({} {}%){}",
                    t!("cli.fix_label").green(),
                    fix.description,
                    tier,
                    confidence_pct,
                    qualifier_text
                );
            }
        }
        println!();
    }

    println!("{}", "-".repeat(60).dimmed());
    println!(
        "{}",
        t!(
            "cli.found_errors_warnings",
            errors = errors,
            error_word = if errors == 1 {
                t!("cli.error_singular")
            } else {
                t!("cli.error_plural")
            },
            warnings = warnings,
            warning_word = if warnings == 1 {
                t!("cli.warning_singular")
            } else {
                t!("cli.warning_plural")
            }
        )
    );

    if infos > 0 {
        println!("{}", t!("cli.info_messages", count = infos));
    }

    print_files_checked(files_checked);

    if fixable > 0 {
        let word = if fixable == 1 {
            t!("cli.issue_is")
        } else {
            t!("cli.issues_are")
        };
        let text = if fixable_safe == 0 || fixable_safe == fixable {
            t!(
                "cli.fixable_issues",
                count = fixable,
                word = word,
                flag = if fixable_safe == 0 {
                    "--fix-unsafe"
                } else {
                    "--fix"
                }
            )
        } else {
            t!(
                "cli.fixable_issues_split",
                count = fixable,
                word = word,
                safe = fixable_safe,
                more = fixable - fixable_safe
            )
        };
        println!("{text}");
    }

    let mut final_errors = errors;
    let mut final_warnings = warnings;
    let mut fixes_failed = false;

    if should_fix {
        let apply_mode = resolve_fix_mode(cli);
        println!();
        let action_mode = if cli.dry_run {
            t!("cli.preview")
        } else {
            t!("cli.applying")
        };
        let confidence_mode: String = match apply_mode {
            FixApplyMode::SafeOnly => t!("cli.safe_only").to_string(),
            FixApplyMode::SafeAndMedium => " (safe + medium)".to_string(),
            FixApplyMode::All => " (all confidence levels)".to_string(),
        };
        println!(
            "{}",
            t!(
                "cli.applying_fixes",
                mode = action_mode.cyan().bold(),
                safe_mode = confidence_mode
            )
        );

        let FixReport {
            fixed: results,
            failures,
            ..
        } = apply_fixes_with_report(
            &diagnostics,
            FixApplyOptions::new(cli.dry_run, apply_mode),
            None,
        );
        let (skipped, failed): (Vec<_>, Vec<_>) = failures.iter().partition(|failure| {
            matches!(failure.error, LintError::File(FileError::Symlink { .. }))
        });
        fixes_failed = !failed.is_empty();

        if results.is_empty() && failures.is_empty() {
            println!("{}", t!("cli.no_fixes"));
        } else {
            for result in &results {
                println!();
                println!(
                    "  {} {}",
                    if cli.dry_run {
                        t!("cli.would_fix")
                    } else {
                        t!("cli.fixed")
                    }
                    .green(),
                    result.path.display()
                );
                for desc in &result.applied {
                    println!("    - {}", desc);
                }

                if cli.dry_run && cli.verbose {
                    println!();
                    println!("  {}:", t!("cli.diff_label").yellow());
                    show_diff(&result.original, &result.fixed);
                }
            }

            if !failures.is_empty() {
                println!();
            }
            for failure in &skipped {
                let target = std::fs::read_link(&failure.path).unwrap_or_default();
                println!(
                    "  {} {}",
                    t!("cli.skipped").yellow(),
                    t!(
                        "cli.fix_skipped_symlink",
                        path = failure.path.display().to_string(),
                        target = target.display().to_string()
                    )
                );
            }
            for failure in &failed {
                // The file error names the path; its source says what went wrong.
                let reason = std::error::Error::source(&failure.error)
                    .map_or_else(|| failure.error.to_string(), ToString::to_string);
                println!(
                    "  {} {} ({reason})",
                    t!("cli.fix_failed").red().bold(),
                    failure.path.display()
                );
            }

            println!();
            let action = if cli.dry_run {
                t!("cli.would_fix")
            } else {
                t!("cli.fixed")
            };
            for (action, count) in [
                (action.green().bold(), results.len()),
                (t!("cli.skipped").yellow().bold(), skipped.len()),
                (t!("cli.fix_failed").red().bold(), failed.len()),
            ] {
                if count > 0 {
                    println!(
                        "{}",
                        t!(
                            "cli.fix_summary",
                            action = action,
                            count = count,
                            word = if count == 1 {
                                t!("cli.file_singular")
                            } else {
                                t!("cli.file_plural")
                            }
                        )
                    );
                }
            }
        }

        // Re-run validation after applying fixes so exit code reflects remaining issues.
        if !cli.dry_run {
            let ValidationResult {
                diagnostics: post_fix_diagnostics,
                ..
            } = run_validation(&files, &config, config_path.as_deref(), cli.config.as_ref())?;

            (final_errors, final_warnings) = count_errors_warnings(&post_fix_diagnostics);
        }
    } else if fixable > 0 {
        println!();
        println!(
            "{} {}",
            t!("cli.hint_label").cyan(),
            t!(
                "cli.hint_run_fix",
                flag = if fixable_safe == 0 {
                    "--fix-unsafe"
                } else if fixable_safe == fixable {
                    "--fix"
                } else {
                    "--fix / --fix-unsafe"
                }
                .bold()
            )
        );
    }

    // Exit with error if errors remain (even after fixing), strict mode with
    // warnings, or a fix that could not be written
    if final_errors > 0 || (cli.strict && final_warnings > 0) || fixes_failed {
        process::exit(1);
    }

    Ok(())
}

/// Run a single validation pass (for watch mode)
/// Returns true if there are errors
fn run_single_validation(
    path: &Path,
    strict: bool,
    verbose: bool,
    target: TargetArg,
    config_override: Option<&PathBuf>,
    ignore_inline_suppressions: bool,
) -> anyhow::Result<bool> {
    let config_path = resolve_config_path(path, config_override);

    let mut config = load_config_or_default(config_path.as_ref())?;
    apply_cli_target(&mut config, target);
    if ignore_inline_suppressions {
        config.set_ignore_inline_suppressions(true);
    }
    print_config_warnings(&config);
    let root = resolve_batch_root(&[path.to_path_buf()]);
    if let Some(dir) = config_path
        .as_deref()
        .and_then(|path| resolve_pattern_root(path, &root, false))
    {
        config.set_pattern_root(dir);
    }
    config.set_root_dir(root);

    let ValidationResult {
        diagnostics,
        files_checked,
        ..
    } = validate_project(path, &config)?;

    println!("{} {}", t!("cli.validating").cyan().bold(), path.display());
    println!();

    if diagnostics.is_empty() {
        print_clean_result(files_checked);
        return Ok(false);
    }

    let errors = diagnostics
        .iter()
        .filter(|d| d.level == DiagnosticLevel::Error)
        .count();
    let warnings = diagnostics
        .iter()
        .filter(|d| d.level == DiagnosticLevel::Warning)
        .count();

    for diag in &diagnostics {
        let level_str = match diag.level {
            DiagnosticLevel::Error => "error".red().bold(),
            DiagnosticLevel::Warning => "warning".yellow().bold(),
            DiagnosticLevel::Info => "info".blue().bold(),
        };

        println!(
            "{}:{}:{} {}: {}",
            diag.file.display().to_string().dimmed(),
            diag.line,
            diag.column,
            level_str,
            diag.message,
        );

        if verbose {
            println!("  {} {}", t!("cli.rule_label").dimmed(), diag.rule.dimmed());
            if let Some(suggestion) = &diag.suggestion {
                println!("  {} {}", t!("cli.help_label").cyan(), suggestion);
            }
        }
        println!();
    }

    println!("{}", "-".repeat(60).dimmed());
    println!(
        "{}",
        t!(
            "cli.found_errors_warnings",
            errors = errors,
            error_word = if errors == 1 {
                t!("cli.error_singular")
            } else {
                t!("cli.error_plural")
            },
            warnings = warnings,
            warning_word = if warnings == 1 {
                t!("cli.warning_singular")
            } else {
                t!("cli.warning_plural")
            }
        )
    );
    print_files_checked(files_checked);

    Ok(errors > 0 || (strict && warnings > 0))
}

fn resolve_config_path(path: &Path, config_override: Option<&PathBuf>) -> Option<PathBuf> {
    if let Some(config) = config_override {
        return Some(config.clone());
    }

    let start = if path.is_dir() {
        path
    } else {
        path.parent().unwrap_or(Path::new(""))
    };
    let start = if start.as_os_str().is_empty() {
        Path::new(".")
    } else {
        start
    };
    let start = start.canonicalize().unwrap_or_else(|_| start.to_path_buf());

    // The nearest `.agnix.toml` from the target up to its repository root
    // governs it, wherever agnix runs from. This matches the workspace root
    // `resolve_batch_root` picks, so results do not depend on the working
    // directory.
    for dir in start.ancestors() {
        let candidate = dir.join(".agnix.toml");
        if candidate.exists() {
            return Some(candidate);
        }
        if dir.join(".git").exists() {
            break;
        }
    }

    // The working directory's config applies only to targets inside it, for a
    // target below a nested repository boundary. Using it for an unrelated tree
    // applied that project's `exclude` patterns there and could silently skip
    // every file.
    if let Ok(cwd) = env::current_dir() {
        let cwd_canonical = cwd.canonicalize().unwrap_or_else(|_| cwd.clone());
        let candidate = cwd.join(".agnix.toml");
        if start.starts_with(&cwd_canonical) && candidate.exists() {
            return Some(candidate);
        }
    }

    None
}

fn resolve_fix_mode(cli: &Cli) -> FixApplyMode {
    if cli.fix_safe {
        FixApplyMode::SafeOnly
    } else if cli.fix_unsafe {
        FixApplyMode::All
    } else {
        // Default for --fix and --dry-run: only apply fixes marked safe.
        FixApplyMode::SafeOnly
    }
}

fn confidence_tier_label(tier: FixConfidenceTier) -> &'static str {
    match tier {
        FixConfidenceTier::High => "HIGH",
        FixConfidenceTier::Medium => "MEDIUM",
        FixConfidenceTier::Low => "LOW",
    }
}

fn github_annotation_level(level: DiagnosticLevel) -> &'static str {
    match level {
        DiagnosticLevel::Error => "error",
        DiagnosticLevel::Warning => "warning",
        DiagnosticLevel::Info => "notice",
    }
}

fn github_escape_message(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn github_escape_property(value: &str) -> String {
    github_escape_message(value)
        .replace(':', "%3A")
        .replace(',', "%2C")
}

fn path_for_github_annotation(path: &Path, base_path: &Path) -> String {
    path.strip_prefix(base_path)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn print_github_annotations(diagnostics: &[Diagnostic], base_path: &Path) {
    for diag in diagnostics {
        let level = github_annotation_level(diag.level);
        let file = github_escape_property(&path_for_github_annotation(&diag.file, base_path));
        let title = github_escape_property(&diag.rule);
        let message = github_escape_message(&diag.message);
        println!(
            "::{level} file={file},line={},col={},endLine={},endColumn={},title={title}::{message}",
            diag.line.max(1),
            diag.column.max(1),
            diag.effective_end_line(),
            diag.effective_end_column()
        );
    }
}

fn render_code_frame(diag: &Diagnostic) -> Option<String> {
    let content = std::fs::read_to_string(&diag.file).ok()?;
    let line_no = diag.line.max(1);
    let source_line = content.lines().nth(line_no - 1)?;
    let line_width = source_line.chars().count().max(1);
    let start_col = diag.column.max(1).min(line_width);
    let mut end_col = if diag.effective_end_line() == line_no {
        diag.effective_end_column()
    } else {
        line_width + 1
    };
    end_col = end_col.clamp(start_col.saturating_add(1), line_width + 1);
    let caret_width = end_col.saturating_sub(start_col).max(1);
    let gutter = format!("{line_no:>4}");
    let indent = " ".repeat(start_col.saturating_sub(1));
    let carets = "^".repeat(caret_width);

    Some(format!(
        "  {gutter} | {source_line}\n       | {indent}{carets}"
    ))
}

fn show_diff(original: &str, fixed: &str) {
    let diff = TextDiff::from_lines(original, fixed);
    for change in diff.iter_all_changes() {
        match change.tag() {
            ChangeTag::Delete => print!("    {} {}", "-".red(), change.to_string().red()),
            ChangeTag::Insert => print!("    {} {}", "+".green(), change.to_string().green()),
            ChangeTag::Equal => {}
        }
    }
}

fn init_command(output: &Path, force: bool) -> anyhow::Result<()> {
    use std::io::Write;

    let default_config = LintConfig::default();
    let toml_content = toml::to_string_pretty(&default_config)?;

    if force {
        std::fs::write(output, toml_content)?;
    } else {
        let mut file = std::fs::File::create_new(output).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                anyhow::anyhow!(
                    "{}",
                    t!(
                        "cli.init_exists",
                        path = output.display().to_string(),
                        flag = "--force"
                    )
                )
            } else {
                error.into()
            }
        })?;
        file.write_all(toml_content.as_bytes())?;
    }

    println!("{} {}", t!("cli.created").green().bold(), output.display());

    Ok(())
}

/// Default schema file path when `--fix` is passed without `--output`.
const DEFAULT_SCHEMA_PATH: &str = "schemas/agnix.json";

fn schema_command(output: Option<&PathBuf>, fix: bool) -> anyhow::Result<()> {
    let schema = generate_schema();
    // `schema_for!` emits a trailing newline-less JSON object. Add a trailing
    // newline so the on-disk file looks like any other text file the user's
    // editor/formatter would produce - avoids spurious diffs.
    let json = format!("{}\n", serde_json::to_string_pretty(&schema)?);

    // Resolve the target path: explicit --output wins, otherwise --fix implies
    // the default path. Without either, we stream to stdout.
    let target: Option<PathBuf> = match (output, fix) {
        (Some(path), _) => Some(path.clone()),
        (None, true) => Some(PathBuf::from(DEFAULT_SCHEMA_PATH)),
        (None, false) => None,
    };

    match target {
        Some(path) => {
            if fix {
                // Conditional overwrite: read the current file, compare. Only
                // write when it differs. Pre-commit's contract ("fail if the
                // tree is dirty after hooks") handles the drift detection for
                // us - we just make sure the write is idempotent-in-effect.
                let current = std::fs::read_to_string(&path).ok();
                if current.as_deref() == Some(json.as_str()) {
                    // Silent on no-op so the hook stays quiet on clean runs.
                    return Ok(());
                }
                // Ensure parent directory exists so a fresh checkout with no
                // `schemas/` folder still succeeds on the first `--fix`.
                if let Some(parent) = path.parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&path, &json)?;
                let action_label = if current.is_some() {
                    t!("cli.schema_updated")
                } else {
                    t!("cli.schema_created")
                };
                println!("{} {}", action_label.green().bold(), path.display());
            } else {
                // Legacy behavior for `agnix schema --output <path>`:
                // always write, print "Schema written to: path".
                std::fs::write(&path, &json)?;
                println!(
                    "{} {}",
                    t!("cli.schema_written").green().bold(),
                    path.display()
                );
            }
        }
        None => {
            // stdout is not newline-terminated twice - println! adds one, and
            // json already ends with \n. Use print! to avoid a double newline.
            print!("{}", json);
        }
    }

    Ok(())
}

/// `agnix tools` dispatch. Loads the user's `.agnix.toml` (if present) for
/// `check`; `detect` doesn't need it (scans PATH independently). Returns
/// a non-zero exit code when `check --strict` finds drift.
fn tools_command(subcmd: &ToolsCommand, cli: &Cli) -> anyhow::Result<()> {
    match subcmd {
        ToolsCommand::Check { strict } => {
            // Prefer the user's explicit --config; otherwise search from cwd.
            let cwd = env::current_dir()?;
            let config_path = resolve_config_path(&cwd, cli.config.as_ref());
            let config = load_config_or_default(config_path.as_ref())?;
            let issues_found = tools::check_command(&config, *strict)?;
            if *strict && issues_found {
                process::exit(1);
            }
        }
        ToolsCommand::Detect { write } => {
            // `detect --write` targets the same config path `check` would read.
            let cwd = env::current_dir()?;
            let config_path = resolve_config_path(&cwd, cli.config.as_ref());
            tools::detect_command(config_path.as_deref(), *write)?;
        }
    }
    Ok(())
}

fn eval_command(
    path: &Path,
    format: EvalOutputFormat,
    filter: Option<&str>,
    verbose: bool,
) -> anyhow::Result<()> {
    let config = LintConfig::default();

    println!("{} {}", t!("cli.evaluating").cyan().bold(), path.display());
    if let Some(f) = filter {
        println!("  {} {}", t!("cli.filter_label").dimmed(), f);
    }
    println!();

    let (results, summary) = evaluate_manifest_file(path, &config, filter)?;

    // Show verbose per-case results if requested
    if verbose {
        println!("{}", t!("cli.per_case_results").cyan().bold());
        println!("{}", "=".repeat(60).dimmed());

        for result in &results {
            let status = if result.passed() {
                t!("cli.pass").green().bold()
            } else {
                t!("cli.fail").red().bold()
            };

            println!("[{}] {}", status, result.case.file.display());

            if let Some(desc) = &result.case.description {
                println!("     {}", desc.dimmed());
            }

            if !result.passed() {
                if !result.false_positives.is_empty() {
                    println!(
                        "     {} {:?}",
                        t!("cli.unexpected_label").yellow(),
                        result.false_positives
                    );
                }
                if !result.false_negatives.is_empty() {
                    println!(
                        "     {} {:?}",
                        t!("cli.missing_label").red(),
                        result.false_negatives
                    );
                }
            }
            println!();
        }

        println!("{}", "=".repeat(60).dimmed());
        println!();
    }

    // Output summary in requested format
    let eval_format: EvalFormat = format.into();
    match eval_format {
        EvalFormat::Json => {
            let json = summary.to_json()?;
            println!("{}", json);
        }
        EvalFormat::Csv => {
            let csv = summary.to_csv();
            println!("{}", csv);
        }
        EvalFormat::Markdown => {
            let md = summary.to_markdown();
            println!("{}", md);
        }
    }

    // Print final status
    println!();
    if summary.cases_failed == 0 {
        println!(
            "{} {}",
            t!("cli.success").green().bold(),
            t!("cli.all_cases_passed", count = summary.cases_run)
        );
    } else {
        println!(
            "{} {}",
            t!("cli.failed").red().bold(),
            t!(
                "cli.cases_failed",
                failed = summary.cases_failed,
                total = summary.cases_run
            )
        );
        process::exit(1);
    }

    Ok(())
}

fn explain_command(rule: &str, format: ExplainOutputFormat) -> anyhow::Result<()> {
    let catalog: serde_json::Value = serde_json::from_str(agnix_rules::rules_json())?;
    let rules = catalog
        .get("rules")
        .and_then(|value| value.as_array())
        .ok_or_else(|| anyhow::anyhow!("rules catalog is missing a rules array"))?;
    let rule_entry = rules
        .iter()
        .find(|entry| {
            entry
                .get("id")
                .and_then(|value| value.as_str())
                .is_some_and(|id| id.eq_ignore_ascii_case(rule))
        })
        .ok_or_else(|| anyhow::anyhow!("unknown rule ID: {rule}"))?;

    if matches!(format, ExplainOutputFormat::Json) {
        println!("{}", serde_json::to_string_pretty(rule_entry)?);
        return Ok(());
    }

    print_rule_explanation(rule_entry);
    Ok(())
}

fn json_string<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(|v| v.as_str())
}

fn nested_json_string<'a>(value: &'a serde_json::Value, path: &[&str]) -> Option<&'a str> {
    let mut cursor = value;
    for key in path {
        cursor = cursor.get(*key)?;
    }
    cursor.as_str()
}

fn print_rule_explanation(rule: &serde_json::Value) {
    let id = json_string(rule, "id").unwrap_or("UNKNOWN");
    let name = json_string(rule, "name").unwrap_or("Unnamed rule");

    println!("{id} - {name}");
    println!(
        "Severity: {}",
        json_string(rule, "severity").unwrap_or("unspecified")
    );
    println!(
        "Category: {}",
        json_string(rule, "category").unwrap_or("unspecified")
    );
    if let Some(status) = json_string(rule, "status") {
        println!("Status: {status}");
    }
    if let Some(normative) = nested_json_string(rule, &["evidence", "normative_level"]) {
        println!("Normative level: {normative}");
    }
    if let Some(tool) = nested_json_string(rule, &["evidence", "applies_to", "tool"]) {
        println!("Applies to: {tool}");
    }
    if let Some(source_type) = nested_json_string(rule, &["evidence", "source_type"]) {
        println!("Source type: {source_type}");
    }
    if let Some(verified_on) = nested_json_string(rule, &["evidence", "verified_on"]) {
        println!("Verified on: {verified_on}");
    }

    if let Some(urls) = rule
        .get("evidence")
        .and_then(|e| e.get("source_urls"))
        .and_then(|urls| urls.as_array())
    {
        println!("Sources:");
        for url in urls.iter().filter_map(|url| url.as_str()) {
            println!("  - {url}");
        }
    }

    if let Some(fix) = rule.get("fix").and_then(|fix| fix.as_object()) {
        let autofix = fix
            .get("autofix")
            .and_then(|value| value.as_bool())
            .map(|value| value.to_string())
            .unwrap_or_else(|| "unspecified".to_string());
        let safety = fix
            .get("fix_safety")
            .and_then(|value| value.as_str())
            .unwrap_or("unspecified");
        println!("Autofix: {autofix} ({safety})");
    }

    if let Some(example) = json_string(rule, "bad_example") {
        println!();
        println!("Bad example:");
        println!("{example}");
    }
    if let Some(example) = json_string(rule, "good_example") {
        println!();
        println!("Good example:");
        println!("{example}");
    }
}

/// Record telemetry event for a validation run (non-blocking, respects opt-in).
fn record_telemetry_event(diagnostics: &[agnix_core::Diagnostic], duration: std::time::Duration) {
    use agnix_core::DiagnosticLevel;

    // Count diagnostics by level
    let mut error_count = 0u32;
    let mut warning_count = 0u32;
    let mut info_count = 0u32;

    // Count rule triggers (privacy-safe: only rule IDs, not paths or messages)
    let mut rule_trigger_counts: HashMap<String, u32> = HashMap::new();

    for diag in diagnostics {
        match diag.level {
            DiagnosticLevel::Error => error_count += 1,
            DiagnosticLevel::Warning => warning_count += 1,
            DiagnosticLevel::Info => info_count += 1,
        }

        // Validate rule ID format before including (defense-in-depth)
        // This prevents any bugs in validators from leaking paths/sensitive data
        if telemetry::is_valid_rule_id(&diag.rule) {
            *rule_trigger_counts.entry(diag.rule.clone()).or_insert(0) += 1;
        }
    }

    // File type counts would require exposing file type info from agnix-core
    // For now, we don't collect file type counts to avoid any path exposure
    let file_type_counts: HashMap<String, u32> = HashMap::new();

    // Record the event (spawns background thread, checks if enabled)
    telemetry::record_validation(
        file_type_counts,
        rule_trigger_counts,
        error_count,
        warning_count,
        info_count,
        duration.as_millis() as u64,
    );
}

fn telemetry_command(action: TelemetryAction) -> anyhow::Result<()> {
    use telemetry::TelemetryConfig;

    match action {
        TelemetryAction::Status => {
            let config = TelemetryConfig::load().unwrap_or_default();
            let effective = config.is_enabled();

            println!("{}", t!("cli.telemetry_status").cyan().bold());
            println!();
            println!(
                "  {} {}",
                t!("cli.telemetry_configured").dimmed(),
                if config.enabled {
                    t!("cli.telemetry_enabled")
                } else {
                    t!("cli.telemetry_disabled")
                }
            );
            println!(
                "  {} {}",
                t!("cli.telemetry_effective").dimmed(),
                if effective {
                    t!("cli.telemetry_enabled")
                } else {
                    t!("cli.telemetry_disabled")
                }
            );

            if config.enabled && !effective {
                println!();
                println!(
                    "  {} {}",
                    t!("cli.note_label").yellow(),
                    t!("cli.telemetry_env_note")
                );
            }

            if let Some(id) = &config.installation_id {
                // Show only first 8 chars for privacy
                let short_id = if id.len() > 8 { &id[..8] } else { id };
                println!(
                    "  {} {}...",
                    t!("cli.telemetry_installation_id").dimmed(),
                    short_id
                );
            }

            if let Some(ts) = &config.consent_timestamp {
                println!("  {} {}", t!("cli.telemetry_consent_given").dimmed(), ts);
            }

            println!();
            println!("{}", t!("cli.telemetry_privacy").cyan().bold());
            println!("{}", t!("cli.telemetry_privacy_1"));
            println!("{}", t!("cli.telemetry_privacy_2"));
            println!("{}", t!("cli.telemetry_privacy_3"));
            println!("{}", t!("cli.telemetry_privacy_4"));
            println!("{}", t!("cli.telemetry_privacy_5"));

            if let Ok(path) = TelemetryConfig::config_path() {
                println!();
                println!(
                    "  {} {}",
                    t!("cli.telemetry_config_file").dimmed(),
                    path.display()
                );
            }
        }

        TelemetryAction::Enable => {
            let mut config = TelemetryConfig::load().unwrap_or_default();

            if config.enabled {
                println!(
                    "{} {}",
                    t!("cli.note_label").cyan(),
                    t!("cli.telemetry_already_enabled")
                );
            } else {
                config.enable()?;
                println!("{} {}", "OK".green().bold(), t!("cli.telemetry_ok_enabled"));
                println!();
                println!("{}", t!("cli.telemetry_thanks"));
                println!();
                println!("{}", t!("cli.telemetry_collect").cyan());
                println!("{}", t!("cli.telemetry_collect_1"));
                println!("{}", t!("cli.telemetry_collect_2"));
                println!("{}", t!("cli.telemetry_collect_3"));
                println!("{}", t!("cli.telemetry_collect_4"));
                println!();
                println!("{}", t!("cli.telemetry_never_collect").cyan());
                println!("{}", t!("cli.telemetry_never_1"));
                println!("{}", t!("cli.telemetry_never_2"));
                println!("{}", t!("cli.telemetry_never_3"));
                println!();
                println!(
                    "{}",
                    t!(
                        "cli.telemetry_disable_hint",
                        cmd = "agnix telemetry disable".bold()
                    )
                );
            }
        }

        TelemetryAction::Disable => {
            let mut config = TelemetryConfig::load().unwrap_or_default();

            if !config.enabled {
                println!(
                    "{} {}",
                    t!("cli.note_label").cyan(),
                    t!("cli.telemetry_already_disabled")
                );
            } else {
                config.disable()?;
                println!(
                    "{} {}",
                    "OK".green().bold(),
                    t!("cli.telemetry_ok_disabled")
                );
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod resolve_fix_mode_tests {
    use super::*;
    use agnix_core::Diagnostic;

    #[test]
    fn fix_safe_selects_safe_only_mode() {
        let cli = Cli::parse_from(["agnix", "--fix-safe"]);
        assert_eq!(resolve_fix_mode(&cli), FixApplyMode::SafeOnly);
    }

    #[test]
    fn fix_unsafe_selects_all_mode() {
        let cli = Cli::parse_from(["agnix", "--fix-unsafe"]);
        assert_eq!(resolve_fix_mode(&cli), FixApplyMode::All);
    }

    #[test]
    fn fix_selects_safe_only_mode() {
        let cli = Cli::parse_from(["agnix", "--fix"]);
        assert_eq!(resolve_fix_mode(&cli), FixApplyMode::SafeOnly);
    }

    #[test]
    fn dry_run_selects_safe_only_mode() {
        let cli = Cli::parse_from(["agnix", "--dry-run"]);
        assert_eq!(resolve_fix_mode(&cli), FixApplyMode::SafeOnly);
    }

    #[test]
    fn dry_run_with_fix_safe_selects_safe_only_mode() {
        let cli = Cli::parse_from(["agnix", "--dry-run", "--fix-safe"]);
        assert_eq!(resolve_fix_mode(&cli), FixApplyMode::SafeOnly);
    }

    #[test]
    fn dry_run_with_fix_unsafe_selects_all_mode() {
        let cli = Cli::parse_from(["agnix", "--dry-run", "--fix-unsafe"]);
        assert_eq!(resolve_fix_mode(&cli), FixApplyMode::All);
    }

    #[test]
    fn render_code_frame_clamps_start_column_to_line_width() {
        let temp = tempfile::TempDir::new().unwrap();
        let file = temp.path().join("short.md");
        std::fs::write(&file, "abc\n").unwrap();
        let diag = Diagnostic::warning(file, 1, 99, "TEST-001", "wide column");

        let frame = render_code_frame(&diag).expect("frame should render");

        assert!(frame.contains("abc"));
        assert!(frame.contains("^"));
    }
}

/// Regression tests for #1368: the workspace root for an explicit path list
/// must not depend on the order the paths are passed in.
#[cfg(test)]
mod resolve_batch_root_tests {
    use super::*;

    #[test]
    fn watch_pass_preserves_workspace_import_root() {
        let temp = tempfile::TempDir::new().unwrap();
        std::fs::create_dir(temp.path().join(".git")).unwrap();
        let commands = temp.path().join(".claude/commands/demo");
        std::fs::create_dir_all(&commands).unwrap();
        let target = temp.path().join("guide.md");
        std::fs::write(&target, "# Guide\n").unwrap();
        std::fs::write(
            commands.join("spec.md"),
            "---\ndescription: wrapper\n---\n\n@guide.md\n",
        )
        .unwrap();
        assert!(
            !run_single_validation(&commands, false, false, TargetArg::Generic, None, false)
                .unwrap()
        );
        std::fs::remove_file(target).unwrap();
        assert!(
            run_single_validation(&commands, false, false, TargetArg::Generic, None, false)
                .unwrap()
        );
    }

    /// `CLAUDE.md` plus a skill file in a subdirectory, the shape pre-commit
    /// produces. Returns the temp dir and the two paths.
    fn batch_fixture(marker: bool) -> (tempfile::TempDir, PathBuf, PathBuf) {
        let temp = tempfile::TempDir::new().unwrap();
        let skill_dir = temp.path().join(".claude/skills/demo");
        std::fs::create_dir_all(&skill_dir).unwrap();
        if marker {
            std::fs::create_dir_all(temp.path().join(".git")).unwrap();
        }

        let claude_md = temp.path().join("CLAUDE.md");
        std::fs::write(&claude_md, "# Project\n\n@docs/guide.md\n").unwrap();
        let skill_md = skill_dir.join("SKILL.md");
        std::fs::write(&skill_md, "---\nname: demo\n---\n\n# Demo\n").unwrap();

        (temp, claude_md, skill_md)
    }

    #[test]
    fn root_is_the_same_in_both_argument_orders() {
        let (temp, claude_md, skill_md) = batch_fixture(true);
        let expected = std::fs::canonicalize(temp.path()).unwrap();

        assert_eq!(
            resolve_batch_root(&[claude_md.clone(), skill_md.clone()]),
            expected
        );
        assert_eq!(resolve_batch_root(&[skill_md, claude_md]), expected);
    }

    #[test]
    fn root_is_order_independent_without_any_marker() {
        let (_temp, claude_md, skill_md) = batch_fixture(false);

        assert_eq!(
            resolve_batch_root(&[claude_md.clone(), skill_md.clone()]),
            resolve_batch_root(&[skill_md, claude_md])
        );
    }

    #[test]
    fn root_walks_up_to_marker_when_every_path_is_in_a_subdirectory() {
        let (temp, _claude_md, skill_md) = batch_fixture(true);
        let expected = std::fs::canonicalize(temp.path()).unwrap();

        assert_eq!(resolve_batch_root(&[skill_md]), expected);
    }

    #[test]
    fn root_without_marker_is_the_common_ancestor() {
        let (temp, claude_md, skill_md) = batch_fixture(false);
        // Only meaningful when nothing above the temp dir carries a marker.
        let temp_root = std::fs::canonicalize(temp.path()).unwrap();
        if find_project_root(&temp_root).is_some() {
            return;
        }

        assert_eq!(resolve_batch_root(&[claude_md, skill_md]), temp_root);
    }

    // Unix-only: the expected values are spelled with `/`, which does not
    // round-trip through `PathBuf::push` on Windows.
    #[cfg(unix)]
    #[test]
    fn common_ancestor_stops_at_the_first_differing_component() {
        assert_eq!(
            common_ancestor(Path::new("/a/b/c"), Path::new("/a/b/d/e")),
            PathBuf::from("/a/b")
        );
        assert_eq!(
            common_ancestor(Path::new("/a/b"), Path::new("/a/b")),
            PathBuf::from("/a/b")
        );
        assert_eq!(
            common_ancestor(Path::new("/a/b"), Path::new("/x/y")),
            PathBuf::from("/")
        );
    }
}
