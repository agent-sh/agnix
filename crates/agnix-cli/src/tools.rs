//! `agnix tools` subcommand family.
//!
//! - `agnix tools check [--strict]` - compare `[tool_versions]` in `.agnix.toml`
//!   against versions of the corresponding CLIs on PATH. Warn by default,
//!   fail with `--strict`.
//! - `agnix tools detect [--write]` - run `<cli> --version` for each supported
//!   tool found on PATH and print a TOML snippet. With `--write`, merge the
//!   detected versions into `.agnix.toml`'s `[tool_versions]` section.
//!
//! Why this exists: the `[tool_versions]` block in `.agnix.toml` is easy to
//! forget to update when an upstream CLI is bumped (via mise, asdf, brew,
//! npm, cargo, etc.). This command family keeps the pin in sync so future
//! version-aware validators (tracked separately) have trustworthy inputs.
//!
//! Design decisions resolved with @petemounce in #717:
//! - Check mode defaults to warn, `--strict` flag fails (petemounce preferred
//!   fail-by-default; we went with warn-by-default + flag so CI workflows that
//!   don't pin versions don't all break on upgrade - `--strict` in pre-commit
//!   or strict CI gives the fail-by-default experience).
//! - Exact-match only. Range matching would need a decision on range syntax
//!   and how to map `~=0.21` to a validator's version-specific rule set; out
//!   of scope here.
//! - Tool discovery is PATH-based. Mise/asdf shim PATH automatically, so
//!   users of those toolchain managers get it for free without agnix
//!   depending on any specific tool.

use anyhow::{Context, Result};
use colored::Colorize;
use rust_i18n::t;
use std::path::{Path, PathBuf};
use std::process::Command;
use toml_edit::{DocumentMut, Item};

use agnix_core::config::LintConfig;

/// Mapping from agnix's ToolVersions field -> one or more CLI invocations.
///
/// Each entry in `invocations` is tried in order; the first that produces
/// a semver-shaped token wins. Needed because some tools have multiple
/// installation paths (e.g., GitHub Copilot ships as both a standalone
/// `copilot` npm shim and as a `gh copilot` extension).
struct ToolDescriptor {
    /// `ToolVersions` field name as it appears in `.agnix.toml`.
    toml_key: &'static str,
    /// Display name for UI (e.g., "Claude Code").
    display: &'static str,
    /// Ordered list of (binary, args) pairs to try. First hit wins.
    invocations: &'static [(&'static str, &'static [&'static str])],
}

/// Supported tools for `agnix tools check` / `detect`. Deliberately scoped
/// to the fields that exist in `ToolVersions` today (claude_code, codex,
/// cursor, copilot). Expanding `ToolVersions` to cover all 11 validated
/// tools is a separate refactor; this command family follows the config
/// struct rather than leading it.
const DESCRIPTORS: &[ToolDescriptor] = &[
    ToolDescriptor {
        toml_key: "claude_code",
        display: "Claude Code",
        invocations: &[("claude", &["--version"])],
    },
    ToolDescriptor {
        toml_key: "codex",
        display: "Codex CLI",
        invocations: &[("codex", &["--version"])],
    },
    ToolDescriptor {
        toml_key: "cursor",
        display: "Cursor",
        invocations: &[("cursor", &["--version"])],
    },
    ToolDescriptor {
        toml_key: "copilot",
        display: "GitHub Copilot",
        // Try the standalone npm shim first, then fall back to the
        // `gh copilot` extension that many users install via
        // `gh extension install github/gh-copilot`.
        invocations: &[
            ("copilot", &["--version"]),
            ("gh", &["copilot", "--version"]),
        ],
    },
];

/// What the user has pinned in `.agnix.toml`, per tool.
fn config_version_for(config: &LintConfig, key: &str) -> Option<String> {
    let tv = config.tool_versions();
    match key {
        "claude_code" => tv.claude_code.clone(),
        "codex" => tv.codex.clone(),
        "cursor" => tv.cursor.clone(),
        "copilot" => tv.copilot.clone(),
        _ => None,
    }
}

