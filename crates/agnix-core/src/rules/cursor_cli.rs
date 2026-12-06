//! Cursor CLI configuration and allowlists: CUR-025 (broad allow entries),
//! CUR-026 (keys other than `permissions` in a project file), CUR-027
//! (ignored permissions.json entries) and CUR-039 (invalid CLI config).
//!
//! The Cursor CLI reads `cli-config.json` from its config directory
//! (`CURSOR_CONFIG_DIR`, else `$XDG_CONFIG_HOME/cursor`, else `~/.cursor`) and
//! `.cursor/cli.json` from every directory between the git root and the
//! working directory ("Only permissions can be configured at the project
//! level"), in "Pure JSON format (no comments)". The allowlists live in
//! `permissions.json` (JSONC): the editor reads `~/.cursor/permissions.json`
//! and `<workspace>/.cursor/permissions.json`, the CLI reads only
//! `permissions.json` in its config directory.

use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, DiagnosticLevel},
    rules::config_json::{JsonCx, key_span, node_span},
    schemas::kiro_json::{JsonDialect, JsonNode, closest_name, parse_json_document},
};
use rust_i18n::t;
use std::path::Path;

/// Permission token types of the Cursor CLI (`Shell(...)`, `Read(...)`,
/// `Write(...)`, `WebFetch(...)`, `Mcp(server:tool)`).
const PERMISSION_TYPES: &[&str] = &["Shell", "Read", "Write", "WebFetch", "Mcp"];

/// permissions.json top-level fields. The reference lists `mcpAllowlist`,
/// `terminalAllowlist` and `autoRun` ("All fields are optional. Unknown keys
/// are ignored."); the loaders also read `autoReview` (as
/// `autoReview ?? autoRun`) and the editor's settings loader reads
/// `approvalMode`.
const PERMISSIONS_JSON_FIELDS: &[&str] = &[
    "mcpAllowlist",
    "terminalAllowlist",
    "autoRun",
    "autoReview",
    "approvalMode",
];

/// Fields the CLI looks up with `key.toLowerCase()`. The editor's settings
/// loader and the per-repo file reader use the exact names.
const CASE_INSENSITIVE_FIELDS: &[&str] =
    &["mcpAllowlist", "terminalAllowlist", "autoRun", "autoReview"];

/// Validate `.cursor/cli.json` or `~/.cursor/cli-config.json`.
pub(crate) fn validate_cli_config(
    path: &Path,
    content: &str,
    config: &PerFileLintConfig<'_>,
) -> Vec<Diagnostic> {
    let mut cx = JsonCx::new(path, content, config);
    let project = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("cli.json"));

    let document = match parse_json_document(content, true) {
        Ok(document) => document,
        Err(error) => {
            if cx.enabled("CUR-039") {
                cx.push_at(
                    DiagnosticLevel::Error,
                    "CUR-039",
                    (error.line, error.column),
                    t!("rules.cur_039.parse_error", error = error.message.as_str()),
                    t!("rules.cur_039.suggestion"),
                );
            }
            return cx.diagnostics;
        }
    };
    if let JsonDialect::Jsonc { offset } = document.dialect
        && cx.enabled("CUR-039")
    {
        cx.push(
            DiagnosticLevel::Error,
            "CUR-039",
            (offset, offset + 1),
            t!("rules.cur_039.comments"),
            t!("rules.cur_039.suggestion"),
        );
    }
    let root = &document.root;
    let Some(members) = root.value.as_object() else {
        if cx.enabled("CUR-039") {
            cx.push(
                DiagnosticLevel::Error,
                "CUR-039",
                node_span(root),
                t!("rules.cur_039.not_object"),
                t!("rules.cur_039.suggestion"),
            );
        }
        return cx.diagnostics;
    };

    // The CLI checks a project file against a strict schema whose only key is
    // `permissions` and stops with "Invalid project config at <path>: schema
    // validation failed" for any other key, `version` included.
    if project && cx.enabled("CUR-026") {
        for member in members.iter().filter(|member| member.key != "permissions") {
            cx.push(
                DiagnosticLevel::Error,
                "CUR-026",
                key_span(member),
                t!("rules.cur_026.message", key = member.key.as_str()),
                t!("rules.cur_026.suggestion"),
            );
        }
    }

    let Some(permissions) = root.value.get("permissions") else {
        return cx.diagnostics;
    };
    if permissions.value.value.as_object().is_none() {
        if cx.enabled("CUR-039") {
            cx.push(
                DiagnosticLevel::Error,
                "CUR-039",
                node_span(&permissions.value),
                t!(
                    "rules.cur_039.field_type",
                    field = "permissions",
                    expected = "an object",
                    got = permissions.value.value.type_name()
                ),
                t!("rules.cur_039.suggestion"),
            );
        }
        return cx.diagnostics;
    }
    for list in ["allow", "deny"] {
        let Some(member) = permissions.value.value.get(list) else {
            // The project schema is `{permissions: {allow: string[], deny:
            // string[]}}` with `permissions` alone optional, so a project file
            // that sets `permissions` without one of the lists stops the CLI
            // ("Invalid project config"). The global file is merged over the
            // defaults first, which supplies a missing list.
            if project && cx.enabled("CUR-039") {
                cx.push(
                    DiagnosticLevel::Error,
                    "CUR-039",
                    key_span(permissions),
                    t!("rules.cur_039.missing_list", list = list),
                    t!("rules.cur_039.missing_list_suggestion", list = list),
                );
            }
            continue;
        };
        let field = format!("permissions.{list}");
        let Some(entries) = member.value.value.as_array() else {
            if cx.enabled("CUR-039") {
                cx.push(
                    DiagnosticLevel::Error,
                    "CUR-039",
                    node_span(&member.value),
                    t!(
                        "rules.cur_039.field_type",
                        field = field.as_str(),
                        expected = "an array of strings",
                        got = member.value.value.type_name()
                    ),
                    t!("rules.cur_039.suggestion"),
                );
            }
            continue;
        };
        for entry in entries {
            check_permission_entry(&mut cx, entry, list);
        }
    }
    cx.diagnostics
}

