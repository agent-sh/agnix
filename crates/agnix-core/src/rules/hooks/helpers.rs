use crate::config::PerFileLintConfig;
use crate::diagnostics::{Diagnostic, Fix};
use crate::rules::claude_json_spans::{JsonLocator, Seg};
use crate::rules::find_closest_value;
use crate::schemas::hooks::HooksSchema;
use regex::Regex;
use rust_i18n::t;
use std::path::Path;
use std::sync::OnceLock;

struct DangerousPattern {
    regex: Regex,
    pattern: &'static str,
    reason: &'static str,
}

static DANGEROUS_PATTERNS: OnceLock<Vec<DangerousPattern>> = OnceLock::new();

fn dangerous_patterns() -> &'static Vec<DangerousPattern> {
    DANGEROUS_PATTERNS.get_or_init(|| {
        let patterns: &[(&str, &str)] = &[
            (
                r"(?i)rm\s+-rf\s+/",
                "Recursive delete from root is extremely dangerous",
            ),
            (
                r"(?i)rm\s+-rf\s+\*",
                "Recursive delete with wildcard could delete unintended files",
            ),
            (
                r"(?i)rm\s+-rf\s+\.\.",
                "Recursive delete of parent directories is dangerous",
            ),
            (
                r"(?i)git\s+reset\s+--hard",
                "Hard reset discards uncommitted changes permanently",
            ),
            (
                r"(?i)git\s+clean\s+-fd",
                "Git clean -fd removes untracked files permanently",
            ),
            (
                r"(?i)git\s+push\s+.*--force",
                "Force push can overwrite remote history",
            ),
            (r"(?i)drop\s+database", "Dropping database is irreversible"),
            (r"(?i)drop\s+table", "Dropping table is irreversible"),
            (r"(?i)truncate\s+table", "Truncating table deletes all data"),
            (
                r"(?i)curl\s+.*\|\s*sh",
                "Piping curl to shell is a security risk",
            ),
            (
                r"(?i)curl\s+.*\|\s*bash",
                "Piping curl to bash is a security risk",
            ),
            (
                r"(?i)wget\s+.*\|\s*sh",
                "Piping wget to shell is a security risk",
            ),
            (r"(?i)chmod\s+777", "chmod 777 gives everyone full access"),
            (
                r"(?i)>\s*/dev/sd[a-z]",
                "Writing directly to block devices can destroy data",
            ),
            (r"(?i)mkfs\.", "Formatting filesystem destroys all data"),
            (r"(?i)dd\s+if=.*of=/dev/", "dd to device can destroy data"),
        ];
        patterns
            .iter()
            .map(|&(pattern, reason)| {
                let regex = Regex::new(pattern).unwrap_or_else(|e| {
                    panic!("BUG: invalid dangerous pattern regex '{}': {}", pattern, e)
                });
                DangerousPattern {
                    regex,
                    pattern,
                    reason,
                }
            })
            .collect()
    })
}

