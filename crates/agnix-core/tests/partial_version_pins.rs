//! `[tool_versions]` pins that are not full versions.
//!
//! A release line (`0.173`, `1.0`) or a bare major is older than a gate
//! only when every release it can name is older; a pin that cannot be read
//! (`latest`) behaves like no pin. Codex and Grok used to read all of these
//! as "no pin", so a `0.173` Codex pin got the 0.174.0 checks.

use agnix_core::{LintConfig, ValidatorRegistry, validate_content};
use std::path::Path;

fn rules_found(path: &str, content: &str, config: &LintConfig) -> Vec<String> {
    validate_content(
        Path::new(path),
        content,
        config,
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .map(|diagnostic| diagnostic.rule)
    .collect()
}

fn codex_pinned(version: &str) -> LintConfig {
    let mut config = LintConfig::default();
    config.tool_versions_mut().codex = Some(version.to_owned());
    config
}

fn grok_pinned(version: &str) -> LintConfig {
    let mut config = LintConfig::default();
    config.tool_versions_mut().grok_code = Some(version.to_owned());
    config
}

#[test]
fn codex_partial_pins_follow_the_release_line() {
    let unknown = |key: &str, version: &str| {
        rules_found(
            ".codex/config.toml",
            &format!("[features]\n{key} = false\n"),
            &codex_pinned(version),
        )
        .iter()
        .any(|rule| rule == "CDX-CFG-011")
    };
    // Added in 0.174.0.
    for (version, known) in [
        ("0.173", false),
        ("0.172", false),
        ("0.174", true),
        ("0.175", true),
        // `0` can name 0.174.0 and later.
        ("0", true),
        ("latest", true),
    ] {
        assert_eq!(!unknown("statsig_gates", version), known, "{version}");
    }
    // Added in 0.173.0.
    for (version, known) in [
        ("0.172", false),
        ("0.173", true),
        ("0", true),
        ("latest", true),
    ] {
        assert_eq!(!unknown("daemon_updates", version), known, "{version}");
    }
    // In the schema from 0.168.0 through 0.172.0 only: known when the pin
    // names nothing outside that range.
    for (version, known) in [
        ("0.167", false),
        ("0.168", true),
        ("0.170", true),
        ("0.172", true),
        ("0.173", false),
        ("0", false),
        ("latest", false),
    ] {
        assert_eq!(
            !unknown("hosted_search_policy", version),
            known,
            "{version}"
        );
    }
}

#[test]
fn codex_0173_line_does_not_get_the_0174_grant_rule() {
    // CDX-CFG-036 says "Codex fails to load the configuration"; no 0.173
    // release reads the key, so the 0.173 line must not get that report.
    let content = "[mcp_servers.gateway]\nhttp_headers_helper_env_vars = [\"A=B\"]\n";
    for (version, reported) in [
        ("0.173", false),
        ("0.173.0", false),
        ("0.174", true),
        ("0.174.0", true),
        ("0", true),
        ("latest", true),
    ] {
        let found = rules_found(".codex/config.toml", content, &codex_pinned(version));
        assert_eq!(
            found.iter().any(|rule| rule == "CDX-CFG-036"),
            reported,
            "{version}: {found:?}"
        );
        // The older line reports the key it does not read instead.
        assert_eq!(
            found.iter().any(|rule| rule == "CDX-CFG-006"),
            !reported,
            "{version}: {found:?}"
        );
    }
}

#[test]
fn grok_partial_pins_follow_the_release_line() {
    // GRK-HK-004: failClosed arrived in CLI 1.0.71. `1.0` and `1` can name
    // 1.0.71 and later, so the check stays; `0.9` cannot.
    let stop = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"check.sh","failClosed":true}]}]}}"#;
    for (version, checked) in [
        ("1.0.70", false),
        ("0.9", false),
        ("0", false),
        ("1.0.71", true),
        ("1.0", true),
        ("1", true),
        ("2.0", true),
        ("latest", true),
    ] {
        let found = rules_found(".grok/hooks/guard.json", stop, &grok_pinned(version));
        assert_eq!(
            found.iter().any(|rule| rule == "GRK-HK-004"),
            checked,
            "{version}: {found:?}"
        );
    }

    // GRK-MCP-001: headers_helper is read from 1.0.88.
    let helper =
        "[mcp_servers.helper]\nurl = \"https://mcp.example.com/mcp\"\nheaders_helper = 42\n";
    for (version, checked) in [
        ("1.0.87", false),
        ("0.9", false),
        ("1.0", true),
        ("1", true),
        ("latest", true),
    ] {
        let found = rules_found(".grok/config.toml", helper, &grok_pinned(version));
        assert_eq!(
            found.iter().any(|rule| rule == "GRK-MCP-001"),
            checked,
            "{version}: {found:?}"
        );
    }

    // GRK-WF-*: JavaScript workflows arrived in 2.0.5. Every 1.x release is
    // older; `2.0` and `2` can name 2.0.5 and later.
    let workflow = "/**\n * ---\n * name: review\n * model: grok-build\n * ---\n */\nexport default async function survey() {}\n";
    for (version, checked) in [
        ("1.0", false),
        ("1", false),
        ("1.9", false),
        ("2.0.4", false),
        ("2.0.5", true),
        ("2.0", true),
        ("2", true),
        ("latest", true),
    ] {
        let found = rules_found(".grok/workflows/survey.js", workflow, &grok_pinned(version));
        assert_eq!(
            found.iter().any(|rule| rule.starts_with("GRK-WF-")),
            checked,
            "{version}: {found:?}"
        );
    }
}