fn check_permission_entry(cx: &mut JsonCx<'_>, entry: &JsonNode, list: &str) {
    let Some(text) = entry.value.as_str() else {
        if cx.enabled("CUR-039") {
            cx.push(
                DiagnosticLevel::Error,
                "CUR-039",
                node_span(entry),
                t!(
                    "rules.cur_039.entry_type",
                    list = list,
                    got = entry.value.type_name()
                ),
                t!("rules.cur_039.suggestion"),
            );
        }
        return;
    };
    let parsed = text
        .split_once('(')
        .and_then(|(kind, rest)| rest.strip_suffix(')').map(|arg| (kind, arg)));
    let Some((kind, argument)) = parsed.filter(|(kind, arg)| {
        PERMISSION_TYPES.contains(kind) && !arg.is_empty() && (*kind != "Mcp" || arg.contains(':'))
    }) else {
        if cx.enabled("CUR-039") {
            let kind = text.split('(').next().unwrap_or(text);
            let suggestion = match closest_name(kind, PERMISSION_TYPES) {
                Some(close) if close != kind => {
                    t!("rules.cur_039.entry_suggestion_close", kind = close)
                }
                _ => t!("rules.cur_039.entry_suggestion"),
            };
            cx.push(
                DiagnosticLevel::Warning,
                "CUR-039",
                node_span(entry),
                t!("rules.cur_039.entry_format", entry = text),
                suggestion,
            );
        }
        return;
    };
    // CUR-025: "Allow fetches from any domain (use with caution)" and "Allow
    // all MCP tools (use with caution)".
    if list == "allow"
        && cx.enabled("CUR-025")
        && ((kind == "WebFetch" && argument.trim() == "*")
            || (kind == "Mcp" && argument.trim() == "*:*"))
    {
        cx.push(
            DiagnosticLevel::Warning,
            "CUR-025",
            node_span(entry),
            t!("rules.cur_025.message", entry = text),
            t!("rules.cur_025.suggestion"),
        );
    }
}

