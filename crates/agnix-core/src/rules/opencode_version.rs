//! OpenCode release-line selection shared by the OpenCode validators.
//!
//! OpenCode ships two current lines that read the same files: OpenCode 1
//! (`opencode-ai`, docs at opencode.ai/docs) and OpenCode 2 (`@opencode/cli`,
//! released 2026-09-11, docs at opencode.ai/v2/docs). OpenCode 2 reads V1
//! configuration ("supported V1 and native V2 fields may coexist at the top
//! level") but ignores some V1 fields, while OpenCode 1 does not know the
//! native V2 keys. OpenCode 2 before 2.3.1 also read AGENTS.md only; 2.3.1
//! restored the OpenCode 1 CLAUDE.md fallback. Validators therefore check
//! each file against the lines it targets:
//!
//! - `[tool_versions] opencode` pins one line: 1.x selects V1, 2.x or later V2.
//! - Unpinned, a file that uses native V2 fields (`agents`, `permissions`,
//!   `mcp.servers`, ...) targets V2; every other file targets both lines.
//!
//! Checks that only hold for one line run only when that line is the only
//! one targeted, so documented V1 configuration is never reported because
//! of V2 behavior and the reverse.

use crate::config::LintConfig;

/// An OpenCode release line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenCodeLine {
    V1,
    V2,
}

/// The set of lines an OpenCode file is checked against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OpenCodeLines {
    pub v1: bool,
    pub v2: bool,
}

impl OpenCodeLines {
    pub const BOTH: Self = Self { v1: true, v2: true };
    pub const V1_ONLY: Self = Self {
        v1: true,
        v2: false,
    };
    pub const V2_ONLY: Self = Self {
        v1: false,
        v2: true,
    };

    /// True when the file is checked against OpenCode 2 only.
    pub fn v2_only(self) -> bool {
        self == Self::V2_ONLY
    }

    /// True when the file is checked against OpenCode 1 only.
    pub fn v1_only(self) -> bool {
        self == Self::V1_ONLY
    }
}

/// The line selected by `[tool_versions] opencode`, or `None` when the
/// version is not pinned or has no leading major number.
pub(crate) fn pinned_line(config: &LintConfig) -> Option<OpenCodeLine> {
    let version = config.get_opencode_version()?.trim();
    let major: u64 = version
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .next()?
        .parse()
        .ok()?;
    Some(if major >= 2 {
        OpenCodeLine::V2
    } else {
        OpenCodeLine::V1
    })
}

/// A full pin, or the first patch of a major.minor pin. A major alone
/// selects the current release of that line.
pub(super) fn pinned_version(config: &LintConfig) -> Option<semver::Version> {
    let version = config
        .get_opencode_version()?
        .trim()
        .trim_start_matches(['v', 'V']);
    semver::Version::parse(version).ok().or_else(|| {
        let (_, minor) = version.split_once('.')?;
        if !minor.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        semver::Version::parse(&format!("{version}.0")).ok()
    })
}

/// The pin as written (`2.2`, `2.3.0`), without surrounding space or a
/// leading `v`.
pub(super) fn pinned_text(config: &LintConfig) -> Option<&str> {
    Some(
        config
            .get_opencode_version()?
            .trim()
            .trim_start_matches(['v', 'V']),
    )
}

/// Whether every release the pin can name is older than `gate`
/// (major, minor, patch). A full pin is compared directly. A major.minor pin
/// is older when its minor line ended before the gate's: `2.2` is before
/// 2.3.1, but `2.3` is not, because 2.3.1 is a 2.3 release. A bare major is
/// older only when the major is lower. `false` when the version is not
/// pinned or cannot be read. Checks that report more for an older release
/// use this, so an ambiguous pin never selects the older behavior.
pub(super) fn pinned_before(config: &LintConfig, gate: (u64, u64, u64)) -> bool {
    let Some(version) = pinned_text(config) else {
        return false;
    };
    if let Ok(full) = semver::Version::parse(version) {
        return full < semver::Version::new(gate.0, gate.1, gate.2);
    }
    let number = |part: &str| part.parse::<u64>().ok();
    match version.split_once('.') {
        None => number(version).is_some_and(|major| major < gate.0),
        Some((major, minor)) => number(major)
            .zip(number(minor))
            .is_some_and(|pin| pin < (gate.0, gate.1)),
    }
}