/// Try each `(binary, args)` pair in `invocations` in order. The first
/// one that runs successfully AND produces a semver-shaped token wins.
/// Returns None when every invocation fails (binary not on PATH or
/// command error) or when no output contains a version token.
///
/// Combining stdout and stderr matters for tools like `claude --version`
/// that print to one, and potentially logs to the other.
fn detect_installed(invocations: &[(&'static str, &'static [&'static str])]) -> Option<String> {
    for (binary, args) in invocations {
        let Ok(out) = Command::new(binary).args(*args).output() else {
            continue;
        };
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        if let Some(v) = extract_version(&combined) {
            return Some(v);
        }
    }
    None
}

/// Extract the first SemVer-ish token from arbitrary output.
///
/// Matches `<digits>.<digits>.<digits>` with optional pre-release AND
/// build-metadata suffix per SemVer 2.0.0:
///   version = core [ "-" pre-release ] [ "+" build ]
/// So `1.2.3-alpha+build` captures the full string. Either suffix is
/// optional; both can appear in order.
///
/// Deliberately lenient about the pre-release/build grammar itself
/// (accepting `[0-9A-Za-z.-]+` / `[0-9A-Za-z.+-]+`) - CLIs play fast and
/// loose with these.
fn extract_version(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            // Scan major.
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i >= bytes.len() || bytes[i] != b'.' {
                continue;
            }
            i += 1;
            // Scan minor.
            let minor_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == minor_start || i >= bytes.len() || bytes[i] != b'.' {
                continue;
            }
            i += 1;
            // Scan patch (required for N.N.N match).
            let patch_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == patch_start {
                continue;
            }
            // Pre-release: `-` followed by `[0-9A-Za-z.-]+`. SemVer 2.0.0
            // forbids `+` inside the pre-release identifier (that's where
            // build metadata starts), so stop the pre-release scan at `+`.
            if i < bytes.len() && bytes[i] == b'-' {
                i += 1;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'-')
                {
                    i += 1;
                }
            }
            // Build metadata: `+` followed by `[0-9A-Za-z.-]+`. Can follow
            // pre-release or stand alone (e.g., `1.2.3+build.5`).
            if i < bytes.len() && bytes[i] == b'+' {
                i += 1;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'-')
                {
                    i += 1;
                }
            }
            return Some(s[start..i].to_string());
        }
        i += 1;
    }
    None
}

/// Outcome of comparing one tool's pinned vs. installed version.
#[derive(Debug, PartialEq, Eq)]
enum CheckOutcome {
    /// Both pinned and installed, and they match. No diagnostic.
    Match { version: String },
    /// Pinned value differs from installed. Needs a warning (or error under --strict).
    Drift { pinned: String, installed: String },
    /// Installed but nothing pinned. Informational - detect would offer to fill it in.
    Unpinned { installed: String },
    /// Pinned but CLI is not on PATH. Potential silent drift; warn.
    Missing { pinned: String },
    /// Neither pinned nor installed. Silent.
    Neither,
}

fn classify(pinned: Option<String>, installed: Option<String>) -> CheckOutcome {
    match (pinned, installed) {
        (Some(p), Some(i)) if p == i => CheckOutcome::Match { version: p },
        (Some(p), Some(i)) => CheckOutcome::Drift {
            pinned: p,
            installed: i,
        },
        (None, Some(i)) => CheckOutcome::Unpinned { installed: i },
        (Some(p), None) => CheckOutcome::Missing { pinned: p },
        (None, None) => CheckOutcome::Neither,
    }
}

/// Result of running `check` across every descriptor.
struct CheckReport {
    /// Whether any Drift or Missing was found.
    has_issues: bool,
}