/// Validate `.cursor/permissions.json` or `~/.cursor/permissions.json`.
pub(crate) fn validate_permissions_json(
    path: &Path,
    content: &str,
    config: &PerFileLintConfig<'_>,
) -> Vec<Diagnostic> {
    let mut cx = JsonCx::new(path, content, config);
    if !cx.enabled("CUR-027") && !cx.enabled("CUR-025") {
        return cx.diagnostics;
    }
    // "If neither file is present, both are unparseable, or no file contains a
    // given key, Cursor falls back to the IDE allowlist for that key."
    let document = match parse_json_document(content, true) {
        Ok(document) => document,
        Err(error) => {
            if cx.enabled("CUR-027") {
                cx.push_at(
                    DiagnosticLevel::Warning,
                    "CUR-027",
                    (error.line, error.column),
                    t!("rules.cur_027.parse_error", error = error.message.as_str()),
                    t!("rules.cur_027.parse_error_suggestion"),
                );
            }
            return cx.diagnostics;
        }
    };
    let root = &document.root;
    let Some(members) = root.value.as_object() else {
        if cx.enabled("CUR-027") {
            cx.push(
                DiagnosticLevel::Warning,
                "CUR-027",
                node_span(root),
                t!("rules.cur_027.not_object"),
                t!("rules.cur_027.parse_error_suggestion"),
            );
        }
        return cx.diagnostics;
    };

    for member in members {
        let written = member.key.as_str();
        // `field` is the name the loaders know the key by.
        let field = if PERMISSIONS_JSON_FIELDS.contains(&written) {
            written
        } else if let Some(canonical) = CASE_INSENSITIVE_FIELDS
            .iter()
            .copied()
            .find(|field| field.eq_ignore_ascii_case(written))
        {
            // Read by the CLI in its config directory only, and not by the
            // editor's settings loader or the per-repository reader: a
            // warning, and the entries are still checked.
            if cx.enabled("CUR-027") {
                cx.push(
                    DiagnosticLevel::Warning,
                    "CUR-027",
                    key_span(member),
                    t!(
                        "rules.cur_027.key_case",
                        key = written,
                        canonical = canonical
                    ),
                    t!("rules.cur_027.key_case_suggestion", canonical = canonical),
                );
            }
            canonical
        } else {
            if cx.enabled("CUR-027") {
                let suggestion = match closest_name(written, PERMISSIONS_JSON_FIELDS) {
                    Some(close) => t!("rules.cur_027.unknown_key_suggestion", key = close),
                    None => t!("rules.cur_027.unknown_key_suggestion_none"),
                };
                cx.push(
                    DiagnosticLevel::Warning,
                    "CUR-027",
                    key_span(member),
                    t!("rules.cur_027.unknown_key", key = written),
                    suggestion,
                );
            }
            continue;
        };
        if !matches!(field, "mcpAllowlist" | "terminalAllowlist") {
            continue;
        }
        let key = written;
        let Some(entries) = member.value.value.as_array() else {
            if cx.enabled("CUR-027") {
                cx.push(
                    DiagnosticLevel::Warning,
                    "CUR-027",
                    node_span(&member.value),
                    t!(
                        "rules.cur_027.not_array",
                        key = key,
                        got = member.value.value.type_name()
                    ),
                    t!("rules.cur_027.not_array_suggestion"),
                );
            }
            continue;
        };
        for entry in entries {
            let Some(text) = entry.value.as_str() else {
                if cx.enabled("CUR-027") {
                    cx.push(
                        DiagnosticLevel::Warning,
                        "CUR-027",
                        node_span(entry),
                        t!(
                            "rules.cur_027.non_string",
                            key = key,
                            got = entry.value.type_name()
                        ),
                        t!("rules.cur_027.non_string_suggestion"),
                    );
                }
                continue;
            };
            if field != "mcpAllowlist" {
                continue;
            }
            // "Entries that do not contain a `:` are ignored."
            if !text.contains(':') {
                if cx.enabled("CUR-027") {
                    cx.push(
                        DiagnosticLevel::Warning,
                        "CUR-027",
                        node_span(entry),
                        t!("rules.cur_027.missing_colon", entry = text),
                        t!("rules.cur_027.missing_colon_suggestion", entry = text),
                    );
                }
            } else if text.trim() == "*:*" && cx.enabled("CUR-025") {
                cx.push(
                    DiagnosticLevel::Info,
                    "CUR-025",
                    node_span(entry),
                    t!("rules.cur_025.all_mcp_tools"),
                    t!("rules.cur_025.suggestion"),
                );
            }
        }
    }
    cx.diagnostics
}

#[cfg(test)]
mod tests {
    use crate::config::LintConfig;
    use crate::diagnostics::{Diagnostic, DiagnosticLevel};
    use crate::rules::Validator;
    use crate::rules::cursor::CursorValidator;
    use std::path::Path;