/// CC-HK-005: Missing type field
#[allow(dead_code)]
pub(super) fn validate_cc_hk_005_missing_type_field(
    raw_value: &serde_json::Value,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if let Some(hooks_obj) = raw_value.get("hooks").and_then(|h| h.as_object()) {
        for (event, matchers) in hooks_obj {
            if let Some(matchers_arr) = matchers.as_array() {
                for (matcher_idx, matcher) in matchers_arr.iter().enumerate() {
                    if let Some(hooks_arr) = matcher.get("hooks").and_then(|h| h.as_array()) {
                        for (hook_idx, hook) in hooks_arr.iter().enumerate() {
                            if hook.get("type").is_none() {
                                let hook_location =
                                    format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                                diagnostics.push(
                                    Diagnostic::error(
                                        path.to_path_buf(),
                                        1,
                                        0,
                                        "CC-HK-005",
                                        t!(
                                            "rules.cc_hk_005.message",
                                            location = hook_location.as_str()
                                        ),
                                    )
                                    .with_suggestion(t!("rules.cc_hk_005.suggestion")),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// CC-HK-011: Invalid timeout value
#[allow(dead_code)]
pub(super) fn validate_cc_hk_011_invalid_timeout_values(
    raw_value: &serde_json::Value,
    path: &Path,
    content: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if let Some(hooks_obj) = raw_value.get("hooks").and_then(|h| h.as_object()) {
        for (event, matchers) in hooks_obj {
            if let Some(matchers_arr) = matchers.as_array() {
                for (matcher_idx, matcher) in matchers_arr.iter().enumerate() {
                    if let Some(hooks_arr) = matcher.get("hooks").and_then(|h| h.as_array()) {
                        for (hook_idx, hook) in hooks_arr.iter().enumerate() {
                            if let Some(timeout_val) = hook.get("timeout") {
                                let is_invalid = match timeout_val {
                                    serde_json::Value::Number(n) => {
                                        // A valid timeout must be a positive integer.
                                        // as_u64() returns Some only for non-negative integer
                                        // JSON numbers within the u64 range; it returns None
                                        // for negatives, any floats (including 30.0), or
                                        // out-of-range values.
                                        if let Some(val) = n.as_u64() {
                                            val == 0 // Zero is invalid
                                        } else {
                                            true // Negative, float, or out of range
                                        }
                                    }
                                    _ => true, // String, bool, null, object, array are invalid
                                };
                                if is_invalid {
                                    let hook_location = format!(
                                        "hooks.{}[{}].hooks[{}]",
                                        event, matcher_idx, hook_idx
                                    );
                                    let mut diagnostic = Diagnostic::error(
                                        path.to_path_buf(),
                                        1,
                                        0,
                                        "CC-HK-011",
                                        t!(
                                            "rules.cc_hk_011.message",
                                            location = hook_location.as_str()
                                        ),
                                    )
                                    .with_suggestion(t!("rules.cc_hk_011.suggestion"));

                                    // Unsafe auto-fix: replace invalid timeout with conservative default 30s.
                                    // Emit only when the exact key/value pair is uniquely located.
                                    if let Ok(serialized) = serde_json::to_string(timeout_val) {
                                        if let Some((start, end)) = find_unique_json_key_value_span(
                                            content,
                                            "timeout",
                                            &serialized,
                                        ) {
                                            diagnostic = diagnostic.with_fix(Fix::replace(
                                                start,
                                                end,
                                                "30",
                                                "Set timeout to 30 seconds",
                                                false,
                                            ));
                                        }
                                    }

                                    diagnostics.push(diagnostic);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Deprecated event names and their recommended replacements.
/// Each entry is `(deprecated_name, replacement_name)`.
// `fork` covers `--fork-session` with `--resume`/`--continue`, the `/fork`
// background copy, and `/branch`. Before Claude Code v2.1.214 a forked session
// reported `resume` instead, so both remain valid.
const SESSION_START_MATCHERS: &[&str] = &["startup", "resume", "clear", "compact", "fork"];
const SETUP_MATCHERS: &[&str] = &["init", "maintenance"];
const SESSION_END_MATCHERS: &[&str] = &["clear", "resume", "logout", "prompt_input_exit", "other"];
const LEGACY_SESSION_END_MATCHERS: &[&str] = &[
    "clear",
    "resume",
    "logout",
    "prompt_input_exit",
    "bypass_permissions_disabled",
    "other",
];
const NOTIFICATION_MATCHERS: &[&str] = &[
    "permission_prompt",
    "idle_prompt",
    "auth_success",
    // "Fires in place of `auth_success`" when the new credentials can't be
    // saved; "The `auth_storage_failure` type requires v2.1.288 or later."
    "auth_storage_failure",
    "elicitation_dialog",
    "elicitation_url_dialog",
    "elicitation_complete",
    "elicitation_response",
    "agent_needs_input",
    "agent_completed",
    "quota_auto_resume_fired",
    "quota_auto_resume_stale",
    "quota_auto_resume_disabled",
    // Hooks reference, Notification matcher values (reviewed 2026-12-06).
    "plugin_notification",
];
/// The Notification values an explicitly pinned older release knows: "The
/// `quota_auto_resume_fired`, `quota_auto_resume_stale`, and
/// `quota_auto_resume_disabled` types require Claude Code v2.1.234 or later.
/// The `auth_storage_failure` type requires v2.1.288 or later."
const NOTIFICATION_MATCHERS_BEFORE_2_1_288: &[&str] = &[
    "permission_prompt",
    "idle_prompt",
    "auth_success",
    "elicitation_dialog",
    "elicitation_url_dialog",
    "elicitation_complete",
    "elicitation_response",
    "agent_needs_input",
    "agent_completed",
    "quota_auto_resume_fired",
    "quota_auto_resume_stale",
    "quota_auto_resume_disabled",
    "plugin_notification",
];
const NOTIFICATION_MATCHERS_BEFORE_2_1_234: &[&str] = &[
    "permission_prompt",
    "idle_prompt",
    "auth_success",
    "elicitation_dialog",
    "elicitation_url_dialog",
    "elicitation_complete",
    "elicitation_response",
    "agent_needs_input",
    "agent_completed",
    "plugin_notification",
];
const COMPACT_MATCHERS: &[&str] = &["manual", "auto"];
const CONFIG_CHANGE_MATCHERS: &[&str] = &[
    "user_settings",
    "project_settings",
    "local_settings",
    "policy_settings",
    "skills",
];
const DIRECTORY_ADDED_MATCHERS: &[&str] = &["slash_command", "register_repo_root"];
// The values Claude Code can put in the StopFailure `error` field.
//
// `overloaded` is not one of them, although the hooks reference listed it
// until November 2026, the `/hooks` menu still does, and the declared type
// of the field (`SDKAssistantMessageError`, shared with retry events) has it.
// The reference now says "For an HTTP `529` overloaded response, the value
// is `server_error`". The shipped program was traced in three builds on
// 2026-12-06 (2.1.78, where the event arrived, 2.1.250 and 2.1.337): the
// field is copied from the failed assistant message. In 2.1.250 and 2.1.337
// every such message comes from one creator function, and every call of it
// passes a string literal other than `overloaded`, or nothing; the
// classifier that returns `overloaded` for a 529 feeds retry events only.
// In 2.1.78 the quoted string occurs only for fast mode. Eleven builds in
// between were searched only for the assignment `error:"overloaded"`,
// without a match. So the matcher is reported; the record is in
// `knowledge-base/rules.json` (`binary_probes` of CC-HK-025).
//
// `verification_required` is not on the hooks reference. The 2.1.337
// build assigns it and lists it in the `/hooks` menu, and the type of
// `StopFailureHookInput.error` in `mods/types/claude-code.d.ts` at v2.1.337
// has it, so it is accepted.
const STOP_FAILURE_MATCHERS: &[&str] = &[
    "rate_limit",
    "authentication_failed",
    "oauth_org_not_allowed",
    "account_on_hold",
    "verification_required",
    "billing_error",
    "invalid_request",
    "model_not_found",
    "server_error",
    "max_output_tokens",
    "cloud_credential_error",
    "unknown",
];
/// `Interrupt` matcher values. The hooks reference has no `Interrupt`
/// section yet, so neither part comes from it:
/// - The matcher field is `source`. That is read from the v2.1.336 and
///   v2.1.337 binaries, whose matcher switch has
///   `case"SessionStart":case"Interrupt":return e.source`.
/// - The value set is the type of `source` in `InterruptHookInput`
///   (`mods/types/claude-code.d.ts`): `'user' | 'session' | 'system'`, "Who
///   stopped the turn" - a person, another session's Claude, or a
///   PermissionRequest hook, a plugin, a permission check, or an app or
///   service acting by itself.
///
/// The declarations do not date the event: the type is already in the file
/// at tag v2.1.334 (and absent at v2.1.333). The 2.1.335 floor rests on the
/// v2.1.335 release note and the binaries (see `HooksSchema::EVENTS_SINCE`).
const INTERRUPT_MATCHERS: &[&str] = &["user", "session", "system"];
const INSTRUCTIONS_LOADED_MATCHERS: &[&str] = &[
    "session_start",
    "nested_traversal",
    "path_glob_match",
    "include",
    "compact",
];

fn known_matcher_values(
    event: &str,
    claude_code_version: Option<&str>,
) -> Option<&'static [&'static str]> {
    match event {
        "SessionStart" => Some(SESSION_START_MATCHERS),
        "Setup" => Some(SETUP_MATCHERS),
        "SessionEnd" => {
            // Removed in v2.1.234. Retain the old value for explicitly pinned
            // older releases, and don't infer removal from an unparseable pin.
            let legacy = claude_code_version.is_some_and(|version| {
                semver::Version::parse(version.trim_start_matches('v'))
                    .map(|version| version < semver::Version::new(2, 1, 234))
                    .unwrap_or(true)
            });
            Some(if legacy {
                LEGACY_SESSION_END_MATCHERS
            } else {
                SESSION_END_MATCHERS
            })
        }
        "Notification" => {
            // A value newer than an explicitly pinned release never fires
            // there. A release line (`2.1`) or an unreadable pin behaves like
            // no pin.
            let before = |patch: u64| {
                claude_code_version.is_some_and(|version| {
                    crate::rules::version_pin::pin_before(
                        version.trim().trim_start_matches('v'),
                        (2, 1, patch),
                    )
                })
            };
            Some(if before(234) {
                NOTIFICATION_MATCHERS_BEFORE_2_1_234
            } else if before(288) {
                NOTIFICATION_MATCHERS_BEFORE_2_1_288
            } else {
                NOTIFICATION_MATCHERS
            })
        }
        "PreCompact" | "PostCompact" => Some(COMPACT_MATCHERS),
        "ConfigChange" => Some(CONFIG_CHANGE_MATCHERS),
        "DirectoryAdded" => Some(DIRECTORY_ADDED_MATCHERS),
        "StopFailure" => Some(STOP_FAILURE_MATCHERS),
        "Interrupt" => Some(INTERRUPT_MATCHERS),
        "InstructionsLoaded" => Some(INSTRUCTIONS_LOADED_MATCHERS),
        _ => None,
    }
}

/// The CC-HK-025 diagnostic for a matcher that names a value the event never
/// has. A StopFailure matcher with `overloaded` gets its own text: the value
/// was documented, so the user needs to know what to match instead.
fn unknown_matcher_value_diagnostics(
    path: &Path,
    event: &str,
    matcher_val: &str,
    location: &str,
    valid_values: &[&str],
) -> Vec<Diagnostic> {
    if event == "StopFailure"
        && matcher_val
            .split('|')
            .any(|value| value.trim() == "overloaded")
    {
        let mut found = vec![
            Diagnostic::warning(
                path.to_path_buf(),
                1,
                0,
                "CC-HK-025",
                t!("rules.cc_hk_025.overloaded_message", location = location),
            )
            .with_suggestion(t!("rules.cc_hk_025.overloaded_suggestion")),
        ];
        // Another unknown value beside `overloaded` is named too.
        let others: Vec<&str> = matcher_val
            .split('|')
            .map(str::trim)
            .filter(|value| {
                !value.is_empty() && *value != "overloaded" && !valid_values.contains(value)
            })
            .collect();
        if !others.is_empty() {
            found.push(unknown_matcher_value_diagnostic(
                path,
                event,
                &others.join("|"),
                location,
                valid_values,
            ));
        }
        return found;
    }
    vec![unknown_matcher_value_diagnostic(
        path,
        event,
        matcher_val,
        location,
        valid_values,
    )]
}

fn unknown_matcher_value_diagnostic(
    path: &Path,
    event: &str,
    matcher_val: &str,
    location: &str,
    valid_values: &[&str],
) -> Diagnostic {
    Diagnostic::warning(
        path.to_path_buf(),
        1,
        0,
        "CC-HK-025",
        format!(
            "Matcher '{}' at {} is not a known value for event '{}'; expected one of: {}",
            matcher_val,
            location,
            event,
            valid_values.join(", ")
        ),
    )
    .with_suggestion(format!(
        "Use one of the known matcher values for '{}': {}.",
        event,
        valid_values.join(", ")
    ))
}

/// Check only the exact-string/list matcher path documented by Claude Code.
/// Other characters select JavaScript RegExp semantics; Rust's regex engine
/// cannot faithfully validate that path, so leave it to the runtime.
fn has_unknown_exact_matcher(event: &str, matcher: &str, valid_values: &[&str]) -> bool {
    if matcher.is_empty() || matcher == "*" {
        return false;
    }
    let narrow = matches!(event, "FileChanged" | "StopFailure");
    let exact = matcher.chars().all(|c| {
        c.is_ascii_alphanumeric()
            || matches!(c, '_' | '|')
            || (!narrow && matches!(c, '-' | ' ' | ','))
    });
    if !exact {
        return false;
    }
    matcher
        .split(|c| c == '|' || (!narrow && c == ','))
        .map(str::trim)
        .any(|value| !valid_values.contains(&value))
}

/// The Claude Code release that introduced `event`, as `2.<minor>.<patch>`,
/// for the events listed in [`HooksSchema::EVENTS_SINCE`].
fn event_since(event: &str) -> Option<String> {
    HooksSchema::EVENTS_SINCE
        .iter()
        .find(|(name, _, _)| *name == event)
        .map(|(_, minor, patch)| format!("2.{minor}.{patch}"))
}

/// The pinned Claude Code release when it predates `event`, which that
/// release then never runs.
pub(super) fn event_after_pin(config: &PerFileLintConfig<'_>, event: &str) -> Option<String> {
    HooksSchema::EVENTS_SINCE
        .iter()
        .find(|(name, _, _)| *name == event)
        .and_then(|(_, minor, patch)| super::extra::version_below(config, *minor, *patch))
}

/// Whether the pinned release knows `event`. An unpinned run takes the
/// latest release.
pub(crate) fn event_known_to_pin(config: &PerFileLintConfig<'_>, event: &str) -> bool {
    HooksSchema::VALID_EVENTS.contains(&event) && event_after_pin(config, event).is_none()
}

pub(crate) fn valid_events_for_pin(config: &PerFileLintConfig<'_>) -> Vec<&'static str> {
    HooksSchema::VALID_EVENTS
        .iter()
        .copied()
        .filter(|event| event_after_pin(config, event).is_none())
        .collect()
}

/// CC-HK-001: Invalid event name with auto-fix support. `all_events` are
/// the keys of the event map `event` is in.
pub(super) fn validate_cc_hk_001_event_name(
    event: &str,
    all_events: &[&str],
    path: &Path,
    content: &str,
    locator: &JsonLocator<'_>,
    config: &PerFileLintConfig<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    if HooksSchema::VALID_EVENTS.contains(&event) {
        // An event the pinned release predates never runs there.
        if let Some(version) = event_after_pin(config, event) {
            let since = event_since(event).unwrap_or_default();
            // The start dialog is documented for `PreSkillShellCommand` only
            // ("on 2.1.331 and older, a settings file naming it opens a dialog
            // at start"). For the other gated events the message keeps to
            // what holds on every older release: the event does not exist
            // there, so its hooks never run.
            let message = if event == "PreSkillShellCommand" {
                t!(
                    "rules.cc_hk_001.version_event",
                    event = event,
                    version = version.as_str()
                )
            } else {
                t!(
                    "rules.cc_hk_001.version_event_unknown",
                    event = event,
                    version = version.as_str(),
                    since = since.as_str()
                )
            };
            diagnostics.push(
                Diagnostic::error(path.to_path_buf(), 1, 0, "CC-HK-001", message).with_suggestion(
                    t!(
                        "rules.cc_hk_001.version_event_suggestion",
                        since = since.as_str()
                    )
                    .to_string(),
                ),
            );
            return false;
        }
        return true;
    }

    let valid_events = valid_events_for_pin(config);
    let closest = find_closest_event(event, &valid_events);
    let mut diagnostic = Diagnostic::error(
        path.to_path_buf(),
        1,
        0,
        "CC-HK-001",
        t!(
            "rules.cc_hk_001.message",
            event = event,
            valid = format!("{valid_events:?}")
        ),
    )
    .with_suggestion(closest.suggestion);

    // No rename onto an event that is already a key, and none when two
    // unknown events lead to the same name: the map would hold that key
    // twice, and a JSON reader keeps one of the two hook lists.
    if let Some(corrected) = closest.corrected_event.as_deref()
        && !all_events.contains(&corrected)
        && all_events
            .iter()
            .filter(|other| {
                !HooksSchema::VALID_EVENTS.contains(*other)
                    && find_closest_event(other, &valid_events)
                        .corrected_event
                        .as_deref()
                        == Some(corrected)
            })
            .count()
            == 1
        && let Some((start, end)) = event_key_span(content, locator, event)
    {
        let replacement = format!("\"{}\"", corrected);
        let description = t!("rules.cc_hk_001.fix", old = event, new = corrected);
        // Case-only fixes are safe (high confidence)
        let fix = Fix::replace(start, end, replacement, description, closest.is_case_fix);
        diagnostic = diagnostic.with_fix(fix);
    }

    diagnostics.push(diagnostic);
    false
}

/// CC-HK-003: Matcher hint for tool events.
/// Omitting matcher is valid and means "match all tools".
pub(super) fn validate_cc_hk_003_matcher_hint(
    event: &str,
    matcher: &Option<String>,
    matcher_idx: usize,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if HooksSchema::is_tool_event(event) && matcher.is_none() {
        let hook_location = format!("hooks.{}[{}]", event, matcher_idx);
        diagnostics.push(
            Diagnostic::info(
                path.to_path_buf(),
                1,
                0,
                "CC-HK-003",
                t!(
                    "rules.cc_hk_003.message",
                    event = event,
                    location = hook_location.as_str()
                ),
            )
            .with_suggestion(t!("rules.cc_hk_003.suggestion")),
        );
    }
}

pub(super) fn check_dangerous_patterns(command: &str) -> Option<(&'static str, &'static str)> {
    for dp in dangerous_patterns() {
        if dp.regex.is_match(command) {
            return Some((dp.pattern, dp.reason));
        }
    }
    None
}

/// A single shell word from a `command` string, with the quoting metadata
/// needed to tell a spaced-but-quoted path from a nested shell fragment.
struct ShellWord {
    /// Text with quotes removed and backslash escapes applied.
    text: String,
    /// Whether any part of the word was inside quotes or backslash-escaped.
    /// A word only reaches us intact across a space if it was protected, so
    /// this is what distinguishes `"/My App/x.js"` from an accidental split.
    protected: bool,
    /// An unquoted shell operator separates executable command segments.
    operator: bool,
}

/// Split a command string into shell words, honoring double quotes, single
/// quotes, and backslash escapes.
///
/// This is deliberately not a full POSIX shell parser - it resolves exactly
/// the quoting forms that determine where a script path begins and ends.
/// Unquoted operators are separate words even without surrounding spaces.
/// Quoted and escaped operators remain part of their argument.
fn shell_words(command: &str) -> Vec<ShellWord> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut protected = false;
    let mut started = false;
    let mut chars = command.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                // Outside quotes a backslash escapes whitespace and quote
                // characters. It is kept literal before anything else so that
                // Windows paths (`C:\tools\hook.py`) survive intact.
                match chars.peek() {
                    Some(&next)
                        if next.is_whitespace() || matches!(next, '"' | '\'' | '&' | '|' | ';') =>
                    {
                        chars.next();
                        current.push(next);
                        protected = true;
                    }
                    _ => current.push('\\'),
                }
                started = true;
            }
            '"' | '\'' => {
                let quote = c;
                started = true;
                protected = true;
                // Inside single quotes a backslash is always literal. Inside
                // double quotes POSIX only lets it escape `$`, backtick, `"`
                // and itself - every other backslash stays literal, which is
                // what keeps `"C:\Program Files\hook.py"` intact.
                while let Some(q) = chars.next() {
                    if q == quote {
                        break;
                    }
                    if q == '\\' && quote == '"' {
                        match chars.peek() {
                            Some(&next @ ('$' | '`' | '"' | '\\')) => {
                                chars.next();
                                current.push(next);
                            }
                            _ => current.push('\\'),
                        }
                    } else {
                        current.push(q);
                    }
                }
            }
            '&' | '|' | ';' => {
                if started {
                    words.push(ShellWord {
                        text: std::mem::take(&mut current),
                        protected,
                        operator: false,
                    });
                    protected = false;
                    started = false;
                }
                let mut operator = c.to_string();
                if matches!(c, '&' | '|') && chars.peek() == Some(&c) {
                    chars.next();
                    operator.push(c);
                }
                words.push(ShellWord {
                    text: operator,
                    protected: false,
                    operator: true,
                });
            }
            c if c.is_whitespace() => {
                if started {
                    words.push(ShellWord {
                        text: std::mem::take(&mut current),
                        protected,
                        operator: false,
                    });
                    protected = false;
                    started = false;
                }
            }
            c => {
                current.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(ShellWord {
            text: current,
            protected,
            operator: false,
        });
    }
    words
}

/// Whether a word ends in one of the script extensions CC-HK-008 checks.
fn has_script_extension(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    [".sh", ".bash", ".py", ".js", ".ts"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

/// Reject regex and glob fragments that happen to end in a script extension
/// (e.g. `\.py$`, `*.js`, `[^/]*.sh`), plus URLs.
fn is_script_path_candidate(path: &str) -> bool {
    if path.contains("://") || path.starts_with("http") {
        return false;
    }
    !(path.starts_with('\\')
        || path.starts_with('[')
        || path.starts_with('*')
        || path.starts_with('(')
        || path.contains("]*"))
}

fn interpreter_name(command: &str) -> String {
    let name = command.rsplit(['/', '\\']).next().unwrap_or(command);
    if name.to_ascii_lowercase().ends_with(".exe") {
        name[..name.len() - 4].to_ascii_lowercase()
    } else {
        name.to_string()
    }
}

fn is_shell_interpreter(command: &str) -> bool {
    matches!(
        interpreter_name(command).as_str(),
        "sh" | "bash" | "zsh" | "dash" | "ksh"
    )
}

/// Recognize interpreters whose exec-form arguments can name the script.
fn is_script_interpreter(command: &str) -> bool {
    let name = interpreter_name(command);
    is_shell_interpreter(command)
        || matches!(
            name.as_str(),
            "node" | "nodejs" | "deno" | "bun" | "tsx" | "ts-node"
        )
        || name
            .strip_prefix("python")
            .is_some_and(|version| version.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

/// Exec-form arguments are already individual words, including paths with spaces.
/// A script command owns all its arguments; only an interpreter takes a script.
pub(super) fn extract_exec_script_paths(command: &str, args: &[String]) -> Vec<String> {
    if has_script_extension(command) && is_script_path_candidate(command) {
        return vec![command.to_string()];
    }
    if !is_script_interpreter(command) {
        return Vec::new();
    }
    for (index, arg) in args.iter().enumerate() {
        if is_shell_interpreter(command)
            && arg.starts_with('-')
            && !arg.starts_with("--")
            && arg.ends_with('c')
        {
            return args
                .get(index + 1)
                .map_or_else(Vec::new, |fragment| extract_script_paths(fragment));
        }
        if !arg.starts_with('-') && has_script_extension(arg) && is_script_path_candidate(arg) {
            return vec![arg.clone()];
        }
    }
    Vec::new()
}

pub(super) fn extract_script_paths(command: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let words = shell_words(command);
    for segment in words.split(|word| word.operator) {
        for (index, word) in segment.iter().enumerate() {
            let text = word.text.as_str();
            // A shell's -c argument is a command, so its executable segments
            // must be parsed independently before any following arguments.
            let is_shell_fragment = index > 0
                && segment
                    .first()
                    .is_some_and(|first| is_shell_interpreter(&first.text))
                && segment[index - 1].text.starts_with('-')
                && segment[index - 1].text.ends_with('c');
            if is_shell_fragment {
                paths.extend(extract_script_paths(text));
                break;
            }
            let whole_word_is_path = has_script_extension(text)
                && (!text.chars().any(char::is_whitespace) || word.protected);
            if whole_word_is_path && is_script_path_candidate(text) {
                // Consume unresolved paths too. Their following words are
                // script arguments even when the executable cannot be checked.
                paths.push(text.to_string());
                break;
            }
        }
    }
    paths
}

pub(super) fn resolve_script_path(script_path: &str, project_dir: &Path) -> std::path::PathBuf {
    let expanded = expand_tilde_prefix(script_path);
    let resolved = expanded
        .replace("$CLAUDE_PROJECT_DIR", &project_dir.display().to_string())
        .replace("${CLAUDE_PROJECT_DIR}", &project_dir.display().to_string());

    // Canonical Windows roots use a verbatim prefix, where forward slashes
    // are literal characters rather than separators.
    #[cfg(windows)]
    let resolved = resolved.replace('/', "\\");

    let path = std::path::PathBuf::from(&resolved);

    if path.is_relative() {
        project_dir.join(path)
    } else {
        path
    }
}

pub(super) fn has_unresolved_env_vars(path: &str) -> bool {
    let after_claude = path
        .replace("$CLAUDE_PROJECT_DIR", "")
        .replace("${CLAUDE_PROJECT_DIR}", "");
    if after_claude.contains('$') {
        return true;
    }
    // A `~user/...` form is considered unresolved because we can't look
    // up arbitrary users without nss, and Claude Code hands the whole
    // string to the shell at runtime. A bare `~/...` is handled by the
    // expansion in `resolve_script_path` - if HOME can be read, the path
    // is considered resolved and CC-HK-008 runs the existence check
    // against $HOME/...; otherwise we treat it as unresolved here to
    // avoid false-positives on machines without a discoverable HOME.
    if is_tilde_user_path(path) {
        return true;
    }
    if path.starts_with("~/") || path.starts_with("~\\") || path == "~" {
        #[cfg(feature = "filesystem")]
        {
            return dirs::home_dir().is_none();
        }
        #[cfg(not(feature = "filesystem"))]
        {
            return true;
        }
    }
    false
}

/// Expand a leading `~/` or `~\` (POSIX or Windows) to `$HOME/...` when
/// `dirs::home_dir()` is available. `~user/...` forms are left untouched
/// (caller treats them as unresolved via `has_unresolved_env_vars`).
/// Any `~` not at the very start of the string is left untouched - the
/// shell only special-cases a literal leading tilde, and Claude Code
/// passes the command to the shell verbatim.
fn expand_tilde_prefix(path: &str) -> String {
    if path == "~" || path.starts_with("~/") || path.starts_with("~\\") {
        #[cfg(feature = "filesystem")]
        {
            if let Some(home) = dirs::home_dir() {
                let home_str = home.display().to_string();
                if path == "~" {
                    return home_str;
                }
                // Strip the `~` and keep the separator so join semantics
                // match what the shell would do on either platform.
                return format!("{}{}", home_str, &path[1..]);
            }
        }
    }
    path.to_string()
}

/// Detect the `~user/...` form (tilde immediately followed by a non-slash
/// character). agnix does not resolve these because it would require
/// reading arbitrary user home directories via nss/passwd, and the
/// signal-to-noise tradeoff doesn't justify the platform complexity.
fn is_tilde_user_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.first() != Some(&b'~') {
        return false;
    }
    match bytes.get(1) {
        None => false,                     // bare "~"
        Some(b'/') | Some(b'\\') => false, // "~/..." or "~\..."
        Some(_) => true,                   // "~user..."
    }
}

pub(super) struct ClosestEventMatch {
    pub(super) suggestion: String,
    /// The correct event name if a good match was found
    pub(super) corrected_event: Option<String>,
    /// Whether this is a case-only difference (high confidence)
    pub(super) is_case_fix: bool,
}

pub(super) fn find_closest_event(invalid_event: &str, valid_events: &[&str]) -> ClosestEventMatch {
    let lower_event = invalid_event.to_lowercase();

    // Check for exact case-insensitive match first (high confidence fix)
    for valid in valid_events {
        if valid.to_lowercase() == lower_event {
            return ClosestEventMatch {
                suggestion: format!("Did you mean '{}'? Event names are case-sensitive.", valid),
                corrected_event: Some(valid.to_string()),
                is_case_fix: true,
            };
        }
    }

    // Check for partial matches (lower confidence)
    for valid in valid_events {
        let valid_lower = valid.to_lowercase();
        if valid_lower.contains(&lower_event) || lower_event.contains(&valid_lower) {
            return ClosestEventMatch {
                suggestion: format!("Did you mean '{}'?", valid),
                corrected_event: Some(valid.to_string()),
                is_case_fix: false,
            };
        }
    }

    ClosestEventMatch {
        suggestion: format!("Valid events are: {}", valid_events.join(", ")),
        corrected_event: None,
        is_case_fix: false,
    }
}

/// Find the byte position of an event key in JSON content
/// Returns (start, end) byte positions of the event key (including quotes)
#[cfg(test)]
pub(super) fn find_event_key_position(content: &str, event: &str) -> Option<(usize, usize)> {
    crate::span_utils::find_event_key_span(content, event)
}

/// The span of the event's own key, quotes included: the member `event` of
/// the document's top-level `hooks` object. A text search for the first
/// `"<event>":` is not enough: a settings file or a plugin manifest can hold
/// a key of the same name before `hooks` (a command, an MCP server, an
/// environment variable), and the fix would rename that key. `None` when
/// the event map is not at `hooks.<event>` in the file, or the key is
/// written with escapes.
fn event_key_span(content: &str, locator: &JsonLocator<'_>, event: &str) -> Option<(usize, usize)> {
    let (start, end) = locator.key_span(&[Seg::Key("hooks"), Seg::Key(event)])?;
    (content.get(start..end) == Some(format!("\"{event}\"").as_str())).then_some((start, end))
}

/// Find a unique JSON key/value span for a specific key and serialized value.
/// Returns the value span only (not including the key/colon).
fn find_unique_json_key_value_span(
    content: &str,
    key: &str,
    serialized_value: &str,
) -> Option<(usize, usize)> {
    crate::span_utils::find_unique_json_key_value(content, key, serialized_value)
}

/// Iterate over all raw hook entries in the JSON value, calling `f` for each one.
#[allow(dead_code)]
fn for_each_raw_hook<F>(raw_value: &serde_json::Value, mut f: F)
where
    F: FnMut(&str, usize, usize, &serde_json::Value),
{
    if let Some(hooks_obj) = raw_value.get("hooks").and_then(|h| h.as_object()) {
        for (event, matchers) in hooks_obj {
            if let Some(matchers_arr) = matchers.as_array() {
                for (matcher_idx, matcher) in matchers_arr.iter().enumerate() {
                    if let Some(hooks_arr) = matcher.get("hooks").and_then(|h| h.as_array()) {
                        for (hook_idx, hook) in hooks_arr.iter().enumerate() {
                            f(event, matcher_idx, hook_idx, hook);
                        }
                    }
                }
            }
        }
    }
}

/// CC-HK-013: Async on non-command hook (raw JSON check).
/// Only flags known non-command types (prompt/agent); unknown types are handled by CC-HK-016.
#[allow(dead_code)]
pub(super) fn validate_cc_hk_013_async_field(
    raw_value: &serde_json::Value,
    path: &Path,
    content: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let known_non_command = ["prompt", "agent", "http", "mcp_tool"];
    let locator = JsonLocator::new(content);
    for_each_raw_hook(raw_value, |event, matcher_idx, hook_idx, hook| {
        if hook.get("async").is_some() {
            if let Some(hook_type) = hook.get("type").and_then(|t| t.as_str()) {
                // Only flag async on known non-command types.
                // Unknown/invalid types are handled by CC-HK-016.
                if known_non_command.contains(&hook_type) {
                    let hook_location =
                        format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                    let mut diagnostic = Diagnostic::error(
                        path.to_path_buf(),
                        1,
                        0,
                        "CC-HK-013",
                        t!(
                            "rules.cc_hk_013.message",
                            hook_type = hook_type,
                            location = hook_location.as_str()
                        ),
                    )
                    .with_suggestion(t!("rules.cc_hk_013.suggestion"));

                    // Safe auto-fix: remove this hook's own async member
                    if let Some((start, end)) = locator.member_removal_span(
                        content,
                        &[
                            Seg::Key("hooks"),
                            Seg::Key(event),
                            Seg::Index(matcher_idx),
                            Seg::Key("hooks"),
                            Seg::Index(hook_idx),
                            Seg::Key("async"),
                        ],
                    ) {
                        diagnostic = diagnostic.with_fix(Fix::delete(
                            start,
                            end,
                            t!("rules.cc_hk_013.fix"),
                            true,
                        ));
                    }

                    diagnostics.push(diagnostic);
                }
            }
        }
    });
}

/// CC-HK-014: Once outside skill frontmatter (raw JSON check)
#[allow(dead_code)]
pub(super) fn validate_cc_hk_014_once_field(
    raw_value: &serde_json::Value,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for_each_raw_hook(raw_value, |event, matcher_idx, hook_idx, hook| {
        if hook.get("once").is_some() {
            let hook_location = format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    1,
                    0,
                    "CC-HK-014",
                    t!("rules.cc_hk_014.message", location = hook_location.as_str()),
                )
                .with_suggestion(t!("rules.cc_hk_014.suggestion")),
            );
        }
    });
}

use crate::rules::find_unique_json_string_value_span;

/// CC-HK-016: Validate hook type "agent" - check for unknown types (raw JSON check)
/// CC-HK-016: Unknown hook type (raw JSON check).
/// Also catches non-string type values (e.g., numbers, booleans).
#[allow(dead_code)]
pub(super) fn validate_cc_hk_016_unknown_type(
    raw_value: &serde_json::Value,
    path: &Path,
    content: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let valid_types = ["command", "prompt", "agent", "http", "mcp_tool"];
    for_each_raw_hook(raw_value, |event, matcher_idx, hook_idx, hook| {
        if let Some(type_value) = hook.get("type") {
            let hook_type_str;
            let is_invalid = if let Some(s) = type_value.as_str() {
                hook_type_str = s.to_string();
                !valid_types.contains(&s)
            } else {
                // Non-string type value (number, bool, null, etc.) is always invalid
                hook_type_str = type_value.to_string();
                true
            };
            if is_invalid {
                let hook_location = format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                let mut diagnostic = Diagnostic::error(
                    path.to_path_buf(),
                    1,
                    0,
                    "CC-HK-016",
                    t!(
                        "rules.cc_hk_016.message",
                        hook_type = hook_type_str.as_str(),
                        location = hook_location.as_str()
                    ),
                )
                .with_suggestion(t!("rules.cc_hk_016.suggestion"));

                // Unsafe auto-fix: replace with closest valid hook type (string values only).
                if let Some(hook_type_s) = type_value.as_str() {
                    if let Some(suggested) = find_closest_value(hook_type_s, &valid_types) {
                        if let Some((start, end)) =
                            find_unique_json_string_value_span(content, "type", hook_type_s)
                        {
                            diagnostic = diagnostic.with_fix(Fix::replace(
                                start,
                                end,
                                suggested,
                                t!("rules.cc_hk_016.fix", fixed = suggested),
                                false,
                            ));
                        }
                    }
                }

                diagnostics.push(diagnostic);
            }
        }
    });
}

/// Find a unique JSON field line span that can be safely deleted.
/// Matches a line like `  "field": value,\n` and returns byte range.
/// Returns None if 0 or 2+ matches (uniqueness guard).
#[cfg(test)]
pub(super) fn find_unique_json_field_line_span(
    content: &str,
    field_name: &str,
) -> Option<(usize, usize)> {
    crate::span_utils::find_unique_json_field_line(content, field_name)
}

/// CC-HK-020: HTTP hook missing required `url` field.
/// When a hook has `type: "http"`, it MUST have a `url` field that is a non-empty string.
#[allow(dead_code)]
pub(super) fn validate_cc_hk_020_http_missing_url(
    raw_value: &serde_json::Value,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for_each_raw_hook(raw_value, |event, matcher_idx, hook_idx, hook| {
        if let Some(type_val) = hook.get("type").and_then(|t| t.as_str()) {
            if type_val == "http" {
                let missing = match hook.get("url") {
                    None => true,
                    Some(serde_json::Value::String(s)) => s.is_empty(),
                    Some(_) => true, // non-string url is invalid
                };
                if missing {
                    let hook_location =
                        format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                    diagnostics.push(
                        Diagnostic::error(
                            path.to_path_buf(),
                            1,
                            0,
                            "CC-HK-020",
                            format!(
                                "HTTP hook at {} is missing required 'url' field",
                                hook_location
                            ),
                        )
                        .with_suggestion(
                            "Add a 'url' field with a valid HTTP(S) endpoint to the hook"
                                .to_string(),
                        ),
                    );
                }
            }
        }
    });
}

/// CC-HK-022: Invalid `shell` value.
/// When present, `shell` must be either "bash" or "powershell".
#[allow(dead_code)]
pub(super) fn validate_cc_hk_022_invalid_shell(
    raw_value: &serde_json::Value,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let valid_shells = ["bash", "powershell"];
    for_each_raw_hook(raw_value, |event, matcher_idx, hook_idx, hook| {
        if let Some(shell_val) = hook.get("shell") {
            let is_invalid = match shell_val.as_str() {
                Some(s) => !valid_shells.contains(&s),
                None => true, // non-string is invalid
            };
            if is_invalid {
                let hook_location = format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                let shell_display = shell_val
                    .as_str()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| shell_val.to_string());
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        1,
                        0,
                        "CC-HK-022",
                        format!(
                            "Hook at {} has invalid 'shell' value '{}'; must be 'bash' or 'powershell'",
                            hook_location, shell_display
                        ),
                    )
                    .with_suggestion(
                        "Set 'shell' to either 'bash' or 'powershell'".to_string(),
                    ),
                );
            }
        }
    });
}

/// CC-HK-023: `once` field outside skill context.
/// Validate that `once` is a boolean when present.
#[allow(dead_code)]
pub(super) fn validate_cc_hk_023_once_not_boolean(
    raw_value: &serde_json::Value,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for_each_raw_hook(raw_value, |event, matcher_idx, hook_idx, hook| {
        if let Some(once_val) = hook.get("once") {
            if !once_val.is_boolean() {
                let hook_location = format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                diagnostics.push(
                    Diagnostic::info(
                        path.to_path_buf(),
                        1,
                        0,
                        "CC-HK-023",
                        format!(
                            "Hook at {} has non-boolean 'once' field; 'once' must be true or false",
                            hook_location
                        ),
                    )
                    .with_suggestion("Set 'once' to true or false"),
                );
            }
        }
    });
}

/// CC-HK-024: HTTP hook `headers` with `$VAR` but missing `allowedEnvVars`.
/// When headers contain `$` variable interpolation patterns, warn if `allowedEnvVars` is not set.
#[allow(dead_code)]
pub(super) fn validate_cc_hk_024_headers_env_vars(
    raw_value: &serde_json::Value,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for_each_raw_hook(raw_value, |event, matcher_idx, hook_idx, hook| {
        if let Some(type_val) = hook.get("type").and_then(|t| t.as_str()) {
            if type_val == "http" {
                if let Some(headers) = hook.get("headers").and_then(|h| h.as_object()) {
                    let has_env_var = headers
                        .values()
                        .any(|v| v.as_str().map(|s| s.contains('$')).unwrap_or(false));
                    if has_env_var {
                        let has_allowed = hook
                            .get("allowedEnvVars")
                            .and_then(|v| v.as_array())
                            .map(|a| !a.is_empty())
                            .unwrap_or(false);
                        if !has_allowed {
                            let hook_location =
                                format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                            diagnostics.push(
                                Diagnostic::warning(
                                    path.to_path_buf(),
                                    1,
                                    0,
                                    "CC-HK-024",
                                    format!(
                                        "HTTP hook at {} has headers with $VAR interpolation but no 'allowedEnvVars'",
                                        hook_location
                                    ),
                                )
                                .with_suggestion(
                                    "Add 'allowedEnvVars' array listing the environment variables used in headers".to_string(),
                                ),
                            );
                        }
                    }
                }
            }
        }
    });
}

/// The combining syntax an `if` rule uses outside parentheses: `&&`, `||`
/// or a `,` list. Text inside `Tool(...)` is the rule's own argument (a Bash
/// pattern may contain `&&`), so it is skipped.
pub(super) fn if_rule_combinator(rule: &str) -> Option<&'static str> {
    let bytes = rule.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b'&' if depth == 0 && bytes.get(i + 1) == Some(&b'&') => return Some("&&"),
            b'|' if depth == 0 && bytes.get(i + 1) == Some(&b'|') => return Some("||"),
            b',' if depth == 0 => return Some(","),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Consolidated raw-JSON validation for hooks.
///
/// Walks the hooks tree at most twice instead of 11 separate traversals:
///   - Pass 1: CC-HK-005 (missing type field). Early return if any fires.
///   - Pass 2: CC-HK-011, CC-HK-016, CC-HK-013, CC-HK-014, CC-HK-020..025.
///     CC-HK-016 triggers an early return that discards CC-HK-013/014/020..025.
///
/// Returns `true` when validation should continue to typed parsing,
/// `false` when a structural error caused an early return.
pub(super) fn validate_all_raw_hooks(
    raw_value: &serde_json::Value,
    path: &Path,
    content: &str,
    locator: &JsonLocator<'_>,
    config: &PerFileLintConfig<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let hooks_obj = match raw_value.get("hooks").and_then(|h| h.as_object()) {
        Some(obj) => obj,
        None => return true,
    };

    // ---- Pass 1: CC-HK-005 (missing type) ----
    if config.is_rule_enabled("CC-HK-005") {
        let before = diagnostics.len();
        for (event, matchers) in hooks_obj {
            if let Some(matchers_arr) = matchers.as_array() {
                for (matcher_idx, matcher) in matchers_arr.iter().enumerate() {
                    if let Some(hooks_arr) = matcher.get("hooks").and_then(|h| h.as_array()) {
                        for (hook_idx, hook) in hooks_arr.iter().enumerate() {
                            if hook.get("type").is_none() {
                                let hook_location =
                                    format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);
                                diagnostics.push(
                                    Diagnostic::error(
                                        path.to_path_buf(),
                                        1,
                                        0,
                                        "CC-HK-005",
                                        t!(
                                            "rules.cc_hk_005.message",
                                            location = hook_location.as_str()
                                        ),
                                    )
                                    .with_suggestion(t!("rules.cc_hk_005.suggestion")),
                                );
                            }
                        }
                    }
                }
            }
        }
        if diagnostics.len() > before {
            return false;
        }
    }

    // ---- Pass 2: all remaining raw-JSON rules in one traversal ----
    let check_011 = config.is_rule_enabled("CC-HK-011");
    let check_016 = config.is_rule_enabled("CC-HK-016");
    let check_013 = config.is_rule_enabled("CC-HK-013");
    let check_014 = config.is_rule_enabled("CC-HK-014");
    let check_020 = config.is_rule_enabled("CC-HK-020");
    let check_021 = config.is_rule_enabled("CC-HK-021");
    let check_022 = config.is_rule_enabled("CC-HK-022");
    let check_023 = config.is_rule_enabled("CC-HK-023");
    let check_024 = config.is_rule_enabled("CC-HK-024");
    let check_025 = config.is_rule_enabled("CC-HK-025");
    let check_026 = config.is_rule_enabled("CC-HK-026");
    let check_027 = config.is_rule_enabled("CC-HK-027");

    let valid_types = ["command", "prompt", "agent", "http", "mcp_tool"];
    let known_non_command = ["prompt", "agent", "http", "mcp_tool"];
    let valid_shells = ["bash", "powershell"];
    let tool_events = HooksSchema::TOOL_EVENTS;

    let mut found_016 = false;
    // Diagnostics gated on CC-HK-016 NOT firing (post-016 checks).
    let mut conditional_diags: Vec<Diagnostic> = Vec::new();

    for (event, matchers) in hooks_obj {
        // --- CC-HK-025: matcher-level check (not per-hook) ---
        if check_025 {
            if let Some(valid_values) =
                known_matcher_values(event, config.get_claude_code_version())
            {
                if let Some(matchers_arr) = matchers.as_array() {
                    for (matcher_idx, matcher) in matchers_arr.iter().enumerate() {
                        if let Some(matcher_val) = matcher.get("matcher").and_then(|m| m.as_str()) {
                            if has_unknown_exact_matcher(event, matcher_val, valid_values) {
                                let location = format!("hooks.{}[{}]", event, matcher_idx);
                                conditional_diags.extend(unknown_matcher_value_diagnostics(
                                    path,
                                    event,
                                    matcher_val,
                                    &location,
                                    valid_values,
                                ));
                            }
                        }
                    }
                }
            }
        }

        // --- Per-hook checks ---
        if let Some(matchers_arr) = matchers.as_array() {
            for (matcher_idx, matcher) in matchers_arr.iter().enumerate() {
                if let Some(hooks_arr) = matcher.get("hooks").and_then(|h| h.as_array()) {
                    for (hook_idx, hook) in hooks_arr.iter().enumerate() {
                        let hook_location =
                            format!("hooks.{}[{}].hooks[{}]", event, matcher_idx, hook_idx);

                        // -- CC-HK-011: Invalid timeout value --
                        if check_011 {
                            if let Some(timeout_val) = hook.get("timeout") {
                                let is_invalid = match timeout_val {
                                    serde_json::Value::Number(n) => {
                                        if let Some(val) = n.as_u64() {
                                            val == 0
                                        } else {
                                            true
                                        }
                                    }
                                    _ => true,
                                };
                                if is_invalid {
                                    let mut diagnostic = Diagnostic::error(
                                        path.to_path_buf(),
                                        1,
                                        0,
                                        "CC-HK-011",
                                        t!(
                                            "rules.cc_hk_011.message",
                                            location = hook_location.as_str()
                                        ),
                                    )
                                    .with_suggestion(t!("rules.cc_hk_011.suggestion"));

                                    if let Ok(serialized) = serde_json::to_string(timeout_val) {
                                        if let Some((start, end)) = find_unique_json_key_value_span(
                                            content,
                                            "timeout",
                                            &serialized,
                                        ) {
                                            diagnostic = diagnostic.with_fix(Fix::replace(
                                                start,
                                                end,
                                                "30",
                                                "Set timeout to 30 seconds",
                                                false,
                                            ));
                                        }
                                    }

                                    diagnostics.push(diagnostic);
                                }
                            }
                        }

                        // -- CC-HK-016: Unknown hook type --
                        if check_016 {
                            if let Some(type_value) = hook.get("type") {
                                let hook_type_str;
                                let is_invalid = if let Some(s) = type_value.as_str() {
                                    hook_type_str = s.to_string();
                                    !valid_types.contains(&s)
                                } else {
                                    hook_type_str = type_value.to_string();
                                    true
                                };
                                if is_invalid {
                                    found_016 = true;
                                    let mut diagnostic = Diagnostic::error(
                                        path.to_path_buf(),
                                        1,
                                        0,
                                        "CC-HK-016",
                                        t!(
                                            "rules.cc_hk_016.message",
                                            hook_type = hook_type_str.as_str(),
                                            location = hook_location.as_str()
                                        ),
                                    )
                                    .with_suggestion(t!("rules.cc_hk_016.suggestion"));

                                    if let Some(hook_type_s) = type_value.as_str() {
                                        if let Some(suggested) =
                                            find_closest_value(hook_type_s, &valid_types)
                                        {
                                            if let Some((start, end)) =
                                                find_unique_json_string_value_span(
                                                    content,
                                                    "type",
                                                    hook_type_s,
                                                )
                                            {
                                                diagnostic = diagnostic.with_fix(Fix::replace(
                                                    start,
                                                    end,
                                                    suggested,
                                                    t!("rules.cc_hk_016.fix", fixed = suggested),
                                                    false,
                                                ));
                                            }
                                        }
                                    }

                                    diagnostics.push(diagnostic);
                                }
                            }
                        }

                        // -- Post-016 checks (discarded if CC-HK-016 fires) --

                        // CC-HK-013: Async on non-command hook
                        if check_013 {
                            if hook.get("async").is_some() {
                                if let Some(hook_type) = hook.get("type").and_then(|t| t.as_str()) {
                                    if known_non_command.contains(&hook_type) {
                                        let mut diagnostic = Diagnostic::error(
                                            path.to_path_buf(),
                                            1,
                                            0,
                                            "CC-HK-013",
                                            t!(
                                                "rules.cc_hk_013.message",
                                                hook_type = hook_type,
                                                location = hook_location.as_str()
                                            ),
                                        )
                                        .with_suggestion(t!("rules.cc_hk_013.suggestion"));

                                        // Remove this hook's own `async`
                                        // member, located from the parsed
                                        // document.
                                        if let Some((start, end)) = locator.member_removal_span(
                                            content,
                                            &[
                                                Seg::Key("hooks"),
                                                Seg::Key(event.as_str()),
                                                Seg::Index(matcher_idx),
                                                Seg::Key("hooks"),
                                                Seg::Index(hook_idx),
                                                Seg::Key("async"),
                                            ],
                                        ) {
                                            diagnostic = diagnostic.with_fix(Fix::delete(
                                                start,
                                                end,
                                                t!("rules.cc_hk_013.fix"),
                                                true,
                                            ));
                                        }

                                        conditional_diags.push(diagnostic);
                                    }
                                }
                            }
                        }

                        // CC-HK-014: Once outside skill frontmatter
                        if check_014 {
                            if hook.get("once").is_some() {
                                conditional_diags.push(
                                    Diagnostic::warning(
                                        path.to_path_buf(),
                                        1,
                                        0,
                                        "CC-HK-014",
                                        t!(
                                            "rules.cc_hk_014.message",
                                            location = hook_location.as_str()
                                        ),
                                    )
                                    .with_suggestion(t!("rules.cc_hk_014.suggestion")),
                                );
                            }
                        }

                        // CC-HK-020: HTTP hook missing url
                        if check_020 {
                            if let Some(type_val) = hook.get("type").and_then(|t| t.as_str()) {
                                if type_val == "http" {
                                    let missing = match hook.get("url") {
                                        None => true,
                                        Some(serde_json::Value::String(s)) => s.is_empty(),
                                        Some(_) => true,
                                    };
                                    if missing {
                                        conditional_diags.push(
                                            Diagnostic::error(
                                                path.to_path_buf(),
                                                1,
                                                0,
                                                "CC-HK-020",
                                                format!(
                                                    "HTTP hook at {} is missing required 'url' field",
                                                    hook_location
                                                ),
                                            )
                                            .with_suggestion(
                                                "Add a 'url' field with a valid HTTP(S) endpoint to the hook"
                                                    .to_string(),
                                            ),
                                        );
                                    }
                                }
                            }
                        }

                        // CC-HK-026/CC-HK-027: MCP tool hook required fields.
                        // Documented at code.claude.com/docs/en/hooks#mcp-tool-hook-fields:
                        // `server` (required string) and `tool` (required string) identify
                        // an already-connected MCP server + the tool to invoke. `input`
                        // (optional object) carries tool arguments.
                        if check_026 || check_027 {
                            if let Some(type_val) = hook.get("type").and_then(|t| t.as_str()) {
                                if type_val == "mcp_tool" {
                                    if check_026 {
                                        let server_missing = match hook.get("server") {
                                            None => true,
                                            Some(serde_json::Value::String(s)) => s.is_empty(),
                                            Some(_) => true,
                                        };
                                        if server_missing {
                                            conditional_diags.push(
                                                Diagnostic::error(
                                                    path.to_path_buf(),
                                                    1,
                                                    0,
                                                    "CC-HK-026",
                                                    t!(
                                                        "rules.cc_hk_026.message",
                                                        location = hook_location.as_str()
                                                    ),
                                                )
                                                .with_suggestion(t!("rules.cc_hk_026.suggestion")),
                                            );
                                        }
                                    }
                                    if check_027 {
                                        let tool_missing = match hook.get("tool") {
                                            None => true,
                                            Some(serde_json::Value::String(s)) => s.is_empty(),
                                            Some(_) => true,
                                        };
                                        if tool_missing {
                                            conditional_diags.push(
                                                Diagnostic::error(
                                                    path.to_path_buf(),
                                                    1,
                                                    0,
                                                    "CC-HK-027",
                                                    t!(
                                                        "rules.cc_hk_027.message",
                                                        location = hook_location.as_str()
                                                    ),
                                                )
                                                .with_suggestion(t!("rules.cc_hk_027.suggestion")),
                                            );
                                        }
                                    }
                                }
                            }
                        }

                        // CC-HK-021: `if` is "Only evaluated on `PreToolUse`,
                        // `PostToolUse`, `PostToolUseFailure`,
                        // `PermissionRequest`, `PermissionDenied`, and
                        // `PreSkillShellCommand`. On other events, a hook with
                        // `if` set doesn't run", and it "holds exactly one
                        // permission rule. There is no `&&`, `||`, or list
                        // syntax".
                        if check_021 {
                            if let Some(if_val) = hook.get("if") {
                                let if_path = [
                                    Seg::Key("hooks"),
                                    Seg::Key(event.as_str()),
                                    Seg::Index(matcher_idx),
                                    Seg::Key("hooks"),
                                    Seg::Index(hook_idx),
                                    Seg::Key("if"),
                                ];
                                if !tool_events.contains(&event.as_str()) {
                                    let (line, col) = locator.key_pos(&if_path);
                                    conditional_diags.push(
                                        Diagnostic::error(
                                            path.to_path_buf(),
                                            line,
                                            col,
                                            "CC-HK-021",
                                            t!(
                                                "rules.cc_hk_021.non_tool_event",
                                                location = hook_location.as_str(),
                                                event = event.as_str(),
                                                events = HooksSchema::TOOL_EVENTS.join(", ")
                                            ),
                                        )
                                        .with_suggestion(
                                            t!("rules.cc_hk_021.non_tool_event_suggestion"),
                                        ),
                                    );
                                } else {
                                    let (line, col) = locator.value_pos(&if_path);
                                    match if_val {
                                        serde_json::Value::String(rule)
                                            if !rule.trim().is_empty() =>
                                        {
                                            if let Some(op) = if_rule_combinator(rule) {
                                                conditional_diags.push(
                                                    Diagnostic::warning(
                                                        path.to_path_buf(),
                                                        line,
                                                        col,
                                                        "CC-HK-021",
                                                        t!(
                                                            "rules.cc_hk_021.combined",
                                                            location = hook_location.as_str(),
                                                            operator = op
                                                        ),
                                                    )
                                                    .with_suggestion(t!(
                                                        "rules.cc_hk_021.combined_suggestion"
                                                    )),
                                                );
                                            }
                                        }
                                        _ => {
                                            conditional_diags.push(
                                                Diagnostic::warning(
                                                    path.to_path_buf(),
                                                    line,
                                                    col,
                                                    "CC-HK-021",
                                                    t!(
                                                        "rules.cc_hk_021.invalid",
                                                        location = hook_location.as_str()
                                                    ),
                                                )
                                                .with_suggestion(t!(
                                                    "rules.cc_hk_021.invalid_suggestion"
                                                )),
                                            );
                                        }
                                    }
                                }
                            }
                        }

                        // CC-HK-022: Invalid shell value
                        if check_022 {
                            if let Some(shell_val) = hook.get("shell") {
                                let is_invalid = match shell_val.as_str() {
                                    Some(s) => !valid_shells.contains(&s),
                                    None => true,
                                };
                                if is_invalid {
                                    let shell_display = shell_val
                                        .as_str()
                                        .map(|s| s.to_string())
                                        .unwrap_or_else(|| shell_val.to_string());
                                    conditional_diags.push(
                                        Diagnostic::warning(
                                            path.to_path_buf(),
                                            1,
                                            0,
                                            "CC-HK-022",
                                            format!(
                                                "Hook at {} has invalid 'shell' value '{}'; must be 'bash' or 'powershell'",
                                                hook_location, shell_display
                                            ),
                                        )
                                        .with_suggestion(
                                            "Set 'shell' to either 'bash' or 'powershell'"
                                                .to_string(),
                                        ),
                                    );
                                }
                            }
                        }

                        // CC-HK-023: once field not boolean
                        if check_023 {
                            if let Some(once_val) = hook.get("once") {
                                if !once_val.is_boolean() {
                                    let mut diagnostic = Diagnostic::info(
                                        path.to_path_buf(),
                                        1,
                                        0,
                                        "CC-HK-023",
                                        format!(
                                            "Hook at {} has non-boolean 'once' field; 'once' must be true or false",
                                            hook_location
                                        ),
                                    )
                                    .with_suggestion("Set 'once' to true or false");

                                    if let Some(quoted) = once_val.as_str() {
                                        let event = event.replace('~', "~0").replace('/', "~1");
                                        let pointer = format!(
                                            "/hooks/{event}/{matcher_idx}/hooks/{hook_idx}/once"
                                        );
                                        if let Some((start, end)) =
                                            crate::schemas::mcp::quoted_json_boolean_span(
                                                content, &pointer, "once", quoted,
                                            )
                                        {
                                            diagnostic = diagnostic.with_fix(Fix::replace(
                                                start,
                                                end,
                                                quoted,
                                                t!("rules.boolean_unwrap.json_fix", value = quoted),
                                                false,
                                            ));
                                        }
                                    }

                                    conditional_diags.push(diagnostic);
                                }
                            }
                        }

                        // CC-HK-024: HTTP headers with $VAR but no allowedEnvVars
                        if check_024 {
                            if let Some(type_val) = hook.get("type").and_then(|t| t.as_str()) {
                                if type_val == "http" {
                                    if let Some(headers) =
                                        hook.get("headers").and_then(|h| h.as_object())
                                    {
                                        let has_env_var = headers.values().any(|v| {
                                            v.as_str().map(|s| s.contains('$')).unwrap_or(false)
                                        });
                                        if has_env_var {
                                            let has_allowed = hook
                                                .get("allowedEnvVars")
                                                .and_then(|v| v.as_array())
                                                .map(|a| !a.is_empty())
                                                .unwrap_or(false);
                                            if !has_allowed {
                                                conditional_diags.push(
                                                    Diagnostic::warning(
                                                        path.to_path_buf(),
                                                        1,
                                                        0,
                                                        "CC-HK-024",
                                                        format!(
                                                            "HTTP hook at {} has headers with $VAR interpolation but no 'allowedEnvVars'",
                                                            hook_location
                                                        ),
                                                    )
                                                    .with_suggestion(
                                                        "Add 'allowedEnvVars' array listing the environment variables used in headers".to_string(),
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // If CC-HK-016 fired, discard post-016 diagnostics and signal early return.
    if found_016 {
        return false;
    }

    diagnostics.append(&mut conditional_diags);
    true
}

/// CC-HK-025: Invalid matcher value for event type.
/// Events that support matchers have specific valid values.
/// Validates matcher values on lifecycle events with documented enum values.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn validate_cc_hk_025_invalid_matcher_value(
    raw_value: &serde_json::Value,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if let Some(hooks_obj) = raw_value.get("hooks").and_then(|h| h.as_object()) {
        for (event, matchers) in hooks_obj {
            let Some(valid_values) = known_matcher_values(event, None) else {
                continue;
            };

            if let Some(matchers_arr) = matchers.as_array() {
                for (matcher_idx, matcher) in matchers_arr.iter().enumerate() {
                    if let Some(matcher_val) = matcher.get("matcher").and_then(|m| m.as_str()) {
                        if has_unknown_exact_matcher(event, matcher_val, valid_values) {
                            let location = format!("hooks.{}[{}]", event, matcher_idx);
                            diagnostics.extend(unknown_matcher_value_diagnostics(
                                path,
                                event,
                                matcher_val,
                                &location,
                                valid_values,
                            ));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_dangerous_patterns_error_suppression_not_reported() {
        // `|| true` and `2>/dev/null` are not destructive; Anthropic's own
        // plugins use `|| true` on PostToolUse hooks.
        assert!(check_dangerous_patterns("some_command || true").is_none());
        assert!(check_dangerous_patterns("command 2>/dev/null").is_none());
        assert!(check_dangerous_patterns("command 2> /dev/null || true").is_none());
    }

    #[test]
    fn test_check_dangerous_patterns_safe_commands() {
        // Commands without dangerous patterns should return None
        assert!(check_dangerous_patterns("echo hello").is_none());
        assert!(check_dangerous_patterns("npm install").is_none());
        assert!(check_dangerous_patterns("cargo build").is_none());
    }

    #[test]
    fn test_extract_script_paths_basic() {
        // Test basic script path extraction
        let paths = extract_script_paths("./scripts/test.sh");
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "./scripts/test.sh");
    }

    #[test]
    fn test_extract_script_paths_multiple() {
        // Test multiple scripts
        let paths = extract_script_paths("run setup.sh && execute deploy.py");
        assert_eq!(paths.len(), 2);
        assert!(paths.contains(&"setup.sh".to_string()));
        assert!(paths.contains(&"deploy.py".to_string()));
    }

    #[test]
    fn test_extract_script_paths_filters_regex() {
        // Should filter out regex patterns ending in script extensions
        let paths = extract_script_paths(r"find . -name '\.py$'");
        assert!(paths.is_empty(), "Should filter regex patterns");
    }

    #[test]
    fn test_extract_script_paths_filters_glob() {
        // Should filter out glob patterns
        let paths = extract_script_paths("process *.js files");
        assert!(paths.is_empty(), "Should filter glob patterns");
    }

    #[test]
    fn test_extract_script_paths_filters_bracket_patterns() {
        // Should filter out bracket patterns
        let paths = extract_script_paths("match [^/]*.sh pattern");
        assert!(paths.is_empty(), "Should filter bracket patterns");
    }

    // Regression tests for #1259: a space inside a quoted or escaped script
    // path must not truncate the path. Before the fix the `[^\s"']+` script
    // patterns matched only the tail after the space, so
    // `/tmp/My App.app/Contents/hook.js` was reported as
    // `App.app/Contents/hook.js` and always looked missing.

    #[test]
    fn test_extract_script_paths_double_quoted_space() {
        let paths = extract_script_paths(r#""/tmp/My App.app/Contents/hook.js""#);
        assert_eq!(paths, vec!["/tmp/My App.app/Contents/hook.js"]);
    }

    #[test]
    fn test_extract_script_paths_single_quoted_space() {
        let paths = extract_script_paths("'/tmp/My App.app/Contents/hook.js'");
        assert_eq!(paths, vec!["/tmp/My App.app/Contents/hook.js"]);
    }

    #[test]
    fn test_extract_script_paths_backslash_escaped_space() {
        let paths = extract_script_paths(r"/tmp/My\ App.app/Contents/hook.js");
        assert_eq!(paths, vec!["/tmp/My App.app/Contents/hook.js"]);
    }

    #[test]
    fn test_extract_script_paths_interpreter_and_quoted_spaced_script() {
        // The interpreter has no script extension, so only the script is
        // returned - and the trailing `Stop` argument is not mistaken for one.
        let paths = extract_script_paths(
            r#""/opt/homebrew/bin/node" "/tmp/My App.app/Contents/hook.js" Stop"#,
        );
        assert_eq!(paths, vec!["/tmp/My App.app/Contents/hook.js"]);
    }

    #[test]
    fn test_extract_script_paths_unquoted_space_stays_split() {
        // An unquoted space is genuinely ambiguous without a shell, so the
        // pre-existing behaviour is kept deliberately.
        let paths = extract_script_paths("/tmp/My App.app/Contents/hook.js");
        assert_eq!(paths, vec!["App.app/Contents/hook.js"]);
    }

    #[test]
    fn test_extract_script_paths_quoted_no_space_unchanged() {
        let paths = extract_script_paths(r#""/tmp/NoSpace/hook.js""#);
        assert_eq!(paths, vec!["/tmp/NoSpace/hook.js"]);
    }

    #[test]
    fn test_extract_script_paths_nested_shell_fragment() {
        // A shell -c argument contains a command whose script is still checked.
        let paths = extract_script_paths(r#"bash -c "python /tmp/absent.py""#);
        assert_eq!(paths, vec!["/tmp/absent.py"]);
    }

    #[test]
    fn test_extract_script_paths_quoted_url_still_skipped() {
        let paths = extract_script_paths(r#"curl "https://example.com/thing.sh""#);
        assert!(paths.is_empty(), "URLs should still be skipped when quoted");
    }

    #[test]
    fn test_extract_script_paths_windows_quoted_space() {
        let paths = extract_script_paths(r#""C:\Program Files\tools\hook.py""#);
        assert_eq!(paths, vec![r"C:\Program Files\tools\hook.py"]);
    }

    #[test]
    fn test_shell_words_tracks_protection() {
        let words = shell_words(r#"node "/a b/c.js" plain"#);
        assert_eq!(words.len(), 3);
        assert_eq!(words[0].text, "node");
        assert!(!words[0].protected);
        assert_eq!(words[1].text, "/a b/c.js");
        assert!(words[1].protected);
        assert_eq!(words[2].text, "plain");
        assert!(!words[2].protected);
    }

    #[test]
    fn test_shell_words_unterminated_quote() {
        // An unterminated quote must not loop or drop the remainder.
        let words = shell_words(r#""/tmp/a b/c.js"#);
        assert_eq!(words.len(), 1);
        assert_eq!(words[0].text, "/tmp/a b/c.js");
    }

    #[test]
    fn test_extract_script_paths_filters_urls() {
        // Should filter out URLs
        let paths = extract_script_paths("download https://example.com/script.sh");
        assert!(paths.is_empty(), "Should filter URLs");
    }

    // ===== find_unique_json_field_line_span tests =====

    #[test]
    fn test_find_unique_json_field_line_span_unique() {
        let content = r#"{
  "type": "prompt",
  "async": true,
  "prompt": "hello"
}"#;
        let result = find_unique_json_field_line_span(content, "async");
        assert!(result.is_some(), "Should find unique async field");
        let (start, end) = result.unwrap();
        let matched = &content[start..end];
        assert!(
            matched.contains("\"async\""),
            "Match should contain async field, got: {:?}",
            matched
        );
    }

    #[test]
    fn test_find_unique_json_field_line_span_duplicate() {
        // Two hooks both have "async" - should return None
        let content = r#"{
  "hooks": {
    "Stop": [
      { "hooks": [{ "type": "prompt", "async": true }] },
      { "hooks": [{ "type": "prompt", "async": false }] }
    ]
  }
}"#;
        // The field appears twice, even though it's on two different lines
        // Our regex matches lines with "async": ... and there are two
        let result = find_unique_json_field_line_span(content, "async");
        assert!(
            result.is_none(),
            "Should return None when async appears twice"
        );
    }

    #[test]
    fn test_find_unique_json_field_line_span_missing() {
        let content = r#"{ "type": "command", "command": "echo hi" }"#;
        let result = find_unique_json_field_line_span(content, "async");
        assert!(result.is_none(), "Should return None when field is missing");
    }

    // ===== CC-HK-025: Invalid matcher value for event type =====

    #[test]
    fn test_cc_hk_025_invalid_session_start_matcher() {
        let content = r#"{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "invalid_value",
        "hooks": [{ "type": "command", "command": "echo hello" }]
      }
    ]
  }
}"#;
        let raw_value: serde_json::Value = serde_json::from_str(content).unwrap();
        let path = Path::new(".claude/settings.json");
        let mut diagnostics = Vec::new();

        validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "CC-HK-025");
        assert!(diagnostics[0].message.contains("invalid_value"));
        assert!(diagnostics[0].message.contains("SessionStart"));
    }

    #[test]
    fn test_cc_hk_025_valid_session_start_matchers() {
        let valid_matchers = ["startup", "resume", "clear", "compact"];
        for matcher in valid_matchers {
            let content = format!(
                r#"{{
  "hooks": {{
    "SessionStart": [
      {{
        "matcher": "{}",
        "hooks": [{{ "type": "command", "command": "echo hello" }}]
      }}
    ]
  }}
}}"#,
                matcher
            );
            let raw_value: serde_json::Value = serde_json::from_str(&content).unwrap();
            let path = Path::new(".claude/settings.json");
            let mut diagnostics = Vec::new();

            validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

            assert!(
                diagnostics.is_empty(),
                "Matcher '{}' should be valid for SessionStart",
                matcher
            );
        }
    }

    #[test]
    fn test_cc_hk_025_invalid_stop_failure_matcher() {
        let content = r#"{
  "hooks": {
    "StopFailure": [
      {
        "matcher": "network_error",
        "hooks": [{ "type": "command", "command": "echo error" }]
      }
    ]
  }
}"#;
        let raw_value: serde_json::Value = serde_json::from_str(content).unwrap();
        let path = Path::new(".claude/settings.json");
        let mut diagnostics = Vec::new();

        validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "CC-HK-025");
        assert!(diagnostics[0].message.contains("network_error"));
        assert!(diagnostics[0].message.contains("StopFailure"));
    }

    #[test]
    fn test_cc_hk_025_valid_stop_failure_matchers() {
        let valid_matchers = [
            "rate_limit",
            "authentication_failed",
            "oauth_org_not_allowed",
            "account_on_hold",
            "verification_required",
            "billing_error",
            "invalid_request",
            "model_not_found",
            "server_error",
            "max_output_tokens",
            "cloud_credential_error",
            "unknown",
            "rate_limit|server_error",
        ];
        for matcher in valid_matchers {
            let content = format!(
                r#"{{
  "hooks": {{
    "StopFailure": [
      {{
        "matcher": "{}",
        "hooks": [{{ "type": "command", "command": "echo err" }}]
      }}
    ]
  }}
}}"#,
                matcher
            );
            let raw_value: serde_json::Value = serde_json::from_str(&content).unwrap();
            let path = Path::new(".claude/settings.json");
            let mut diagnostics = Vec::new();

            validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

            assert!(
                diagnostics.is_empty(),
                "Matcher '{}' should be valid for StopFailure",
                matcher
            );
        }
    }

    #[test]
    fn test_cc_hk_025_stop_failure_overloaded_is_reported() {
        // The hooks reference: "For an HTTP `529` overloaded response, the
        // value is `server_error`", and in the builds traced (2.1.250 and
        // 2.1.337) no call that creates the failed message passes
        // `overloaded`. The matcher is reported with or without a pin.
        for matcher in ["overloaded", "rate_limit|overloaded"] {
            let content = format!(
                r#"{{
  "hooks": {{
    "StopFailure": [
      {{
        "matcher": "{}",
        "hooks": [{{ "type": "command", "command": "echo err" }}]
      }}
    ]
  }}
}}"#,
                matcher
            );
            let raw_value: serde_json::Value = serde_json::from_str(&content).unwrap();
            let path = Path::new(".claude/settings.json");
            let mut diagnostics = Vec::new();

            validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

            assert_eq!(diagnostics.len(), 1, "{matcher}: {diagnostics:?}");
            assert_eq!(diagnostics[0].rule, "CC-HK-025");
            assert!(
                diagnostics[0].message.contains("server_error"),
                "{}",
                diagnostics[0].message
            );
        }
    }

    #[test]
    fn test_cc_hk_025_names_another_unknown_value_beside_overloaded() {
        let content = r#"{
  "hooks": {
    "StopFailure": [
      {
        "matcher": "overloaded|unknown_error|rate_limit",
        "hooks": [{ "type": "command", "command": "echo err" }]
      }
    ]
  }
}"#;
        let raw_value: serde_json::Value = serde_json::from_str(content).unwrap();
        let mut diagnostics = Vec::new();
        validate_cc_hk_025_invalid_matcher_value(
            &raw_value,
            Path::new(".claude/settings.json"),
            &mut diagnostics,
        );
        assert_eq!(diagnostics.len(), 2, "{diagnostics:?}");
        assert!(diagnostics[0].message.contains("server_error"));
        assert!(diagnostics[1].message.contains("'unknown_error'"));
        assert!(!diagnostics[1].message.contains("'overloaded"));
    }

    #[test]
    fn test_cc_hk_025_skips_an_empty_alternative_beside_overloaded() {
        // A trailing pipe leaves an empty alternative; it is not a value.
        for matcher in ["overloaded|", "|overloaded", "overloaded||rate_limit"] {
            let content = format!(
                r#"{{"hooks": {{"StopFailure": [{{"matcher": "{matcher}", "hooks": [{{"type": "command", "command": "echo err"}}]}}]}}}}"#
            );
            let raw_value: serde_json::Value = serde_json::from_str(&content).unwrap();
            let mut diagnostics = Vec::new();
            validate_cc_hk_025_invalid_matcher_value(
                &raw_value,
                Path::new(".claude/settings.json"),
                &mut diagnostics,
            );
            assert_eq!(diagnostics.len(), 1, "{matcher}: {diagnostics:?}");
            assert!(diagnostics[0].message.contains("server_error"), "{matcher}");
            assert!(!diagnostics[0].message.contains("''"), "{matcher}");
        }
    }

    #[test]
    fn test_cc_hk_025_valid_notification_matchers() {
        let valid_matchers = [
            "permission_prompt",
            "idle_prompt",
            "auth_success",
            "auth_storage_failure",
            "elicitation_dialog",
            "elicitation_url_dialog",
            "elicitation_complete",
            "elicitation_response",
            "agent_needs_input",
            "agent_completed",
            "quota_auto_resume_fired",
            "quota_auto_resume_stale",
            "quota_auto_resume_disabled",
            "plugin_notification",
        ];
        for matcher in valid_matchers {
            let content = format!(
                r#"{{
  "hooks": {{
    "Notification": [
      {{
        "matcher": "{}",
        "hooks": [{{ "type": "command", "command": "echo notify" }}]
      }}
    ]
  }}
}}"#,
                matcher
            );
            let raw_value: serde_json::Value = serde_json::from_str(&content).unwrap();
            let path = Path::new(".claude/settings.json");
            let mut diagnostics = Vec::new();

            validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

            assert!(
                diagnostics.is_empty(),
                "Matcher '{}' should be valid for Notification",
                matcher
            );
        }
    }

    #[test]
    fn test_cc_hk_025_invalid_notification_matcher() {
        let content = r#"{
  "hooks": {
    "Notification": [
      {
        "matcher": "unknown_notification",
        "hooks": [{ "type": "command", "command": "echo notify" }]
      }
    ]
  }
}"#;
        let raw_value: serde_json::Value = serde_json::from_str(content).unwrap();
        let path = Path::new(".claude/settings.json");
        let mut diagnostics = Vec::new();

        validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "CC-HK-025");
        assert!(diagnostics[0].message.contains("unknown_notification"));
        assert!(diagnostics[0].message.contains("Notification"));
    }

    #[test]
    fn test_cc_hk_025_valid_setup_and_session_end_matchers() {
        let cases = [
            ("Setup", "init"),
            ("Setup", "maintenance"),
            ("SessionEnd", "clear"),
            ("SessionEnd", "resume"),
            ("SessionEnd", "logout"),
            ("SessionEnd", "prompt_input_exit"),
            ("SessionEnd", "other"),
            ("PreCompact", "manual"),
            ("PostCompact", "auto"),
            ("ConfigChange", "skills"),
            ("InstructionsLoaded", "path_glob_match"),
        ];

        for (event, matcher) in cases {
            let content = format!(
                r#"{{
  "hooks": {{
    "{}": [
      {{
        "matcher": "{}",
        "hooks": [{{ "type": "command", "command": "echo ok" }}]
      }}
    ]
  }}
}}"#,
                event, matcher
            );
            let raw_value: serde_json::Value = serde_json::from_str(&content).unwrap();
            let path = Path::new(".claude/settings.json");
            let mut diagnostics = Vec::new();

            validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

            assert!(
                diagnostics.is_empty(),
                "Matcher '{}' should be valid for {}",
                matcher,
                event
            );
        }
    }

    #[test]
    fn test_cc_hk_025_other_events_not_checked() {
        // Matchers on other events should not trigger CC-HK-025
        let content = r#"{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "arbitrary_value",
        "hooks": [{ "type": "command", "command": "echo hello" }]
      }
    ]
  }
}"#;
        let raw_value: serde_json::Value = serde_json::from_str(content).unwrap();
        let path = Path::new(".claude/settings.json");
        let mut diagnostics = Vec::new();

        validate_cc_hk_025_invalid_matcher_value(&raw_value, path, &mut diagnostics);

        assert!(
            diagnostics.is_empty(),
            "CC-HK-025 should not check PreToolUse matchers"
        );
    }

    // ===== Tilde-path handling (CC-HK-008 false-positive fix) =====

    #[test]
    fn test_is_tilde_user_path_detects_user_form() {
        assert!(is_tilde_user_path("~alice/bin/hook.sh"));
        assert!(is_tilde_user_path("~root/hook.py"));
    }

    #[test]
    fn test_is_tilde_user_path_rejects_bare_home() {
        assert!(!is_tilde_user_path("~"));
        assert!(!is_tilde_user_path("~/.claude/hooks/hook.py"));
        assert!(!is_tilde_user_path("~\\claude\\hooks\\hook.py"));
    }

    #[test]
    fn test_is_tilde_user_path_rejects_non_tilde_prefix() {
        assert!(!is_tilde_user_path("/abs/path"));
        assert!(!is_tilde_user_path("./relative/path"));
        assert!(!is_tilde_user_path("path/with/~tilde/inside"));
    }

    #[test]
    #[cfg(feature = "filesystem")]
    fn test_expand_tilde_prefix_replaces_home() {
        let home = dirs::home_dir().expect("test environment has HOME");
        let home_str = home.display().to_string();

        let expanded = expand_tilde_prefix("~/.claude/hooks/hook.py");
        assert_eq!(expanded, format!("{}/.claude/hooks/hook.py", home_str));

        let bare = expand_tilde_prefix("~");
        assert_eq!(bare, home_str);
    }

    #[test]
    #[cfg(feature = "filesystem")]
    fn test_expand_tilde_prefix_leaves_user_form_untouched() {
        // ~user/... is not expanded - we don't resolve arbitrary user homes.
        assert_eq!(expand_tilde_prefix("~alice/hook.sh"), "~alice/hook.sh");
    }

    #[test]
    fn test_expand_tilde_prefix_leaves_mid_string_tilde_alone() {
        // The shell only special-cases a *leading* tilde; a tilde mid-path
        // is literal. Preserve both to match Claude Code's pass-through
        // semantics.
        assert_eq!(
            expand_tilde_prefix("/opt/x/~backup/hook.sh"),
            "/opt/x/~backup/hook.sh"
        );
        assert_eq!(expand_tilde_prefix("no-tilde"), "no-tilde");
    }

    #[test]
    #[cfg(feature = "filesystem")]
    fn test_has_unresolved_env_vars_skips_resolvable_tilde() {
        // On a machine with HOME, `~/...` is resolvable -> NOT unresolved.
        if dirs::home_dir().is_some() {
            assert!(!has_unresolved_env_vars("~/.claude/hooks/hook.py"));
        }
    }

    #[test]
    fn test_has_unresolved_env_vars_flags_user_form() {
        // `~user/...` is always treated as unresolved: we don't look up
        // arbitrary user home directories. CC-HK-008 will skip these.
        assert!(has_unresolved_env_vars("~alice/.local/bin/hook.sh"));
        assert!(has_unresolved_env_vars("~root/hook.py"));
    }

    #[test]
    fn test_has_unresolved_env_vars_flags_dollar_vars_unchanged() {
        // Regression guard for the existing `$FOO` behavior - must not
        // regress now that the helper also considers `~`.
        assert!(has_unresolved_env_vars("$HOME/.claude/hook.sh"));
        assert!(has_unresolved_env_vars("/opt/$PROJECT/hook.sh"));
        assert!(!has_unresolved_env_vars("$CLAUDE_PROJECT_DIR/hook.sh"));
        assert!(!has_unresolved_env_vars("${CLAUDE_PROJECT_DIR}/hook.sh"));
    }

    #[test]
    #[cfg(feature = "filesystem")]
    fn test_resolve_script_path_expands_tilde() {
        let home = dirs::home_dir().expect("test environment has HOME");
        let resolved = resolve_script_path("~/.claude/hooks/hook.py", Path::new("/workspace"));
        // resolve_script_path returns absolute; compare via PathBuf so we
        // don't hard-code the separator across platforms.
        let expected = home.join(".claude").join("hooks").join("hook.py");
        assert_eq!(resolved, expected);
    }

    #[test]
    fn test_resolve_script_path_leaves_non_tilde_absolute_unchanged() {
        let resolved = resolve_script_path("/usr/local/bin/hook.sh", Path::new("/workspace"));
        assert_eq!(resolved, std::path::PathBuf::from("/usr/local/bin/hook.sh"));
    }

    #[test]
    fn test_resolve_script_path_joins_relative_paths() {
        // Regression guard: relative paths still resolve under project_dir,
        // not under $HOME, after the tilde fix.
        let resolved = resolve_script_path(".claude/hooks/hook.sh", Path::new("/workspace"));
        assert_eq!(
            resolved,
            std::path::PathBuf::from("/workspace/.claude/hooks/hook.sh")
        );
    }
}

#[cfg(test)]
mod notification_pin_tests {
    use super::*;

    #[test]
    fn older_notification_lists_are_the_current_list_minus_the_newer_values() {
        let without = |skip: &[&str]| -> Vec<&str> {
            NOTIFICATION_MATCHERS
                .iter()
                .copied()
                .filter(|value| !skip.contains(value))
                .collect()
        };
        assert_eq!(
            NOTIFICATION_MATCHERS_BEFORE_2_1_288,
            without(&["auth_storage_failure"])
        );
        assert_eq!(
            NOTIFICATION_MATCHERS_BEFORE_2_1_234,
            without(&[
                "auth_storage_failure",
                "quota_auto_resume_fired",
                "quota_auto_resume_stale",
                "quota_auto_resume_disabled",
            ])
        );
    }
}