/// Print a report line for one descriptor + outcome. Kept short + aligned
/// so `--strict` mode's failure summary is grep-able.
fn print_check_line(descriptor: &ToolDescriptor, outcome: &CheckOutcome) {
    match outcome {
        CheckOutcome::Match { version } => {
            println!(
                "  {} {} pinned={} installed={}",
                "[ok]".green().bold(),
                descriptor.display,
                version,
                version
            );
        }
        CheckOutcome::Drift { pinned, installed } => {
            println!(
                "  {} {} pinned={} installed={} {}",
                "[drift]".yellow().bold(),
                descriptor.display,
                pinned,
                installed,
                t!("cli.tools_check_drift_hint").dimmed()
            );
        }
        CheckOutcome::Unpinned { installed } => {
            println!(
                "  {} {} installed={} ({})",
                "[unpinned]".dimmed(),
                descriptor.display,
                installed,
                t!("cli.tools_check_unpinned_hint")
            );
        }
        CheckOutcome::Missing { pinned } => {
            println!(
                "  {} {} pinned={} {}",
                "[missing]".yellow().bold(),
                descriptor.display,
                pinned,
                t!("cli.tools_check_missing_hint")
            );
        }
        CheckOutcome::Neither => { /* silent */ }
    }
}

/// Run `check`. Returns Ok(true) if any issues were found (for --strict
/// exit code decision), Ok(false) otherwise. Errors propagate through
/// `?` for unexpected I/O problems.
pub fn check_command(config: &LintConfig, strict: bool) -> Result<bool> {
    println!("{}", t!("cli.tools_check_header").bold());
    let report = run_check(config);

    if report.has_issues {
        let msg = t!("cli.tools_check_issues_found");
        if strict {
            eprintln!("\n{} {}", "[error]".red().bold(), msg);
            return Ok(true);
        } else {
            eprintln!("\n{} {}", "[warn]".yellow().bold(), msg);
            eprintln!("        {}", t!("cli.tools_check_strict_hint").dimmed());
        }
    } else {
        println!(
            "\n{} {}",
            "[ok]".green().bold(),
            t!("cli.tools_check_all_aligned")
        );
    }
    Ok(report.has_issues)
}

fn run_check(config: &LintConfig) -> CheckReport {
    let mut has_issues = false;
    for desc in DESCRIPTORS {
        let pinned = config_version_for(config, desc.toml_key);
        let installed = detect_installed(desc.invocations);
        let outcome = classify(pinned, installed);
        if matches!(
            outcome,
            CheckOutcome::Drift { .. } | CheckOutcome::Missing { .. }
        ) {
            has_issues = true;
        }
        print_check_line(desc, &outcome);
    }
    CheckReport { has_issues }
}

/// Run `detect`. When write=false, prints a TOML snippet users can copy
/// into `.agnix.toml`. When write=true and `config_path` is Some, writes
/// the `[tool_versions]` section back to the config file in place.
pub fn detect_command(config_path: Option<&Path>, write: bool) -> Result<()> {
    println!("{}", t!("cli.tools_detect_header").bold());

    // Scan PATH for each supported tool. Unlike `check`, which needs the
    // user's current config, `detect` only cares about what's installed.
    let mut detected: Vec<(&ToolDescriptor, String)> = Vec::new();
    for desc in DESCRIPTORS {
        match detect_installed(desc.invocations) {
            Some(version) => {
                println!(
                    "  {} {} = {}",
                    "[found]".green().bold(),
                    desc.display,
                    version
                );
                detected.push((desc, version));
            }
            None => {
                println!(
                    "  {} {} {}",
                    "[skip]".dimmed(),
                    desc.display,
                    t!("cli.tools_detect_not_on_path").dimmed()
                );
            }
        }
    }

    if detected.is_empty() {
        println!("\n{}", t!("cli.tools_detect_none_found"));
        return Ok(());
    }

    // Produce the TOML snippet.
    let mut snippet = String::from("[tool_versions]\n");
    for (desc, version) in &detected {
        snippet.push_str(&format!("{} = \"{}\"\n", desc.toml_key, version));
    }

    if write {
        let target = config_path
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".agnix.toml"));
        write_tool_versions(&target, &detected)?;
        println!(
            "\n{} {}",
            t!("cli.tools_detect_wrote").green().bold(),
            target.display()
        );
    } else {
        println!("\n{}", t!("cli.tools_detect_snippet_header").bold());
        println!("{snippet}");
        println!("{}", t!("cli.tools_detect_write_hint").dimmed());
    }

    Ok(())
}