/// The lines a file is checked against, given whether it uses native V2
/// fields. A pinned version always wins.
pub(crate) fn lines_for(config: &LintConfig, v2_markers: bool) -> OpenCodeLines {
    match pinned_line(config) {
        Some(OpenCodeLine::V1) => OpenCodeLines::V1_ONLY,
        Some(OpenCodeLine::V2) => OpenCodeLines::V2_ONLY,
        None if v2_markers => OpenCodeLines::V2_ONLY,
        None => OpenCodeLines::BOTH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ToolVersions;

    fn config_with(version: Option<&str>) -> LintConfig {
        LintConfig::builder()
            .tool_versions(ToolVersions {
                opencode: version.map(str::to_string),
                ..ToolVersions::default()
            })
            .build()
            .unwrap()
    }

    #[test]
    fn pinned_version_selects_line() {
        for (version, line) in [
            ("1.19.3", Some(OpenCodeLine::V1)),
            ("v1.0.0", Some(OpenCodeLine::V1)),
            ("2.0.32", Some(OpenCodeLine::V2)),
            ("2", Some(OpenCodeLine::V2)),
            ("3.1.0-beta.1", Some(OpenCodeLine::V2)),
            ("latest", None),
        ] {
            assert_eq!(pinned_line(&config_with(Some(version))), line, "{version}");
        }
        assert_eq!(pinned_line(&config_with(None)), None);
    }

    #[test]
    fn pinned_before_needs_every_named_release_to_be_older() {
        let gate = (2, 3, 1);
        for (version, before) in [
            // Full versions compare directly.
            ("2.3.0", true),
            (" v2.2.7 ", true),
            ("2.3.1-beta.1", true),
            ("1.19.6", true),
            ("2.3.1", false),
            ("2.4.5", false),
            // A major.minor line is older only when it ended before the gate.
            ("2.0", true),
            ("2.2", true),
            ("1.19", true),
            ("2.3", false),
            ("2.4", false),
            // A bare major is older only when the major is lower.
            ("1", true),
            ("2", false),
            ("3", false),
            ("latest", false),
            ("2.x", false),
            ("2.2.x", false),
        ] {
            assert_eq!(
                pinned_before(&config_with(Some(version)), gate),
                before,
                "{version}"
            );
        }
        assert!(!pinned_before(&config_with(None), gate));
        // The gate's own minor line is never older, also for a .0 gate.
        assert!(!pinned_before(&config_with(Some("2.4")), (2, 4, 0)));
        assert!(pinned_before(&config_with(Some("2.3")), (2, 4, 0)));
        assert_eq!(pinned_text(&config_with(Some(" v2.2 "))), Some("2.2"));
        assert_eq!(pinned_text(&config_with(None)), None);
        // A major.minor pin still selects its first patch for the other gates.
        assert_eq!(
            pinned_version(&config_with(Some("2.3"))),
            Some(semver::Version::new(2, 3, 0))
        );
    }

    #[test]
    fn markers_select_lines_when_unpinned() {
        let config = config_with(None);
        assert_eq!(lines_for(&config, true), OpenCodeLines::V2_ONLY);
        assert_eq!(lines_for(&config, false), OpenCodeLines::BOTH);
    }

    #[test]
    fn pin_overrides_markers() {
        assert_eq!(
            lines_for(&config_with(Some("1.19.3")), true),
            OpenCodeLines::V1_ONLY
        );
        assert_eq!(
            lines_for(&config_with(Some("2.0.0")), false),
            OpenCodeLines::V2_ONLY
        );
        assert!(OpenCodeLines::V2_ONLY.v2_only());
        assert!(OpenCodeLines::V1_ONLY.v1_only());
        assert!(!OpenCodeLines::BOTH.v2_only());
    }
}