    fn validate(path: &str, content: &str) -> Vec<Diagnostic> {
        CursorValidator.validate(Path::new(path), content, &LintConfig::default())
    }

    fn rule<'a>(diagnostics: &'a [Diagnostic], id: &str) -> Vec<&'a Diagnostic> {
        diagnostics.iter().filter(|d| d.rule == id).collect()
    }

    #[test]
    fn detection() {
        for (path, expected) in [
            (".cursor/cli.json", crate::FileType::CursorCliConfig),
            (
                "/home/u/.cursor/cli-config.json",
                crate::FileType::CursorCliConfig,
            ),
            (
                ".cursor/permissions.json",
                crate::FileType::CursorPermissions,
            ),
            (
                "/home/u/.cursor/permissions.json",
                crate::FileType::CursorPermissions,
            ),
        ] {
            assert_eq!(crate::detect_file_type(Path::new(path)), expected, "{path}");
        }
    }

    #[test]
    fn documented_cli_config_is_clean() {
        let global = r#"{
  "version": 1,
  "editor": { "vimMode": false },
  "approvalMode": "allowlist",
  "permissions": {
    "allow": ["Shell(ls)", "Shell(curl:*)", "Read(src/**/*.ts)", "Write(package.json)", "WebFetch(*.github.com)", "Mcp(datadog:*)"],
    "deny": ["Shell(rm)", "Read(.env*)"]
  }
}"#;
        assert!(validate("/home/u/.cursor/cli-config.json", global).is_empty());
        let project = r#"{ "permissions": { "allow": ["Shell(git)"], "deny": [] } }"#;
        assert!(validate(".cursor/cli.json", project).is_empty());
    }

    #[test]
    fn cur_025_broad_allow_entries() {
        let content = r#"{ "permissions": { "allow": ["WebFetch(*)", "Mcp(*:*)", "Mcp(github:*)"], "deny": ["WebFetch(*)"] } }"#;
        let diagnostics = validate(".cursor/cli.json", content);
        let cur_025 = rule(&diagnostics, "CUR-025");
        assert_eq!(cur_025.len(), 2, "{cur_025:#?}");
        assert!(cur_025.iter().all(|d| d.level == DiagnosticLevel::Warning));

        let permissions = r#"{ "mcpAllowlist": ["*:*", "github:*"] }"#;
        let diagnostics = validate(".cursor/permissions.json", permissions);
        let cur_025 = rule(&diagnostics, "CUR-025");
        assert_eq!(cur_025.len(), 1);
        assert_eq!(cur_025[0].level, DiagnosticLevel::Info);
    }

    #[test]
    fn cur_026_project_file_holds_only_permissions() {
        // A CLI setting, a setting the 2026-10 reference did not list, the
        // version and a key that is no setting at all: the strict project
        // schema refuses each of them.
        let content = "{\n  \"version\": 1,\n  \"editor\": { \"vimMode\": true },\n  \"statusLine\": {},\n  \"notes\": \"shared\",\n  \"permissions\": { \"allow\": [], \"deny\": [] }\n}";
        let diagnostics = validate(".cursor/cli.json", content);
        let cur_026 = rule(&diagnostics, "CUR-026");
        assert_eq!(cur_026.len(), 4, "{cur_026:#?}");
        assert!(cur_026.iter().all(|d| d.level == DiagnosticLevel::Error));
        let mut lines: Vec<_> = cur_026.iter().map(|d| d.line).collect();
        lines.sort_unstable();
        assert_eq!(lines, [2, 3, 4, 5]);
        assert!(cur_026.iter().any(|d| d.message.contains("'version'")));
        assert!(
            cur_026
                .iter()
                .all(|d| d.suggestion.as_deref().unwrap().contains("cli-config.json"))
        );
        // The same keys are fine in the global file.
        assert!(
            rule(
                &validate("/home/u/.cursor/cli-config.json", content),
                "CUR-026"
            )
            .is_empty()
        );

        // Nearest valid project files: permissions alone, and an empty object.
        for valid in [
            r#"{ "permissions": { "allow": ["Shell(git)"], "deny": [] } }"#,
            "{}",
        ] {
            assert!(validate(".cursor/cli.json", valid).is_empty(), "{valid}");
        }
        // The schema key is matched exactly.
        let other_case = r#"{ "Permissions": { "allow": [], "deny": [] } }"#;
        assert_eq!(
            rule(&validate(".cursor/cli.json", other_case), "CUR-026").len(),
            1
        );
    }

    #[test]
    fn cur_039_invalid_cli_config() {
        let comments = "{\n  // allow git\n  \"permissions\": { \"allow\": [\"Shell(git)\"], \"deny\": [] }\n}";
        let diagnostics = validate(".cursor/cli.json", comments);
        let cur_039 = rule(&diagnostics, "CUR-039");
        assert_eq!(cur_039.len(), 1);
        assert_eq!(cur_039[0].line, 2);

        let broken = validate(".cursor/cli.json", "{ \"permissions\": ");
        assert_eq!(rule(&broken, "CUR-039").len(), 1);

        let entries = r#"{ "permissions": { "allow": ["Bash(ls)", "Mcp(github)", 3, "Shell(ls)"], "deny": "Shell(rm)" } }"#;
        let diagnostics = validate(".cursor/cli.json", entries);
        let cur_039 = rule(&diagnostics, "CUR-039");
        assert_eq!(cur_039.len(), 4, "{cur_039:#?}");
        assert!(
            cur_039
                .iter()
                .any(|d| d.suggestion.as_deref().unwrap().contains("Shell"))
        );
    }

    #[test]
    fn cur_039_project_permissions_need_both_lists() {
        // The project schema requires allow and deny once permissions is set.
        for (content, missing) in [
            (
                r#"{ "permissions": { "allow": ["Shell(git)"] } }"#,
                vec!["deny"],
            ),
            (
                r#"{ "permissions": { "deny": ["Shell(rm)"] } }"#,
                vec!["allow"],
            ),
            (r#"{ "permissions": {} }"#, vec!["allow", "deny"]),
            // The schema keys are matched exactly.
            (
                r#"{ "permissions": { "Allow": [], "deny": [] } }"#,
                vec!["allow"],
            ),
        ] {
            let diagnostics = validate(".cursor/cli.json", content);
            let cur_039 = rule(&diagnostics, "CUR-039");
            assert_eq!(cur_039.len(), missing.len(), "{content}: {cur_039:#?}");
            assert_eq!(
                diagnostics.len(),
                missing.len(),
                "{content}: {diagnostics:#?}"
            );
            for (diagnostic, list) in cur_039.iter().zip(&missing) {
                assert_eq!(diagnostic.level, DiagnosticLevel::Error);
                assert!(
                    diagnostic.message.contains(&format!("permissions.{list} ")),
                    "{content}: {}",
                    diagnostic.message
                );
                assert!(
                    diagnostic
                        .suggestion
                        .as_deref()
                        .unwrap()
                        .contains(&format!("\"{list}\": []"))
                );
            }
        }
        // The finding sits on the permissions key.
        let spread = "{\n  \"permissions\": {\n    \"allow\": []\n  }\n}";
        let diagnostics = validate(".cursor/cli.json", spread);
        assert_eq!(rule(&diagnostics, "CUR-039").len(), 1);
        assert_eq!(rule(&diagnostics, "CUR-039")[0].line, 2);

        // Clean: both lists, empty or not; no permissions at all; and the
        // global file, where the CLI fills a missing list from its defaults.
        for content in [
            r#"{ "permissions": { "allow": [], "deny": [] } }"#,
            r#"{ "permissions": { "allow": ["Shell(git)"], "deny": ["Shell(rm)"] } }"#,
            "{}",
        ] {
            assert!(
                validate(".cursor/cli.json", content).is_empty(),
                "{content}"
            );
        }
        for content in [
            r#"{ "permissions": { "allow": ["Shell(git)"] } }"#,
            r#"{ "permissions": { "deny": ["Shell(rm)"] } }"#,
            r#"{ "version": 1, "permissions": {} }"#,
        ] {
            assert!(
                validate("/home/u/.cursor/cli-config.json", content).is_empty(),
                "{content}"
            );
        }
        // A list of the wrong type is reported as that, not as missing.
        let wrong_type = r#"{ "permissions": { "allow": [], "deny": "Shell(rm)" } }"#;
        let diagnostics = validate(".cursor/cli.json", wrong_type);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
        assert!(!diagnostics[0].message.contains("is missing"));
    }

    #[test]
    fn cur_027_ignored_permissions_entries() {
        let content = "{\n  // shared allowlist\n  \"mcpAllowlist\": [\"github:*\", \"linear\", 7],\n  \"terminalAllowlist\": [\"git\", \"npm\",],\n  \"mcpAllowlst\": [\"x:y\"],\n  \"autoRun\": { \"allow_instructions\": [\"Reads are fine.\"] }\n}";
        let diagnostics = validate(".cursor/permissions.json", content);
        let cur_027 = rule(&diagnostics, "CUR-027");
        assert_eq!(cur_027.len(), 3, "{cur_027:#?}");
        assert!(cur_027.iter().all(|d| d.level == DiagnosticLevel::Warning));
        assert!(cur_027.iter().all(|d| d.line == 3 || d.line == 5));
        let typo = cur_027.iter().find(|d| d.line == 5).unwrap();
        assert!(typo.suggestion.as_deref().unwrap().contains("mcpAllowlist"));
        assert_eq!(
            rule(
                &validate(".cursor/permissions.json", "{ \"mcpAllowlist\": "),
                "CUR-027"
            )
            .len(),
            1
        );
    }

    #[test]
    fn cur_027_keys_the_loaders_read() {
        // Every loader reads autoReview before autoRun, and the editor's
        // settings loader reads approvalMode.
        let accepted = r#"{
  "mcpAllowlist": ["github:*"],
  "terminalAllowlist": ["git"],
  "autoReview": { "allow_instructions": ["Reads are fine."], "block_instructions": [] },
  "autoRun": { "allow_instructions": [] },
  "approvalMode": "allowlist"
}"#;
        assert!(validate(".cursor/permissions.json", accepted).is_empty());
        assert!(validate("/home/u/.cursor/permissions.json", accepted).is_empty());

        // The CLI ignores letter case in four keys; the editor's settings
        // loader and the per-repository reader do not: a warning, and the
        // entries are still checked.
        let cased = "{\n  \"mcpallowlist\": [\"github\"],\n  \"TerminalAllowList\": [\"git\"],\n  \"AutoReview\": {},\n  \"autorun\": {}\n}";
        let diagnostics = validate(".cursor/permissions.json", cased);
        let cur_027 = rule(&diagnostics, "CUR-027");
        assert!(
            cur_027.iter().all(|d| d.level == DiagnosticLevel::Warning),
            "{cur_027:#?}"
        );
        let notes: Vec<_> = cur_027
            .iter()
            .filter(|d| d.message.contains("letter case"))
            .collect();
        assert_eq!(notes.len(), 4, "{cur_027:#?}");
        let note = notes.iter().find(|d| d.line == 2).unwrap();
        assert!(note.message.contains("'mcpallowlist'"));
        assert!(
            note.suggestion
                .as_deref()
                .unwrap()
                .contains("'mcpAllowlist'")
        );
        let warnings: Vec<_> = cur_027
            .iter()
            .filter(|d| !d.message.contains("letter case"))
            .collect();
        assert_eq!(warnings.len(), 1, "{cur_027:#?}");
        assert_eq!(warnings[0].line, 2);
        assert!(warnings[0].message.contains("'github'"));

        // Keys no loader reads are still reported: a name that is not a
        // field, approvalMode in another case (only the exact name is read)
        // and a misspelled autoReview.
        let unknown = "{\n  \"allowlist\": [\"git\"],\n  \"approvalmode\": \"allowlist\",\n  \"autoRevew\": {}\n}";
        let diagnostics = validate(".cursor/permissions.json", unknown);
        let cur_027 = rule(&diagnostics, "CUR-027");
        assert_eq!(cur_027.len(), 3, "{cur_027:#?}");
        assert!(cur_027.iter().all(|d| d.level == DiagnosticLevel::Warning));
        let suggestion = |line: usize| {
            cur_027
                .iter()
                .find(|d| d.line == line)
                .and_then(|d| d.suggestion.clone())
                .unwrap()
        };
        assert!(suggestion(3).contains("'approvalMode'"));
        assert!(suggestion(4).contains("'autoReview'"));
        assert!(!suggestion(2).contains("Did you mean"));
    }
}