/// Write detected versions into `.agnix.toml`'s `[tool_versions]` section.
///
/// Everything the user wrote stays: comments, blank lines, key order and
/// undetected keys. Only line endings are normalized, to the dominant one.
///
/// A file that does not load today is left alone, with an error that says why.
fn write_tool_versions(path: &Path, detected: &[(&ToolDescriptor, String)]) -> Result<()> {
    let load_error = |error: &dyn std::fmt::Display| {
        anyhow::anyhow!(
            "{}",
            t!(
                "core.config.load_error",
                path = path.display().to_string(),
                error = error.to_string()
            )
        )
    };

    let existing = if path.exists() {
        LintConfig::load(path).map_err(|error| load_error(&error))?;
        std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?
    } else {
        String::new()
    };

    let mut updated =
        apply_tool_versions_section(&existing, detected).map_err(|error| load_error(&error))?;

    if updated == existing {
        // No-op: avoid touching the file (same principle as `agnix schema --fix`).
        return Ok(());
    }

    // Ensure trailing newline for cleanliness.
    if !updated.ends_with('\n') {
        updated.push('\n');
    }

    std::fs::write(path, updated).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

/// Detect the dominant line ending in the content. Returns "\r\n" when
/// more than half of the line breaks are CRLF, "\n" otherwise. Preserves
/// the user's line-ending style on write - Windows developers with CRLF-
/// configured git don't want us rewriting their config to LF.
fn detect_line_ending(content: &str) -> &'static str {
    let crlf = content.matches("\r\n").count();
    let total = content.matches('\n').count();
    if total > 0 && crlf * 2 >= total {
        "\r\n"
    } else {
        "\n"
    }
}

