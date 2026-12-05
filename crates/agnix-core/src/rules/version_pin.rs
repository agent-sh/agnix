//! Comparing a `[tool_versions]` pin with the release that introduced a
//! behavior.
//!
//! A pin is not always a full version. `2.3.0` names one release, `2.3` a
//! release line and `2` a whole major, and some people write `latest`. A check
//! that treats a release as "before the gate" changes what it reports, so it
//! must do that only when every release the pin can name is older. The
//! OpenCode, Codex and Grok validators share this one comparison.

/// Whether every release `pin` can name is older than `gate`
/// (major, minor, patch). A full version is compared directly. A major.minor
/// pin is older when its minor line ended before the gate's: `2.2` is before
/// 2.3.1, but `2.3` is not, because 2.3.1 is a 2.3 release. A bare major is
/// older only when the major is lower. Anything else (`latest`, `2.x`) is
/// not older, so an unreadable pin behaves like no pin.
///
/// `pin` is the version text alone: the caller strips surrounding space and
/// the tool's own prefix (`v`, `rust-v`).
pub(crate) fn pin_before(pin: &str, gate: (u64, u64, u64)) -> bool {
    if let Ok(full) = semver::Version::parse(pin) {
        return full < semver::Version::new(gate.0, gate.1, gate.2);
    }
    let number = |part: &str| part.parse::<u64>().ok();
    match pin.split_once('.') {
        None => number(pin).is_some_and(|major| major < gate.0),
        Some((major, minor)) => number(major)
            .zip(number(minor))
            .is_some_and(|pin| pin < (gate.0, gate.1)),
    }
}

#[cfg(test)]
mod tests {
    use super::pin_before;

    #[test]
    fn a_pin_is_older_only_when_every_release_it_names_is() {
        // (pin, gate, older)
        for (pin, gate, older) in [
            // Codex 0.174.0.
            ("0.173.0", (0, 174, 0), true),
            ("0.174.0", (0, 174, 0), false),
            ("0.174.0-alpha.3", (0, 174, 0), true),
            ("0.173", (0, 174, 0), true),
            ("0.174", (0, 174, 0), false),
            ("0.175", (0, 174, 0), false),
            // `0` can name 0.174.0 and later, so it is not older.
            ("0", (0, 174, 0), false),
            ("1", (0, 174, 0), false),
            ("latest", (0, 174, 0), false),
            ("0.x", (0, 174, 0), false),
            ("", (0, 174, 0), false),
            // Grok 1.0.71 (failClosed) and 2.0.5 (workflows).
            ("1.0.70", (1, 0, 71), true),
            ("1.0.71", (1, 0, 71), false),
            // `1.0` can name 1.0.71 and later.
            ("1.0", (1, 0, 71), false),
            ("0.9", (1, 0, 71), true),
            ("1", (1, 0, 71), false),
            ("0", (1, 0, 71), true),
            ("1.0", (2, 0, 5), true),
            ("1", (2, 0, 5), true),
            ("2.0.4", (2, 0, 5), true),
            // `2.0` can name 2.0.5 and later.
            ("2.0", (2, 0, 5), false),
            ("2", (2, 0, 5), false),
            ("2.1", (2, 0, 5), false),
            ("latest", (2, 0, 5), false),
        ] {
            assert_eq!(pin_before(pin, gate), older, "{pin} before {gate:?}");
        }
    }
}