/// Pure string transformation that updates or adds the `[tool_versions]`
/// section. Extracted so it's unit-testable without filesystem I/O.
///
/// An existing section is edited in the form the user chose: a table, an
/// inline table or dotted keys. A detected key keeps its place and its
/// comment. Without a section, a new one goes at the end of the file.
fn apply_tool_versions_section(
    content: &str,
    detected: &[(&ToolDescriptor, String)],
) -> Result<String> {
    let line_ending = detect_line_ending(content);
    let mut document: DocumentMut = content.parse()?;

    let Some(section) = document.get_mut("tool_versions") else {
        let mut out = content.trim_end_matches(&['\r', '\n'][..]).to_string();
        if !out.is_empty() {
            out.push_str(line_ending);
            out.push_str(line_ending);
        }
        out.push_str("[tool_versions]");
        for (desc, version) in detected {
            out.push_str(&format!("{line_ending}{} = \"{version}\"", desc.toml_key));
        }
        out.push_str(line_ending);
        return Ok(out);
    };
    let section = section
        .as_table_like_mut()
        .context("tool_versions must be a table")?;

    let mut changed = false;
    for (desc, version) in detected {
        match section.get_mut(desc.toml_key).and_then(Item::as_value_mut) {
            Some(value) if value.as_str() == Some(version) => {}
            Some(value) => {
                let decor = value.decor().clone();
                *value = version.as_str().into();
                *value.decor_mut() = decor;
                changed = true;
            }
            None => {
                section.insert(desc.toml_key, toml_edit::value(version.as_str()));
                changed = true;
            }
        }
    }
    if !changed {
        return Ok(content.to_string());
    }

    // `toml_edit` ends its own lines with LF and leaves the line breaks inside a
    // multi-line string as they were.
    let mut out = document.to_string();
    if line_ending == "\r\n" {
        out = out.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    // Never hand back a config that no longer loads.
    out.parse::<DocumentMut>()?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_version_plain_semver() {
        assert_eq!(extract_version("2.1.119").as_deref(), Some("2.1.119"));
    }

    #[test]
    fn extract_version_with_prefix() {
        assert_eq!(
            extract_version("Claude Code v2.1.119 (build abc)").as_deref(),
            Some("2.1.119")
        );
    }

    #[test]
    fn extract_version_with_prerelease() {
        assert_eq!(
            extract_version("codex 0.125.0-beta.3").as_deref(),
            Some("0.125.0-beta.3")
        );
    }

    #[test]
    fn extract_version_with_build_metadata() {
        assert_eq!(
            extract_version("cursor 3.2.11+1234").as_deref(),
            Some("3.2.11+1234")
        );
    }

    #[test]
    fn extract_version_ignores_two_segment_versions() {
        // MAJOR.MINOR without patch is not semver; skip it and find the
        // next valid triple.
        assert_eq!(
            extract_version("node v20.11 (claude 2.1.119)").as_deref(),
            Some("2.1.119")
        );
    }

    #[test]
    fn extract_version_returns_none_on_empty() {
        assert_eq!(extract_version("").as_deref(), None);
        assert_eq!(extract_version("no version here").as_deref(), None);
    }

    #[test]
    fn classify_match() {
        let r = classify(Some("1.0.0".into()), Some("1.0.0".into()));
        assert!(matches!(r, CheckOutcome::Match { .. }));
    }

    #[test]
    fn classify_drift() {
        let r = classify(Some("1.0.0".into()), Some("1.0.1".into()));
        assert!(matches!(r, CheckOutcome::Drift { .. }));
    }

    #[test]
    fn classify_unpinned() {
        let r = classify(None, Some("1.0.0".into()));
        assert!(matches!(r, CheckOutcome::Unpinned { .. }));
    }

    #[test]
    fn classify_missing() {
        let r = classify(Some("1.0.0".into()), None);
        assert!(matches!(r, CheckOutcome::Missing { .. }));
    }

    #[test]
    fn classify_neither() {
        let r = classify(None, None);
        assert!(matches!(r, CheckOutcome::Neither));
    }

    #[test]
    fn apply_tool_versions_section_appends_to_empty_file() {
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section("", &detected).unwrap();
        assert!(result.contains("[tool_versions]"));
        assert!(result.contains("claude_code = \"2.1.119\""));
    }

    #[test]
    fn apply_tool_versions_section_appends_to_existing_content() {
        let existing = "[rules]\nxml = true\n";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section(existing, &detected).unwrap();
        assert!(
            result.contains("[rules]\nxml = true"),
            "must preserve existing [rules] section, got: {result}"
        );
        assert!(result.contains("[tool_versions]\nclaude_code = \"2.1.119\""));
    }

    #[test]
    fn apply_tool_versions_section_replaces_existing_keys() {
        let existing = "[tool_versions]\nclaude_code = \"1.0.0\"\ncodex = \"0.1.0\"\n";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section(existing, &detected).unwrap();
        assert!(
            result.contains("claude_code = \"2.1.119\""),
            "claude_code should be updated, got: {result}"
        );
        // codex entry was NOT in `detected`, so it should be preserved.
        assert!(
            result.contains("codex = \"0.1.0\""),
            "codex entry should be preserved, got: {result}"
        );
    }

    #[test]
    fn apply_tool_versions_section_preserves_comments_in_section() {
        let existing = "\
[tool_versions]
# Pinned per team standard
claude_code = \"1.0.0\"
codex = \"0.1.0\"
";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section(existing, &detected).unwrap();
        assert!(
            result.contains("# Pinned per team standard"),
            "comment should survive, got: {result}"
        );
        assert!(result.contains("claude_code = \"2.1.119\""));
        assert!(result.contains("codex = \"0.1.0\""));
    }

    #[test]
    fn apply_tool_versions_section_preserves_trailing_sections() {
        let existing = "\
[tool_versions]
claude_code = \"1.0.0\"

[rules]
xml = true
";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section(existing, &detected).unwrap();
        assert!(result.contains("[rules]\nxml = true"));
        assert!(result.contains("claude_code = \"2.1.119\""));
    }

    #[test]
    fn apply_tool_versions_section_reads_every_key_spelling() {
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        for (existing, expected) in [
            ("claude_code = \"1.0.0\"", "claude_code = \"2.1.119\""),
            ("  claude_code=\"1.0.0\"", "  claude_code=\"2.1.119\""),
            ("\"claude_code\" = '1.0.0'", "\"claude_code\" = \"2.1.119\""),
            (
                "# claude_code = \"0.9.0\"\nclaude_code = \"1.0.0\"",
                "# claude_code = \"0.9.0\"\nclaude_code = \"2.1.119\"",
            ),
        ] {
            let result =
                apply_tool_versions_section(&format!("[tool_versions]\n{existing}\n"), &detected);
            assert_eq!(result.unwrap(), format!("[tool_versions]\n{expected}\n"));
        }
    }

    // A tool that was not pinned yet joins the section in the form it has.
    #[test]
    fn apply_tool_versions_section_adds_a_key_in_the_same_form() {
        let detected: Vec<(&ToolDescriptor, String)> = vec![
            (&DESCRIPTORS[0], "2.1.119".into()),
            (&DESCRIPTORS[1], "0.125.0".into()),
        ];
        for (existing, expected) in [
            (
                "[tool_versions]\nclaude_code = \"1.0.0\"\n\n# Rules we relax\n[rules]\nxml = false\n",
                "[tool_versions]\nclaude_code = \"2.1.119\"\ncodex = \"0.125.0\"\n\n# Rules we relax\n[rules]\nxml = false\n",
            ),
            (
                "tool_versions.claude_code = \"1.0.0\" # held\nseverity = \"Error\"\n",
                "tool_versions.claude_code = \"2.1.119\" # held\ntool_versions.codex = \"0.125.0\"\nseverity = \"Error\"\n",
            ),
        ] {
            let result = apply_tool_versions_section(existing, &detected).unwrap();
            assert_eq!(result, expected);
        }

        let inline = "tool_versions = { claude_code = \"1.0.0\" } # pins\nseverity = \"Error\"\n";
        let result = apply_tool_versions_section(inline, &detected).unwrap();
        let config: LintConfig = toml::from_str(&result).unwrap();
        assert_eq!(
            config.tool_versions().claude_code.as_deref(),
            Some("2.1.119")
        );
        assert_eq!(config.tool_versions().codex.as_deref(), Some("0.125.0"));
        assert!(
            result.starts_with("tool_versions = {") && result.contains("} # pins\nseverity"),
            "still one line with its comment, got: {result}"
        );
    }

    // Review #823 - extract_version was truncating at `+` when both
    // pre-release and build-metadata were present. SemVer 2.0.0 grammar
    // allows "1.2.3-alpha+build"; the extractor must capture the full
    // string.
    #[test]
    fn extract_version_accepts_prerelease_plus_build_metadata() {
        assert_eq!(
            extract_version("1.2.3-alpha+build").as_deref(),
            Some("1.2.3-alpha+build")
        );
        assert_eq!(
            extract_version("release v1.2.3-rc.1+sha.5114f85").as_deref(),
            Some("1.2.3-rc.1+sha.5114f85")
        );
    }

    // Review #823 - a header with an inline comment, spaces around it or
    // inside it is still the section, and `[tools]` is not.
    #[test]
    fn apply_tool_versions_section_finds_the_header_in_every_spelling() {
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        for header in [
            "[tool_versions]",
            "[tool_versions] # pinned per team",
            "  [tool_versions]  ",
            "[ tool_versions ]",
        ] {
            let result = apply_tool_versions_section(
                &format!("{header}\nclaude_code = \"1.0.0\"\n"),
                &detected,
            );
            assert_eq!(
                result.unwrap(),
                format!("{header}\nclaude_code = \"2.1.119\"\n")
            );
        }

        let other = "# [tool_versions]\n[files]\nexclude = [\"a # b\"]\n";
        assert_eq!(
            apply_tool_versions_section(other, &detected).unwrap(),
            format!("{other}\n[tool_versions]\nclaude_code = \"2.1.119\"\n")
        );
    }

    #[test]
    fn apply_tool_versions_section_handles_inline_comment_on_header() {
        // Header line has an inline comment - must still be recognized
        // as the existing section and updated in place (not appended as
        // a duplicate).
        let existing = "\
[tool_versions] # pinned per team
claude_code = \"1.0.0\"
";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section(existing, &detected).unwrap();
        // Only one [tool_versions] - no duplicate appended.
        assert_eq!(
            result.matches("[tool_versions]").count(),
            1,
            "must not append duplicate section, got: {result}"
        );
        assert!(result.contains("claude_code = \"2.1.119\""));
    }

    #[test]
    fn apply_tool_versions_section_stops_at_trailing_section_with_inline_comment() {
        // If the section after [tool_versions] has an inline comment, the
        // parser must still see it as a terminator so the rewrite doesn't
        // eat the following section's keys.
        let existing = "\
[tool_versions]
claude_code = \"1.0.0\"

[rules] # category gate
xml = true
";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section(existing, &detected).unwrap();
        assert!(
            result.contains("[rules] # category gate"),
            "trailing section with inline comment must survive, got: {result}"
        );
        assert!(
            result.contains("xml = true"),
            "keys after the trailing section must survive, got: {result}"
        );
    }

    /// Write a detected Claude Code version over `existing` in a real file.
    fn write_detected(existing: &str) -> (Result<()>, String) {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join(".agnix.toml");
        std::fs::write(&path, existing).unwrap();
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let outcome = write_tool_versions(&path, &detected);
        (outcome, std::fs::read_to_string(&path).unwrap())
    }

    // `tool_versions` can be written as a table, an inline table or dotted
    // keys. All three load, so writing to any of them must leave a file that
    // still loads. Refusing to write is fine, a second table is not.
    #[test]
    fn write_tool_versions_keeps_every_toml_form_loadable() {
        let mut broken = Vec::new();
        for existing in [
            "[tool_versions]\nclaude_code = \"2.1.100\"\n",
            "tool_versions = { claude_code = \"2.1.100\" }\n",
            "tool_versions.claude_code = \"2.1.100\"\n",
        ] {
            toml::from_str::<LintConfig>(existing).expect("the input config loads");
            let (outcome, written) = write_detected(existing);
            match toml::from_str::<LintConfig>(&written) {
                Ok(config) if outcome.is_ok() => assert_eq!(
                    config.tool_versions().claude_code.as_deref(),
                    Some("2.1.119"),
                    "a successful write must record the detected version: {written}"
                ),
                Ok(_) => assert_eq!(written, existing, "a refused write must change nothing"),
                Err(error) => broken.push(format!("{written}{error}")),
            }
        }
        assert!(
            broken.is_empty(),
            "the written config must still load:\n{}",
            broken.join("\n")
        );
    }

    // Comments explain why a version is pinned, so an update must keep them:
    // on the header, on the updated line, and above the section that follows.
    #[test]
    fn write_tool_versions_keeps_comments_where_they_were() {
        let existing = "\
[tool_versions] # keep in step with mise.toml
# team standard
claude_code = \"2.1.100\" # held back: 2.1.101 breaks our hooks

# Rules we relax
[rules]
xml = false
";
        let (outcome, written) = write_detected(existing);
        outcome.expect("the section can be updated");
        assert!(
            written.contains("claude_code = \"2.1.119\"") && written.contains("# team standard"),
            "the version is updated and a comment on its own line stays: {written}"
        );

        let lost: Vec<_> = [
            "[tool_versions] # keep in step with mise.toml",
            "# held back: 2.1.101 breaks our hooks",
            "# Rules we relax\n[rules]",
        ]
        .into_iter()
        .filter(|kept| !written.contains(kept))
        .collect();
        assert!(
            lost.is_empty(),
            "comments lost or moved: {lost:?}, written:\n{written}"
        );
    }

    // Review #823 - line-ending preservation. Windows users with CRLF
    // git config shouldn't have their .agnix.toml normalized to LF on
    // --write.

    #[test]
    fn detect_line_ending_prefers_crlf_when_dominant() {
        let crlf = "a = 1\r\nb = 2\r\n";
        assert_eq!(detect_line_ending(crlf), "\r\n");
    }

    #[test]
    fn detect_line_ending_prefers_lf_when_dominant() {
        let lf = "a = 1\nb = 2\n";
        assert_eq!(detect_line_ending(lf), "\n");
    }

    #[test]
    fn detect_line_ending_defaults_to_lf_on_empty() {
        assert_eq!(detect_line_ending(""), "\n");
        assert_eq!(detect_line_ending("no newline at all"), "\n");
    }

    #[test]
    fn apply_tool_versions_section_preserves_crlf() {
        let existing = "[tool_versions]\r\nclaude_code = \"1.0.0\"\r\n";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        let result = apply_tool_versions_section(existing, &detected).unwrap();
        assert!(
            result.contains("\r\n"),
            "CRLF input must produce CRLF output, got: {result:?}"
        );
        assert!(result.contains("claude_code = \"2.1.119\""));
    }

    #[test]
    fn apply_tool_versions_section_keeps_crlf_on_every_line() {
        let existing = "# team config\r\n[tool_versions] # pins\r\n# held\r\nclaude_code = \"1.0.0\"\r\n\r\n[rules]\r\nxml = true\r\n";
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        assert_eq!(
            apply_tool_versions_section(existing, &detected).unwrap(),
            existing.replace("1.0.0", "2.1.119")
        );
    }

    #[test]
    fn apply_tool_versions_section_keeps_crlf_in_a_multi_line_string() {
        let detected: Vec<(&ToolDescriptor, String)> = vec![(&DESCRIPTORS[0], "2.1.119".into())];
        for quotes in ["'''", "\"\"\""] {
            let existing = format!(
                "[tool_versions]\r\nclaude_code = \"1.0.0\"\r\n\r\n[notes]\r\ntext = {quotes}\r\none\r\ntwo\r\n{quotes}\r\n"
            );
            let result = apply_tool_versions_section(&existing, &detected).unwrap();
            assert_eq!(result, existing.replace("1.0.0", "2.1.119"));
            assert!(result.parse::<DocumentMut>().is_ok());
        }
    }

    #[test]
    fn write_tool_versions_leaves_a_config_that_does_not_load() {
        for broken in [
            "[tool_versions]\nclaude_code = \"1.0.0\"\n[rules\n",
            "tool_versions = \"2.1.100\"\n",
            "severity = \"Loud\"\n",
        ] {
            let (outcome, written) = write_detected(broken);
            let error = outcome
                .expect_err("a broken config is not edited")
                .to_string();
            assert!(error.contains(".agnix.toml"), "names the file: {error}");
            assert_eq!(written, broken);
        }
    }

    #[test]
    fn write_tool_versions_does_not_rewrite_current_pins() {
        let current = "[tool_versions]\r\nclaude_code = \"2.1.119\"\n\n[rules]";
        let (outcome, written) = write_detected(current);
        outcome.unwrap();
        assert_eq!(written, current);
    }
}
