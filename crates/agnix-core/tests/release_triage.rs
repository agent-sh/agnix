use agnix_core::{LintConfig, ValidatorRegistry, validate_content};
use std::path::Path;

#[test]
fn codex_features_follow_the_release_that_added_or_removed_them() {
    let registry = ValidatorRegistry::with_defaults();
    for (version, key, recognized) in [
        (None, "daemon_updates", true),
        (Some("0.172.0"), "daemon_updates", false),
        (Some("0.167.0"), "hosted_search_policy", false),
        (Some("0.168.0"), "hosted_search_policy", true),
        (Some("0.172.0"), "hosted_search_policy", true),
        (Some("0.173.0"), "hosted_search_policy", false),
        // The seven flags the tagged rust-v0.174.0 schema adds.
        (None, "code_mode_all_tools_schema", true),
        (Some("0.173.0"), "code_mode_all_tools_schema", false),
        (Some("0.174.0"), "code_mode_all_tools_schema", true),
        (None, "code_mode_mcp_result_dedup", true),
        (Some("0.173.0"), "code_mode_mcp_result_dedup", false),
        (None, "compact_filesystem_context", true),
        (Some("0.173.0"), "compact_filesystem_context", false),
        (None, "defer_image_generation", true),
        (Some("0.173.0"), "defer_image_generation", false),
        (None, "guardian_native_action_framing", true),
        (Some("0.173.0"), "guardian_native_action_framing", false),
        (None, "statsig_gates", true),
        (Some("0.173.0"), "statsig_gates", false),
        (None, "web_search_indexed_default", true),
        (Some("0.173.0"), "web_search_indexed_default", false),
        (Some("rust-v0.174.0"), "web_search_indexed_default", true),
        // rust-v0.175.0 schema additions.
        (None, "pets", true),
        (Some("0.174.0"), "pets", false),
        (Some("0.175.0"), "pets", true),
        (Some("rust-v0.175.0"), "pets_creation", true),
        (Some("0.174.0"), "pets_creation", false),
        (None, "mcp_refresh_reason_telemetry", true),
        (Some("0.174.0"), "mcp_refresh_reason_telemetry", false),
        (Some("0.175"), "defer_environment_context", false),
        (Some("rust-v0.176.0"), "defer_environment_context", true),
        (Some("0.176"), "defer_current_time_tool", false),
        (Some("0.177"), "defer_current_time_tool", true),
        (Some("0.177"), "host_skills_read", false),
        (Some("0.178"), "host_skills_read", true),
    ] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().codex = version.map(str::to_owned);
        let diagnostics = validate_content(
            Path::new(".codex/config.toml"),
            &format!("[features]\n{key} = false\n"),
            &config,
            &registry,
        );
        for rule in ["CDX-CFG-006", "CDX-CFG-011"] {
            assert_eq!(
                diagnostics.iter().any(|d| d.rule == rule),
                !recognized,
                "{version:?} {key} {rule}"
            );
        }
    }
}

#[test]
fn codex_0176_to_0179_loader_boundaries() {
    let registry = ValidatorRegistry::with_defaults();
    let doc = serde_json::json!({
        "mcp_oauth_credentials_store": "disabled",
        "tui": {"close_command_center_on_chat_switch": true, "recap_2026_seen": false}
    });
    for (version, old_store, old_tui) in [
        (Some("0.175.0"), true, true),
        (Some("0.176.0"), false, true),
        (Some("0.178.0"), false, true),
        (Some("rust-v0.179.0"), false, false),
        (None, false, false),
    ] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().codex = version.map(str::to_owned);
        for (file, content) in [
            (".codex/config.toml", toml::to_string(&doc).unwrap()),
            (".codex/config.json", doc.to_string()),
            (".codex/config.yaml", serde_yaml::to_string(&doc).unwrap()),
        ] {
            let findings = validate_content(Path::new(file), &content, &config, &registry);
            assert_eq!(
                findings.iter().any(|d| d.rule == "CDX-CFG-020"),
                old_store,
                "{file} {version:?}"
            );
            assert_eq!(
                findings.iter().filter(|d| d.rule == "CDX-CFG-006").count(),
                if old_tui { 2 } else { 0 },
                "{file} {version:?}"
            );
        }
        let findings = validate_content(
            Path::new("/etc/codex/requirements.toml"),
            "allowed_model_providers = [\"openai\"]\nworkspace_announcements = []\n",
            &config,
            &registry,
        );
        assert_eq!(
            findings.iter().filter(|d| d.rule == "CDX-REQ-001").count(),
            usize::from(old_store) + usize::from(old_tui),
            "{version:?}"
        );
    }
    let findings = validate_content(
        Path::new(".codex/config.toml"),
        "mcp_oauth_credentials_store = \"ephemeral\"\ncli_auth_credentials_store = \"ephemeral\"",
        &LintConfig::default(),
        &registry,
    );
    assert_eq!(
        findings.iter().filter(|d| d.rule == "CDX-CFG-020").count(),
        1
    );
}

#[test]
fn codex_0180_schema_boundaries() {
    // The tagged rust-v0.180.0 schema adds two feature flags and drops
    // `incremental_tools_legacy_gcp`. `ConfigRequirementsToml` gains
    // `workload_grants`.
    let registry = ValidatorRegistry::with_defaults();
    for (version, current) in [
        (Some("rust-v0.179.0"), false),
        (Some("0.179"), false),
        (Some("rust-v0.180.0"), true),
        (Some("0.180"), true),
        (None, true),
    ] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().codex = version.map(str::to_owned);
        for (key, recognized) in [
            ("mcp_direct_call_mixed_output", current),
            ("rollout_image_blobs", current),
            ("incremental_tools_legacy_gcp", !current),
            ("incremental_tools_legacy", true),
        ] {
            let findings = validate_content(
                Path::new(".codex/config.toml"),
                &format!("[features]\n{key} = false\n"),
                &config,
                &registry,
            );
            for rule in ["CDX-CFG-006", "CDX-CFG-011"] {
                assert_eq!(
                    findings.iter().any(|d| d.rule == rule),
                    !recognized,
                    "{version:?} {key} {rule}"
                );
            }
        }
        let findings = validate_content(
            Path::new("/etc/codex/requirements.toml"),
            "[workload_grants]\nroutes = []\n",
            &config,
            &registry,
        );
        assert_eq!(
            findings.iter().any(|d| d.rule == "CDX-REQ-001"),
            !current,
            "{version:?}"
        );
    }
}

#[test]
fn claude_21352_mcp_parameters_and_managed_plugin_redirects() {
    let registry = ValidatorRegistry::with_defaults();
    let content = r#"{"pluginRedirects": {}, "permissions": {
        "allow": ["mcp__github__create_pull_request(repo:acme*)"],
        "deny": ["mcp__github__create_pull_request(repo:acme*)", "mcp__github__search(no_field)"],
        "ask": ["mcp__github__get_issue(owner:me)"]
    }}"#;
    for (version, errors) in [(Some("2.1.351"), 4), (Some("v2.1.352"), 2), (None, 2)] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().claude_code = version.map(str::to_owned);
        for (file, expected_scope) in [
            (".claude/settings.json", 1),
            (".claude/managed-settings.json", 0),
        ] {
            let findings = validate_content(Path::new(file), content, &config, &registry);
            assert_eq!(
                findings.iter().filter(|d| d.rule == "CC-SET-035").count(),
                errors,
                "{version:?} {findings:?}"
            );
            assert_eq!(
                findings.iter().filter(|d| d.rule == "CC-SET-034").count(),
                expected_scope
            );
        }
    }
}

#[test]
fn opencode_identities_require_251_and_an_object() {
    let registry = ValidatorRegistry::with_defaults();
    for (version, invalid) in [
        (Some("1.19.6"), true),
        (Some("2.5.0"), true),
        (Some("2.5.1"), false),
        (Some("2.6.3"), false),
        (None, false),
    ] {
        for (value, bad_type) in [
            (
                r#"{"corp":{"type":"command","name":"Company","command":["login"]}}"#,
                false,
            ),
            ("[]", true),
        ] {
            let findings = validate_content(
                Path::new("opencode.jsonc"),
                &format!(r#"{{"identities":{value}}}"#),
                &opencode_pin(version),
                &registry,
            );
            assert_eq!(
                findings.iter().any(|d| d.rule == "OC-004"),
                invalid || bad_type,
                "{version:?} {findings:?}"
            );
        }
    }
}

#[test]
fn codex_0174_accepts_tagged_schema_additions() {
    // The tagged rust-v0.174.0 schema adds tui.default_cloud_environments
    // and mcp_servers.<name>.http_headers_helper_env_vars, and lets
    // features.send_message_to_user_async be a table. A 0.173.0 pin still
    // reports the two keys that release does not read. The list is empty
    // because this is a project config, where Codex rejects a non-empty one
    // (CDX-CFG-036).
    let value = serde_json::json!({
        "features": {
            "send_message_to_user_async": {
                "root_agent": true,
                "subagents": true,
                "direct_only": false
            }
        },
        "tui": {"default_cloud_environments": {"/work/app": {"user@host": "env_123"}}},
        "mcp_servers": {
            "docs": {
                "url": "https://mcp.example.com/mcp",
                "http_headers_helper": "/usr/local/bin/mcp-headers",
                "http_headers_helper_env_vars": []
            }
        }
    });
    let registry = ValidatorRegistry::with_defaults();
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        for version in [None, Some("0.174.0")] {
            let mut config = LintConfig::default();
            config.tool_versions_mut().codex = version.map(str::to_owned);
            let diagnostics = validate_content(Path::new(file), &content, &config, &registry);
            assert!(
                diagnostics.is_empty(),
                "{file} {version:?}: {diagnostics:?}"
            );
        }
        let mut config = LintConfig::default();
        config.tool_versions_mut().codex = Some("0.173.0".to_owned());
        let diagnostics = validate_content(Path::new(file), &content, &config, &registry);
        let mut unknown: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006")
            .map(|d| d.message.as_str())
            .collect();
        unknown.sort_unstable();
        assert_eq!(unknown.len(), 2, "{file}: {diagnostics:?}");
        assert!(
            unknown[0].contains("mcp_servers.docs.http_headers_helper_env_vars"),
            "{file}: {unknown:?}"
        );
        assert!(
            unknown[1].contains("tui.default_cloud_environments"),
            "{file}: {unknown:?}"
        );
    }
}

#[test]
fn codex_0175_accepts_tagged_schema_additions() {
    let registry = ValidatorRegistry::with_defaults();
    let value = serde_json::json!({
        "features": {"pets": false, "pets_creation": false, "mcp_refresh_reason_telemetry": false},
        "tui": {"max_conversation_width": 100}
    });
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        for version in [None, Some("0.175.0"), Some("rust-v0.175.0")] {
            let mut config = LintConfig::default();
            config.tool_versions_mut().codex = version.map(str::to_owned);
            let diagnostics = validate_content(Path::new(file), &content, &config, &registry);
            assert!(
                diagnostics.iter().all(|d| d.rule != "CDX-CFG-006"),
                "{file} {version:?}: {diagnostics:?}"
            );
        }
        let mut config = LintConfig::default();
        config.tool_versions_mut().codex = Some("0.174.0".to_owned());
        let diagnostics = validate_content(Path::new(file), &content, &config, &registry);
        let unknown: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006")
            .map(|d| d.message.as_str())
            .collect();
        assert_eq!(unknown.len(), 4, "{file}: {diagnostics:?}");
    }

    let requirements = "allow_local = true\n";
    for version in [None, Some("0.175.0")] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().codex = version.map(str::to_owned);
        let diagnostics = validate_content(
            Path::new("/etc/codex/requirements.toml"),
            requirements,
            &config,
            &registry,
        );
        assert!(
            diagnostics.iter().all(|d| d.rule != "CDX-REQ-001"),
            "{version:?}: {diagnostics:?}"
        );
    }
    let mut old = LintConfig::default();
    old.tool_versions_mut().codex = Some("0.174.0".to_owned());
    let diagnostics = validate_content(
        Path::new("/etc/codex/requirements.toml"),
        requirements,
        &old,
        &registry,
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "CDX-REQ-001"),
        "{diagnostics:?}"
    );
}

#[test]
fn codex_accepts_schema_keys_missed_by_earlier_reviews() {
    // In the tagged schema since rust-v0.171.0 (absent from rust-v0.170.0):
    // the root [code_mode], [responses] and [rollout_trace] tables and
    // permissions.<profile>.network.transparent_tcp. `mxc` has been a
    // windows.sandbox value in every tagged schema checked from
    // rust-v0.160.0. A misspelled table is still reported.
    let value = serde_json::json!({
        "code_mode": {"heartbeat_interval_s": 5},
        "responses": {"process_mode": "streaming"},
        "rollout_trace": {"max_bytes": 1048576, "max_payload_bytes": 65536},
        "features": {"network_proxy": true},
        "permissions": {"dev": {"network": {"enabled": true, "transparent_tcp": true}}},
        "windows": {"sandbox": "mxc"}
    });
    let registry = ValidatorRegistry::with_defaults();
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        let diagnostics =
            validate_content(Path::new(file), &content, &LintConfig::default(), &registry);
        assert!(diagnostics.is_empty(), "{file}: {diagnostics:?}");
    }
    for (file, content, rule) in [
        (
            ".codex/config.toml",
            "[rollout_traces]\nmax_bytes = 1\n",
            "CDX-004",
        ),
        (
            ".codex/config.json",
            r#"{"rollout_traces": {"max_bytes": 1}}"#,
            "CDX-CFG-006",
        ),
    ] {
        let diagnostics =
            validate_content(Path::new(file), content, &LintConfig::default(), &registry);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.rule == rule && d.message.contains("rollout_traces")),
            "{file}: {diagnostics:?}"
        );
    }
}

#[test]
fn kiro_371_loads_skill_with_invalid_yaml_and_keeps_typed_field_errors() {
    let registry = ValidatorRegistry::with_defaults();
    let invalid_yaml =
        "---\nname: demo\ndescription: A demo\nargument-hint: [pr] [base]\n---\nUse this skill.\n";
    let invalid_metadata =
        "---\nname: demo\ndescription: A demo\nmetadata: 4\n---\nUse this skill.\n";
    let kiro = Path::new(".kiro/skills/demo/SKILL.md");
    let generic = Path::new("skills/demo/SKILL.md");
    for (path, version, content, expected) in [
        (
            kiro,
            Some("3.7.0"),
            invalid_yaml,
            agnix_core::DiagnosticLevel::Error,
        ),
        (
            kiro,
            Some("3.7.1"),
            invalid_yaml,
            agnix_core::DiagnosticLevel::Warning,
        ),
        (
            kiro,
            None,
            invalid_yaml,
            agnix_core::DiagnosticLevel::Warning,
        ),
        (
            kiro,
            Some("3.8.0"),
            invalid_metadata,
            agnix_core::DiagnosticLevel::Error,
        ),
        (
            generic,
            None,
            invalid_yaml,
            agnix_core::DiagnosticLevel::Error,
        ),
    ] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().kiro = version.map(str::to_owned);
        let diagnostics = validate_content(path, content, &config, &registry);
        let diagnostic = diagnostics.iter().find(|d| d.rule == "AS-016").unwrap();
        assert_eq!(diagnostic.level, expected, "{path:?} {version:?}");
    }
}

#[cfg(unix)]
#[test]
fn kiro_371_skips_linked_power_skills_outside_the_package() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let power = temp.path().join("powers/demo");
    std::fs::create_dir_all(&power).unwrap();
    let manifest =
        r#"{"$schema":"https://agent-plugins.org/schemas/1.0.0/plugin.schema.json","name":"demo"}"#;
    let path = power.join("plugin.json");
    std::fs::write(&path, manifest).unwrap();
    let registry = ValidatorRegistry::with_defaults();
    for (dir, duplicate) in [
        (temp.path().join("elsewhere"), false),
        (power.join("actual"), true),
    ] {
        for name in ["first", "second"] {
            std::fs::create_dir_all(dir.join(name)).unwrap();
            std::fs::write(
                dir.join(name).join("SKILL.md"),
                "---\nname: same\ndescription: A demo\n---\nBody\n",
            )
            .unwrap();
        }
        let link = power.join("skills");
        symlink(&dir, &link).unwrap();
        let mut config = LintConfig::default();
        config.tool_versions_mut().kiro = Some("3.7.1".into());
        let diagnostics = validate_content(&path, manifest, &config, &registry);
        assert_eq!(
            diagnostics
                .iter()
                .any(|d| d.rule == "KR-PW-014" && d.message.contains("only")),
            duplicate,
            "{diagnostics:?}"
        );
        std::fs::remove_file(link).unwrap();
    }
}

#[test]
fn kiro_371_reads_the_shared_skill_unless_its_native_copy_wins() {
    use agnix_core::{DiagnosticLevel, config::TargetTool};
    let root = tempfile::tempdir().unwrap();
    let shared = root.path().join(".agents/skills/demo/SKILL.md");
    let native = root.path().join(".kiro/skills/demo/SKILL.md");
    let text =
        "---\nname: demo\ndescription: Example\nargument-hint: [pr] [base]\n---\nUse this skill.\n";
    std::fs::create_dir_all(shared.parent().unwrap()).unwrap();
    std::fs::write(&shared, text).unwrap();
    let registry = ValidatorRegistry::with_defaults();
    for overlap in [false, true] {
        if overlap {
            std::fs::create_dir_all(native.parent().unwrap()).unwrap();
            std::fs::write(
                &native,
                "---\nname: demo\ndescription: Native demo\n---\nBody\n",
            )
            .unwrap();
        }
        for (version, expected) in [
            ("3.7.0", DiagnosticLevel::Error),
            (
                "3.7.1",
                if overlap {
                    DiagnosticLevel::Error
                } else {
                    DiagnosticLevel::Warning
                },
            ),
        ] {
            for tool_list in [false, true] {
                let mut config = LintConfig::default();
                config.set_root_dir(root.path().to_path_buf());
                config.tool_versions_mut().kiro = Some(version.into());
                if tool_list {
                    config.set_tools(vec!["kiro".into()]);
                } else {
                    config.set_target(TargetTool::Kiro);
                }
                let diagnostics = validate_content(&shared, text, &config, &registry);
                let diagnostic = diagnostics.iter().find(|d| d.rule == "AS-016").unwrap();
                assert_eq!(diagnostic.level, expected, "{version} overlap={overlap}");
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn kiro_371_skips_a_power_mcp_link_outside_the_power() {
    let fixture = tempfile::tempdir().unwrap();
    let power = fixture.path().join("sample-power");
    std::fs::create_dir(&power).unwrap();
    std::fs::write(fixture.path().join("servers.json"), r#"{"mcpServers":{}}"#).unwrap();
    std::os::unix::fs::symlink("../servers.json", power.join("mcp.json")).unwrap();
    let registry = ValidatorRegistry::with_defaults();
    for (version, skipped) in [("3.7.0", false), ("3.7.1", true)] {
        let mut config = LintConfig::default();
        config.tool_versions_mut().kiro = Some(version.into());
        let diagnostics = validate_content(
            &power.join("POWER.md"),
            "---\nname: demo\ndisplayName: Demo\ndescription: Sample power\n---\n# Demo\n",
            &config,
            &registry,
        );
        assert_eq!(
            diagnostics
                .iter()
                .any(|d| d.rule == "KR-PW-004" && d.message.contains("outside")),
            skipped,
            "{version}: {diagnostics:?}"
        );
    }
    std::fs::write(power.join("local.json"), r#"{"mcpServers":{}}"#).unwrap();
    std::fs::remove_file(power.join("mcp.json")).unwrap();
    std::os::unix::fs::symlink("local.json", power.join("mcp.json")).unwrap();
    let diagnostics = validate_content(
        &power.join("POWER.md"),
        "---\nname: demo\n---\n",
        &LintConfig::default(),
        &registry,
    );
    assert!(!diagnostics.iter().any(|d| d.rule == "KR-PW-004"));
}

fn opencode_pin(version: Option<&str>) -> LintConfig {
    LintConfig::builder()
        .tool_versions(agnix_core::config::ToolVersions {
            opencode: version.map(str::to_owned),
            ..Default::default()
        })
        .build()
        .unwrap()
}

#[test]
fn opencode_243_resolves_markdown_agent_names_in_configs_and_diagnostics() {
    let project = tempfile::tempdir().unwrap();
    let agent_dir = project.path().join(".opencode/agents/team");
    std::fs::create_dir_all(&agent_dir).unwrap();
    let agent = agent_dir.join("reviewer.md");
    let text = "---\nname: release-review\nmode: subagent\n---\nReview the next release.\n";
    std::fs::write(&agent, text.replace("mode: subagent", "mode: primary")).unwrap();
    let registry = ValidatorRegistry::with_defaults();
    for (version, effective, other) in [
        (None, "release-review", "team/reviewer"),
        (Some("v2.4.3"), "release-review", "team/reviewer"),
        (Some("2.4.2"), "team/reviewer", "release-review"),
        (Some("1.19.6"), "release-review", "team/reviewer"),
    ] {
        let config = opencode_pin(version);
        for (id, warned) in [(effective, false), (other, true)] {
            let root = project.path().join("opencode.jsonc");
            let content = serde_json::json!({"default_agent": id}).to_string();
            let diags = validate_content(&root, &content, &config, &registry);
            assert_eq!(
                diags.iter().any(|d| d.rule == "OC-CFG-004"),
                warned,
                "{version:?} {id}: {diags:?}"
            );
        }
        let diags = validate_content(&agent, text, &config, &registry);
        assert!(
            diags
                .iter()
                .any(|d| d.rule == "OC-AG-010" && d.message.contains(effective)),
            "{version:?}: {diags:?}"
        );
    }
    let config = opencode_pin(Some("2.4.3"));
    for (name, warned) in [("build", false), ("42", true)] {
        let text = format!("---\nname: {name}\nmode: subagent\n---\nReview changes.\n");
        let diags = validate_content(&agent, &text, &config, &registry);
        assert_eq!(
            diags.iter().any(|d| d.rule == "OC-AG-010"),
            warned,
            "{name}: {diags:?}"
        );
    }
}

#[test]
fn opencode_243_accepts_only_the_migrated_legacy_oauth_aliases() {
    let registry = ValidatorRegistry::with_defaults();
    let oauth = serde_json::json!({
        "client_id":"{env:ID}", "client_secret":"{env:SECRET}",
        "callback_port":19876, "redirect_uri":"http://localhost/callback"
    });
    let validate = |version: Option<&str>, fields: &serde_json::Value| {
        let content = serde_json::json!({"mcp":{"docs":{"type":"remote","url":"https://example.org/mcp","oauth":fields}}});
        validate_content(
            Path::new("opencode.json"),
            &content.to_string(),
            &opencode_pin(version),
            &registry,
        )
    };
    for (pin, count) in [
        (None, 0),
        (Some("2.4.3"), 0),
        (Some("2.4.2"), 4),
        (Some("1.19.6"), 4),
    ] {
        let diags = validate(pin, &oauth);
        assert_eq!(
            diags.iter().filter(|d| d.rule == "OC-CFG-012").count(),
            count,
            "{pin:?}: {diags:?}"
        );
    }
    for (fields, count) in [
        (
            serde_json::json!({"auth_server_metadata_url":"https://example.org/metadata"}),
            1,
        ),
        (serde_json::json!({"callback_port":0}), 1),
        (
            serde_json::json!({"callbackPort":19876,"callback_port":"ignored"}),
            0,
        ),
        (
            serde_json::json!({"callbackPort":"invalid","callback_port":19876}),
            1,
        ),
    ] {
        let diags = validate(Some("2.4.3"), &fields);
        assert_eq!(
            diags.iter().filter(|d| d.rule == "OC-CFG-012").count(),
            count,
            "{fields}: {diags:?}"
        );
    }
    for (fields, warns) in [
        (
            serde_json::json!({"clientId": "active", "client_id": "$IGNORED"}),
            false,
        ),
        (
            serde_json::json!({"clientId": "$ACTIVE", "client_id": "ignored"}),
            true,
        ),
    ] {
        let diags = validate(Some("2.4.3"), &fields);
        assert_eq!(
            diags.iter().any(|d| d.rule == "OC-CFG-015"),
            warns,
            "{fields}: {diags:?}"
        );
    }
}

#[test]
fn opencode_markdown_names_follow_each_loader() {
    let project = tempfile::tempdir().unwrap();
    let agents = project.path().join(".opencode/agents");
    std::fs::create_dir_all(&agents).unwrap();
    let registry = ValidatorRegistry::with_defaults();
    for (version, fields, expected, unexpected) in [
        (
            Some("2.4.3"),
            "name: named\ndescription: Fix: release builds\n  on all runners",
            "named",
            "reader",
        ),
        (
            Some("2.4.3"),
            "name: [Review] code",
            "[Review] code",
            "reader",
        ),
        (
            Some("2.4.3"),
            "description: [Review] code",
            "reader",
            "missing",
        ),
        (Some("2.4.3"), "name: 42", "reader", "42"),
        (Some("1.19.6"), "name: 42", "42", "reader"),
        (None, "name: 42", "42", "missing"),
        (None, "name: 42", "reader", "missing"),
    ] {
        let agent = agents.join("reader.md");
        let text = format!("---\n{fields}\nmode: invalid\n---\nAgent\n");
        std::fs::write(&agent, text.replace("mode: invalid", "mode: primary")).unwrap();
        let config = opencode_pin(version);
        for (id, exists) in [(expected, true), (unexpected, false)] {
            let content = serde_json::json!({"default_agent": id}).to_string();
            let diags = validate_content(
                &project.path().join("opencode.json"),
                &content,
                &config,
                &registry,
            );
            assert_eq!(
                diags.iter().any(|d| d.rule == "OC-CFG-004"),
                !exists,
                "{version:?}/{fields}/{id}: {diags:?}"
            );
        }
        if version.is_some() {
            let diags = validate_content(&agent, &text, &config, &registry);
            assert!(
                diags
                    .iter()
                    .any(|d| d.rule == "OC-AG-001" && d.message.contains(expected)),
                "{version:?}/{fields}: {diags:?}"
            );
        }
    }
}

#[test]
fn opencode_v1_rejects_a_prose_tag_without_a_colon() {
    let text = "---\nname: [Review] code\nmode: invalid\n---\nAgent\n";
    let diags = validate_content(
        Path::new(".opencode/agents/reader.md"),
        text,
        &opencode_pin(Some("1.19.6")),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(!diags.iter().any(|d| d.rule == "OC-AG-001"), "{diags:?}");
}

#[test]
fn opencode_243_matches_agent_and_mode_discovery_patterns() {
    let project = tempfile::tempdir().unwrap();
    let dir = project.path().join(".opencode");
    for (path, frontmatter) in [
        ("agents/team/plain.md", "mode: primary"),
        ("agents/team/numeric.md", "name: 42"),
        ("agent/helper.md", "name: singular-agent"),
        ("modes/old.md", "name: direct-mode"),
        ("modes/nested/old.md", "name: nested-mode"),
        ("agents/node_modules/pkg/agent.md", "name: dependency-agent"),
    ] {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("---\n{frontmatter}\n---\nAgent\n")).unwrap();
    }
    let config = opencode_pin(Some("2.4.3"));
    let registry = ValidatorRegistry::with_defaults();
    for (id, exists) in [
        ("team/plain", true),
        ("team/numeric", true),
        ("singular-agent", true),
        ("direct-mode", true),
        ("nested-mode", false),
        ("dependency-agent", false),
    ] {
        let content = serde_json::json!({"default_agent": id}).to_string();
        let diags = validate_content(&dir.join("opencode.json"), &content, &config, &registry);
        assert_eq!(
            diags.iter().any(|d| d.rule == "OC-CFG-004"),
            !exists,
            "{id}: {diags:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn opencode_243_preserves_agent_ids_under_symlinks() {
    use std::os::unix::fs::symlink;
    let project = tempfile::tempdir().unwrap();
    let config_dir = project.path().join(".opencode");
    let agents = project.path().join("agents-source");
    let shared = project.path().join("shared");
    for dir in [&config_dir, &agents, &shared] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(shared.join("plain.md"), "Agent\n").unwrap();
    std::fs::write(shared.join("named.md"), "---\nname: explicit\n---\nAgent\n").unwrap();
    symlink(&agents, config_dir.join("agents")).unwrap();
    symlink(shared.join("plain.md"), agents.join("reader.md")).unwrap();
    symlink(shared.join("named.md"), agents.join("alternate.md")).unwrap();
    symlink(&shared, agents.join("first")).unwrap();
    symlink(&shared, agents.join("second")).unwrap();
    symlink(&agents, shared.join("back")).unwrap();
    let registry = ValidatorRegistry::with_defaults();
    for (pin, id, exists) in [
        ("2.4.3", "reader", true),
        ("2.4.3", "explicit", true),
        ("2.4.3", "alternate", false),
        ("2.4.3", "first/plain", true),
        ("2.4.3", "second/plain", true),
        ("2.4.3", "missing", false),
        ("2.4.2", "alternate", true),
    ] {
        let content = serde_json::json!({"default_agent": id}).to_string();
        let diags = validate_content(
            &config_dir.join("opencode.json"),
            &content,
            &opencode_pin(Some(pin)),
            &registry,
        );
        assert_eq!(
            diags.iter().any(|d| d.rule == "OC-CFG-004"),
            !exists,
            "{pin} {id}: {diags:?}"
        );
    }
}

#[test]
fn codex_0166_accepts_tagged_features_in_root_and_profiles() {
    let features = serde_json::json!({
        "app_server_websocket_compression": true,
        "critical_path_timing": true,
        "executor_capability_discovery_v2": true,
        "guardian_native_multi_agent_history": false,
        "mcp_connection_sharing": true,
        "mcp_tool_list_changed": true,
        "multi_env_copy_file": true,
        "omit_skill_descriptions": true,
        "plugin_discovery_prefetch": false,
        "runtime_agent_instances": {"enabled": true},
        "simplified_selection_hints": true,
        "skill_catalog_deltas": true,
        "subagent_thread_environments": true,
        "untrusted_as_tool_output": true,
        "wake_on_agent_messages": true
    });
    let value =
        serde_json::json!({"features":features,"profiles":{"review":{"features":features}}});
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        let diagnostics = validate_content(
            Path::new(file),
            &content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        // The schema retains inline profiles for compatibility, while
        // CDX-APP-003 still advises migrating them to standalone files.
        assert!(
            diagnostics.iter().all(|d| d.rule == "CDX-APP-003"),
            "{file}: {diagnostics:?}"
        );
    }
}

#[test]
fn codex_0167_accepts_tagged_feature_flags_in_all_config_formats() {
    // rust-v0.167.0 added seven of these flags to config.schema.json and
    // rust-v0.167.2 added incremental_tools_legacy_gcp (the flat-bool opt-out
    // for incremental tool updates on Google Cloud Vertex AI); the 0.167
    // releases never name the other eight in their notes, so the known-flag
    // set behind CDX-CFG-011 is reconciled against the tagged schemas. The
    // pin matters: rust-v0.180.0 drops incremental_tools_legacy_gcp.
    let mut config = LintConfig::default();
    config.tool_versions_mut().codex = Some("0.167.2".to_string());
    let features = serde_json::json!({
        "apps_early_resource_discovery": true,
        "code_mode_host_output_truncation": true,
        "gcp_setup_wizard": false,
        "incremental_exec_tools": true,
        "incremental_tools_legacy": false,
        "incremental_tools_legacy_gcp": false,
        "interrupt_on_cancel": true,
        "suppress_model_change_announcements": true,
        "tui_extensions_statusline": true
    });
    let value = serde_json::json!({"features": features});
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        let diagnostics = validate_content(
            Path::new(file),
            &content,
            &config,
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{file}: {diagnostics:?}");
    }
}

#[test]
fn codex_0169_accepts_tagged_feature_flags_and_tui_keys() {
    // The tagged rust-v0.168.0 schema adds nine [features] flags and removes
    // both incremental_tools_legacy names; rust-v0.169.0 adds three more,
    // restores both legacy names, and the Tui definition gains
    // collapse_turn_details, default_hosts and sidebar_width_percent. None are
    // named in the release notes, so the allowlists behind CDX-CFG-011 and
    // CDX-CFG-006 are reconciled against the tagged schemas.
    let features = serde_json::json!({
        "agent_message_board_mcp": true,
        "async_compaction_root_only": true,
        "cli_resume_account_check": true,
        "command_sessions_world_state": true,
        "daybreak_program_propagation": true,
        "gateway_setup_wizard": false,
        "guardian_denial_reconsideration": true,
        "guardian_include_additional_context": true,
        "hosted_search_policy": true,
        "image_generation_animation": true,
        "incremental_tools_legacy": false,
        "incremental_tools_legacy_gcp": false,
        "mcp_lazy_stdio_startup": true,
        "tui_workspace": true
    });
    let tui = serde_json::json!({
        "collapse_turn_details": true,
        "default_hosts": "example.internal",
        "sidebar_width_percent": 25
    });
    let value = serde_json::json!({"features": features, "tui": tui});
    let mut config = LintConfig::default();
    config.tool_versions_mut().codex = Some("0.169.0".to_string());
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        let diagnostics = validate_content(
            Path::new(file),
            &content,
            &config,
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{file}: {diagnostics:?}");
    }
}

#[test]
fn codex_0171_accepts_tagged_feature_flags_and_tui_key() {
    // The tagged rust-v0.170.0 schema adds multi_environment_mcp to
    // [features]; rust-v0.171.0 adds eight more flags plus the
    // tui.status_line_provider preference. None are named in the release
    // notes, so the allowlists behind CDX-CFG-011 and CDX-CFG-006 are
    // reconciled against the tagged schemas.
    let features = serde_json::json!({
        "catalog_apps_instructions": true,
        "file_backed_tool_audio": true,
        "guardian_nested_approval_context": true,
        "mcp_shared_repl_cwd": true,
        "multi_environment_mcp": true,
        "per_environment_context": true,
        "restored_history_prewarm": true,
        "safe_image_decoder": true,
        "utc_environment_date": true
    });
    let tui = serde_json::json!({"status_line_provider": "builtin"});
    let value = serde_json::json!({"features": features, "tui": tui});
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        let diagnostics = validate_content(
            Path::new(file),
            &content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{file}: {diagnostics:?}");
    }
}

#[test]
fn grok_1_0_89_accepts_changelog_reconciled_config_surfaces() {
    // 1.0.79 adds `/vim-mode all` (keys.vim = "all"), 1.0.82 the `minimal`
    // built-in sandbox profile, 1.0.88 the MCP `headers_helper` command
    // (x.ai changelog). The reconciled contract accepts all three.
    let diagnostics = validate_content(
        Path::new(".grok/config.toml"),
        "[mcp_servers.helper]\nurl = \"https://mcp.example.com/mcp\"\nheaders_helper = \"get-headers.sh\"\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");

    // keys.vim = "all" no longer violates the enum (GRK-CFG-003); the
    // project-file warning for the [keys] section (GRK-CFG-002) is expected.
    for vim in ["all", "nav", "off"] {
        let diagnostics = validate_content(
            Path::new(".grok/config.toml"),
            &format!("[keys]\nvim = \"{vim}\"\n"),
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            !diagnostics.iter().any(|d| d.rule == "GRK-CFG-003"),
            "{vim}: {diagnostics:?}"
        );
    }
    let diagnostics = validate_content(
        Path::new(".grok/config.toml"),
        "[keys]\nvim = \"bogus\"\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "GRK-CFG-003"),
        "{diagnostics:?}"
    );

    // A wrong-typed headers_helper is GRK-MCP-001's finding, and a custom
    // sandbox profile can no longer redefine the 1.0.82 `minimal` built-in.
    let diagnostics = validate_content(
        Path::new(".grok/config.toml"),
        "[mcp_servers.helper]\nurl = \"https://mcp.example.com/mcp\"\nheaders_helper = 42\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "GRK-MCP-001"),
        "{diagnostics:?}"
    );
    let diagnostics = validate_content(
        Path::new(".grok/sandbox.toml"),
        "[profiles.minimal]\nextends = \"workspace\"\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "GRK-SBX-001"),
        "{diagnostics:?}"
    );
}

#[test]
fn grok_version_pins_gate_the_1_0_82_minimal_sandbox_builtin() {
    // GRK-SBX-001: `minimal` is a builtin only from 1.0.82 (x.ai
    // changelog). A pin below 1.0.82 may still define a custom
    // `profiles.minimal`; 1.0.82 and later (and unpinned files, checked
    // against the latest release) reserve the name.
    fn pinned(version: &str) -> LintConfig {
        LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                grok_code: Some(version.to_string()),
                ..Default::default()
            })
            .build()
            .unwrap()
    }
    let sandbox = "[profiles.minimal]\nextends = \"workspace\"\n";
    for version in ["1.0.81", "1.0.77"] {
        let diagnostics = validate_content(
            Path::new(".grok/sandbox.toml"),
            sandbox,
            &pinned(version),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            !diagnostics.iter().any(|d| d.rule == "GRK-SBX-001"),
            "{version}: {diagnostics:?}"
        );
    }
    for version in ["1.0.82", "1.0.89"] {
        let diagnostics = validate_content(
            Path::new(".grok/sandbox.toml"),
            sandbox,
            &pinned(version),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            diagnostics.iter().any(|d| d.rule == "GRK-SBX-001"),
            "{version}: {diagnostics:?}"
        );
    }
    // The pre-1.0.82 builtins stay reserved whatever the pin.
    for version in ["1.0.77", "1.0.82"] {
        let diagnostics = validate_content(
            Path::new(".grok/sandbox.toml"),
            "[profiles.strict]\nextends = \"workspace\"\n",
            &pinned(version),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            diagnostics.iter().any(|d| d.rule == "GRK-SBX-001"),
            "{version}: {diagnostics:?}"
        );
    }
}

#[test]
fn grok_version_pins_gate_the_1_0_88_headers_helper_field() {
    // GRK-MCP-001: `headers_helper` is read only from 1.0.88 (x.ai
    // changelog). A pin below 1.0.88 does not read the field, so any
    // value keeps the unknown-field treatment; 1.0.88 and later (and
    // unpinned files) require the documented string type.
    fn pinned(version: &str) -> LintConfig {
        LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                grok_code: Some(version.to_string()),
                ..Default::default()
            })
            .build()
            .unwrap()
    }
    let wrong_type =
        "[mcp_servers.helper]\nurl = \"https://mcp.example.com/mcp\"\nheaders_helper = 42\n";
    for version in ["1.0.87", "1.0.82"] {
        let diagnostics = validate_content(
            Path::new(".grok/config.toml"),
            wrong_type,
            &pinned(version),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            !diagnostics.iter().any(|d| d.rule == "GRK-MCP-001"),
            "{version}: {diagnostics:?}"
        );
    }
    for version in ["1.0.88", "1.0.89"] {
        let diagnostics = validate_content(
            Path::new(".grok/config.toml"),
            wrong_type,
            &pinned(version),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            diagnostics.iter().any(|d| d.rule == "GRK-MCP-001"),
            "{version}: {diagnostics:?}"
        );
    }
    // The documented string form passes on both sides of the boundary.
    for version in ["1.0.87", "1.0.88"] {
        let diagnostics = validate_content(
            Path::new(".grok/config.toml"),
            "[mcp_servers.helper]\nurl = \"https://mcp.example.com/mcp\"\nheaders_helper = \"get-headers.sh\"\n",
            &pinned(version),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{version}: {diagnostics:?}");
    }
}

#[test]
fn opencode_223_accepts_separate_managed_policy_actions() {
    for version in [None, Some("2.2.3")] {
        let config = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                opencode: version.map(str::to_string),
                ..Default::default()
            })
            .build()
            .unwrap();
        for field in ["policies", "experimental"] {
            let policies = serde_json::json!([
                {"action":"integration.connect","resource":"github","effect":"allow"},
                {"action":"integration.use","resource":"github#work","effect":"deny"},
                {"action":"mcp.use","resource":"docs","effect":"deny"},
                {"action":"skill.use","resource":"review","effect":"allow"},
                {"action":"plugin.use","resource":"npm:plugin","effect":"deny"}
            ]);
            let content = if field == "policies" {
                serde_json::json!({"policies": policies})
            } else {
                serde_json::json!({"experimental":{"policies":policies}})
            };
            let diagnostics = validate_content(
                Path::new("opencode.jsonc"),
                &content.to_string(),
                &config,
                &ValidatorRegistry::with_defaults(),
            );
            assert!(
                diagnostics.is_empty(),
                "{version:?}/{field}: {diagnostics:?}"
            );
        }
    }
}

#[test]
fn opencode_223_policy_actions_preserve_old_version_and_invalid_action_checks() {
    for (version, action) in [
        ("2.2.2", "mcp.use"),
        ("2.2.3", "mcp.ues"),
        ("1.19.5", "skill.use"),
    ] {
        let config = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                opencode: Some(version.into()),
                ..Default::default()
            })
            .build()
            .unwrap();
        let content = serde_json::json!({"experimental":{"policies":[{"action":action,"resource":"docs","effect":"deny"}]}});
        let diagnostics = validate_content(
            Path::new("opencode.json"),
            &content.to_string(),
            &config,
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            diagnostics.iter().any(|d| d.rule == "OC-POL-001"),
            "{version}: {diagnostics:?}"
        );
    }
}

#[test]
fn opencode_policy_actions_follow_the_release_that_added_them() {
    let registry = ValidatorRegistry::with_defaults();
    let pol_001 = |version: Option<&str>, field: &str, action: &str, resource: &str| {
        let policies = serde_json::json!([{"action":action,"resource":resource,"effect":"deny"}]);
        let content = if field == "policies" {
            serde_json::json!({"policies": policies})
        } else {
            serde_json::json!({"experimental":{"policies":policies}})
        };
        validate_content(
            Path::new("opencode.json"),
            &content.to_string(),
            &opencode_pin(version),
            &registry,
        )
        .into_iter()
        .filter(|d| d.rule == "OC-POL-001")
        .collect::<Vec<_>>()
    };
    // websearch.use decodes from 2.2.6, the first two experimental actions
    // from 2.4.4 and experimental.server.pair from 2.4.6.
    for (version, action, resource, accepted) in [
        (None, "websearch.use", "exa", true),
        (Some("2.2.6"), "websearch.use", "*", true),
        (Some("2.4.5"), "websearch.use", "opencode", true),
        (Some("2.2.5"), "websearch.use", "exa", false),
        (Some("2.2.2"), "websearch.use", "exa", false),
        (Some("1.19.6"), "websearch.use", "exa", false),
        (None, "experimental.tool.auto", "shell:*", true),
        (None, "experimental.permission.save", "*", true),
        (None, "experimental.server.pair", "*", true),
        (Some("2.4.6"), "experimental.server.pair", "*", true),
        (Some("2.4.5"), "experimental.server.pair", "*", false),
        (Some("2.4"), "experimental.server.pair", "*", true),
        (Some("2.3"), "experimental.server.pair", "*", false),
        (
            Some("2.4.4"),
            "experimental.tool.auto",
            "shell:git push *",
            true,
        ),
        (
            Some("2.4.4"),
            "experimental.permission.save",
            "shell:*",
            true,
        ),
        (Some("2.4.5"), "experimental.tool.auto", "*", true),
        (Some("2.4.3"), "experimental.tool.auto", "shell:*", false),
        (Some("2.4.3"), "experimental.permission.save", "*", false),
        (Some("2.2.6"), "experimental.tool.auto", "shell:*", false),
        (Some("1.19.6"), "experimental.permission.save", "*", false),
        (None, "experimental.tool.save", "*", false),
        // A major.minor pin rejects an action when that line ended before the
        // action arrived. The line the action arrived in, and a bare major,
        // can still name a release that has it.
        (Some("2.3"), "experimental.tool.auto", "shell:*", false),
        (Some("2.2"), "experimental.permission.save", "*", false),
        (Some("2.4"), "experimental.tool.auto", "shell:*", true),
        (Some("2.5"), "experimental.permission.save", "*", true),
        (Some("2"), "experimental.tool.auto", "shell:*", true),
        (Some("2.1"), "websearch.use", "exa", false),
        (Some("1.19"), "websearch.use", "exa", false),
        (Some("2.2"), "websearch.use", "exa", true),
        (Some("2"), "websearch.use", "exa", true),
        (Some("2.1"), "mcp.use", "docs", false),
        (Some("2.0"), "integration.connect", "github", false),
        (Some("2.2"), "mcp.use", "docs", true),
    ] {
        for field in ["policies", "experimental"] {
            let found = pol_001(version, field, action, resource);
            assert_eq!(
                found.is_empty(),
                accepted,
                "{version:?}/{field}/{action}: {found:?}"
            );
            assert!(
                found
                    .iter()
                    .all(|d| d.level == agnix_core::DiagnosticLevel::Error),
                "{version:?}/{field}/{action}: {found:?}"
            );
        }
    }

    let found = pol_001(
        Some("2.4.6"),
        "policies",
        "experimental.server.pair",
        "server:*",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].level, agnix_core::DiagnosticLevel::Warning);

    // The message lists the accepted actions in upstream schema order.
    for (version, listed) in [
        (
            None,
            "provider.use, tool.use, experimental.tool.auto, experimental.permission.save, experimental.server.pair, \
             integration.connect, integration.use, mcp.use, skill.use, plugin.use, websearch.use",
        ),
        (
            Some("2.4.3"),
            "provider.use, tool.use, integration.connect, integration.use, mcp.use, skill.use, \
             plugin.use, websearch.use",
        ),
        (
            Some("2.2.5"),
            "provider.use, tool.use, integration.connect, integration.use, mcp.use, skill.use, \
             plugin.use",
        ),
        (Some("2.2.2"), "provider.use, tool.use, integration.use"),
        (Some("1.19.6"), "provider.use, tool.use, integration.use"),
        (
            Some("2"),
            "provider.use, tool.use, experimental.tool.auto, experimental.permission.save, experimental.server.pair, \
             integration.connect, integration.use, mcp.use, skill.use, plugin.use, websearch.use",
        ),
        (
            Some("2.3"),
            "provider.use, tool.use, integration.connect, integration.use, mcp.use, skill.use, \
             plugin.use, websearch.use",
        ),
        (
            Some("2.2"),
            "provider.use, tool.use, integration.connect, integration.use, mcp.use, skill.use, \
             plugin.use, websearch.use",
        ),
        (Some("2.1"), "provider.use, tool.use, integration.use"),
    ] {
        let found = pol_001(version, "policies", "provider.uze", "openai");
        assert_eq!(found.len(), 1, "{version:?}: {found:?}");
        assert!(
            found[0]
                .message
                .contains(&format!("is not one of {listed})")),
            "{version:?}: {}",
            found[0].message
        );
    }

    // The experimental actions take the tool.use resource form; websearch.use
    // takes a bare provider ID.
    for (action, resource, shaped) in [
        ("experimental.tool.auto", "shell", false),
        ("experimental.permission.save", "shell", false),
        ("experimental.tool.auto", "shell:*", true),
        ("experimental.permission.save", "*", true),
        ("websearch.use", "exa", true),
    ] {
        let found = pol_001(None, "policies", action, resource);
        assert_eq!(found.is_empty(), shaped, "{action}/{resource}: {found:?}");
        assert!(
            found
                .iter()
                .all(|d| d.level == agnix_core::DiagnosticLevel::Warning),
            "{action}/{resource}: {found:?}"
        );
    }
}

#[test]
fn claude_21314_accepts_write_boundary_and_monitor_hook_conditions() {
    let content = r#"{"permissions":{"blockWritesOutsideWorkingDirectories":true},"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"echo check","if":"Monitor(tail *)"}]}]}}"#;
    let diagnostics = validate_content(
        Path::new(".claude/settings.json"),
        content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn opencode_223_shadow_checks_normalize_legacy_actions_without_crossing_integrations() {
    for prefix in ["mcp", "skill", "plugin"] {
        let content = serde_json::json!({"policies":[
            {"action":"integration.use","resource":format!("{prefix}:docs"),"effect":"deny"},
            {"action":format!("{prefix}.use"),"resource":"*","effect":"allow"}
        ]});
        let diagnostics = validate_content(
            Path::new("opencode.json"),
            &content.to_string(),
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert_eq!(
            diagnostics.iter().filter(|d| d.rule == "OC-PM-003").count(),
            1,
            "{prefix}: {diagnostics:?}"
        );
        assert!(
            !diagnostics.iter().any(|d| d.rule == "OC-POL-001"),
            "{diagnostics:?}"
        );
    }
    let content = r#"{"policies":[{"action":"integration.use","resource":"mcp:docs","effect":"deny"},{"action":"integration.use","resource":"*","effect":"allow"}]}"#;
    let diagnostics = validate_content(
        Path::new("opencode.json"),
        content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn opencode_221_accepts_timezone_and_released_experimental_settings() {
    let registry = ValidatorRegistry::with_defaults();
    let pinned = LintConfig::builder()
        .tool_versions(agnix_core::config::ToolVersions {
            opencode: Some("2.2.1".into()),
            ..Default::default()
        })
        .build()
        .unwrap();
    for image_generate in [
        serde_json::json!(true),
        serde_json::json!({"model":"openai/gpt-image-2"}),
    ] {
        let content = serde_json::json!({
            "timezone":"Asia/Jerusalem",
            "experimental":{"image_generate":image_generate,"schedules":true}
        })
        .to_string();
        for config in [&pinned, &LintConfig::default()] {
            let diagnostics =
                validate_content(Path::new("opencode.jsonc"), &content, config, &registry);
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
        }
    }
}

#[test]
fn opencode_221_timezone_keeps_v1_and_unknown_key_checks() {
    let registry = ValidatorRegistry::with_defaults();
    let pinned_v1 = LintConfig::builder()
        .tool_versions(agnix_core::config::ToolVersions {
            opencode: Some("1.19.5".into()),
            ..Default::default()
        })
        .build()
        .unwrap();
    let diagnostics = validate_content(
        Path::new("opencode.json"),
        r#"{"timezone":"UTC"}"#,
        &pinned_v1,
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "OC-004" && d.message.contains("OpenCode 2")),
        "{diagnostics:?}"
    );
    let diagnostics = validate_content(
        Path::new("opencode.json"),
        r#"{"timzone":"UTC"}"#,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "OC-004"),
        "{diagnostics:?}"
    );
}

#[test]
fn kiro_234_accepts_documented_workflow_launch_choices() {
    for launch in ["when-asked", "large-tasks", "delegate-all"] {
        let content = serde_json::json!({"chat.workflowLaunch": launch});
        let diagnostics = validate_content(
            Path::new(".kiro/settings/cli.json"),
            &content.to_string(),
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{launch}: {diagnostics:?}");
    }
    for (value, rule) in [
        (serde_json::json!(true), "KR-SET-008"),
        (serde_json::json!("automatic"), "KR-SET-009"),
    ] {
        let diagnostics = validate_content(
            Path::new(".kiro/settings/cli.json"),
            &serde_json::json!({"chat.workflowLaunch":value}).to_string(),
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            diagnostics.iter().any(|d| d.rule == rule),
            "{diagnostics:?}"
        );
    }
}

#[test]
fn gemini_066_accepts_updated_skill_delimiters_and_private_network_oauth_option() {
    let registry = ValidatorRegistry::with_defaults();
    for content in [
        "---\nname: review\ndescription: Use when reviewing code\n---\nReview code.\n",
        "\u{feff}--- \t\nname: review\ndescription: Use when reviewing code\n--- \t\nReview code.\n",
        "\u{feff}--- \t\r\nname: review\r\ndescription: Use when reviewing code\r\n--- \t\r\nReview code.\r\n",
    ] {
        for (path, config) in [
            (".gemini/skills/review/SKILL.md", LintConfig::default()),
            (
                ".agents/skills/review/SKILL.md",
                LintConfig::builder()
                    .tools(vec!["gemini-cli".into()])
                    .build()
                    .unwrap(),
            ),
        ] {
            let diagnostics = validate_content(Path::new(path), content, &config, &registry);
            assert!(
                diagnostics
                    .iter()
                    .all(|d| !["AS-001", "AS-003", "AS-016"].contains(&d.rule.as_str())),
                "{path}: {diagnostics:?}"
            );
        }
    }
    let diagnostics = validate_content(
        Path::new(".gemini/settings.json"),
        r#"{"mcpServers":{"enterprise":{"httpUrl":"https://mcp.example.com/mcp","oauth":{"enabled":true,"allowPrivateNetwork":true}}}}"#,
        &LintConfig::default(),
        &registry,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn gemini_skills_do_not_inherit_claude_only_rules() {
    let content = "---\nname: claude-review\ndescription: Use when reviewing code\ncontext: not-a-claude-context\n---\nReview code.\n";
    for (path, config) in [
        (
            ".gemini/skills/claude-review/SKILL.md",
            LintConfig::default(),
        ),
        (
            ".agents/skills/claude-review/SKILL.md",
            LintConfig::builder()
                .tools(vec!["gemini-cli".into()])
                .build()
                .unwrap(),
        ),
    ] {
        let diagnostics = validate_content(
            Path::new(path),
            content,
            &config,
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            diagnostics.iter().all(|d| !d.rule.starts_with("CC-SK-")),
            "{diagnostics:?}"
        );
    }
}

#[test]
fn cline_4126_persisted_rule_toggle_is_accepted() {
    let diagnostics = validate_content(
        Path::new(".cline/rules/review.md"),
        "---\nname: review\ndisabled: true\npaths:\n  - \"**/*.rs\"\n---\nCheck unsafe blocks.\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn codex_0165_accepts_tagged_feature_flags_in_all_config_formats() {
    for (file, content) in [
        (
            ".codex/config.toml",
            "[auto_review]\ntimeout_ms = 0\n[features]\nguardian_recorded_items = true\nprediction_preserve_parent_tools = true\ntui_multi_backend = true\n[features.guardianv3]\nenabled = true\n",
        ),
        (
            ".codex/config.json",
            r#"{"auto_review":{"timeout_ms":0},"features":{"guardian_recorded_items":true,"prediction_preserve_parent_tools":true,"tui_multi_backend":true,"guardianv3":{"enabled":true}}}"#,
        ),
        (
            ".codex/config.yaml",
            "auto_review:\n  timeout_ms: 0\nfeatures:\n  guardian_recorded_items: true\n  prediction_preserve_parent_tools: true\n  tui_multi_backend: true\n  guardianv3:\n    enabled: true\n",
        ),
    ] {
        let diagnostics = validate_content(
            Path::new(file),
            content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{file}: {diagnostics:?}");
    }
}

#[test]
fn codex_0161_accepts_daybreak_opt_in() {
    let diagnostics = validate_content(
        Path::new(".codex/config.toml"),
        "daybreak = true\n[features]\ncli_daybreak = true\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn kiro_228_hook_matchers_accept_categories_and_mcp_patterns() {
    for matcher in ["shell", "read", "write", "mcp__github__*", "execute_bash"] {
        let content = serde_json::json!({
            "name": "demo",
            "description": "Demonstrate hook matching",
            "prompt": "Perform the task",
            "tools": ["*"],
            "hooks": { "preToolUse": [{ "matcher": matcher, "command": "echo demo" }] }
        });
        let diagnostics = validate_content(
            Path::new(".kiro/agents/demo.json"),
            &content.to_string(),
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{matcher}: {diagnostics:?}");
    }
}

#[test]
fn plugin_names_distinguish_style_from_forbidden_characters() {
    for (name, expected) in [
        ("Demo_plugin", agnix_core::DiagnosticLevel::Warning),
        ("demo:bad", agnix_core::DiagnosticLevel::Error),
        ("demo bad", agnix_core::DiagnosticLevel::Error),
        ("demo\u{202e}bad", agnix_core::DiagnosticLevel::Error),
    ] {
        let content = serde_json::json!({"name": name, "version": "1.0.0", "description": "Demo"});
        let diagnostics = validate_content(
            Path::new(".claude-plugin/plugin.json"),
            &content.to_string(),
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        let diagnostic = diagnostics.iter().find(|d| d.rule == "CC-PL-016").unwrap();
        assert_eq!(diagnostic.level, expected, "{name}");
    }
}

#[cfg(feature = "filesystem")]
#[test]
fn user_skill_resolution_uses_the_platform_home() {
    let filesystem = std::sync::Arc::new(agnix_core::MockFileSystem::new());
    let home = dirs::home_dir().expect("test runner has a user home");
    filesystem.add_file(home.join(".claude/skills/platform-demo/SKILL.md"), "demo");
    let config = LintConfig::builder().fs(filesystem).build().unwrap();
    let diagnostics = validate_content(
        Path::new("project/.claude/agents/demo.md"),
        "---\nname: demo\ndescription: Demonstrate user skills\nskills: [platform-demo]\n---\nPerform the task\n",
        &config,
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().all(|d| d.rule != "CC-AG-005"),
        "{diagnostics:?}"
    );
}

#[test]
fn codex_0162_accepts_new_tui_and_root_keys() {
    let diagnostics = validate_content(
        Path::new(".codex/config.toml"),
        "goals = { enabled = true }\nmcp_optional_startup_grace_ms = 500\nmodel_post_turn_compact_threshold_percent = 80\n[tui]\nmouse_scroll_speed = 3\nagents_overview_grouping = \"project\"\n[tui.keymap.agents]\ntoggle_pin = \"p\"\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn codex_0163_accepts_new_root_keys_and_feature_flags() {
    let diagnostics = validate_content(
        Path::new(".codex/config.toml"),
        "include_environment_context_time = true\njs_repl_node_module_dirs = [\"node_modules\"]\njs_repl_node_path = \"/usr/bin/node\"\n[features]\ninstant_interrupt = true\nrecommended_plugins = true\nsubagent_default_context_limits = true\nultrafast_mode = true\nwrite_stdin_approval = true\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn claude_code_021299_accepts_idle_compaction_setting() {
    let diagnostics = validate_content(
        Path::new(".claude/settings.json"),
        "{\"idleCompaction\": false}",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().all(|d| d.rule != "CC-SET-033"),
        "{diagnostics:?}"
    );

    let diagnostics = validate_content(
        Path::new(".claude/settings.json"),
        "{\"idleCompaction\": \"false\"}",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "CC-SET-033"),
        "{diagnostics:?}"
    );
}

#[test]
fn kiro_v3_standalone_hook_file_validates() {
    let content = serde_json::json!({
        "version": "v1",
        "hooks": [
            {
                "name": "lint-on-save",
                "trigger": "PostFileSave",
                "matcher": "\\.(ts|tsx)$",
                "action": { "type": "command", "command": "npx eslint --fix" },
                "timeout": 30,
                "enabled": true
            },
            {
                "name": "startup-context",
                "trigger": "SessionStart",
                "action": { "type": "command", "command": "git status" }
            }
        ]
    })
    .to_string();
    let diagnostics = validate_content(
        Path::new(".kiro/hooks/lint-on-save.json"),
        &content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn kiro_v3_standalone_hook_file_flags_bad_trigger() {
    let content = serde_json::json!({
        "version": "v1",
        "hooks": [
            { "name": "bad", "trigger": "onFileChange", "action": { "type": "command", "command": "echo" } }
        ]
    })
    .to_string();
    let diagnostics = validate_content(
        Path::new(".kiro/hooks/bad.json"),
        &content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "KR-HK-012"),
        "{diagnostics:?}"
    );
}

#[test]
fn kiro_v3_agent_profile_fields_and_migration_rule() {
    let upgraded = serde_json::json!({
        "name": "backend-dev",
        "tools": ["read", "write", "shell", "web"],
        "excludedTools": ["knowledge"],
        "includeMcpJson": true,
        "includePowers": false,
        "resources": ["file://./ARCHITECTURE.md", "skill://backend-patterns"],
        "permissions": {
            "rules": [
                { "capability": "shell", "match": ["npm *", "node *"], "effect": "allow" },
                { "capability": "web_fetch", "effect": "allow" },
                { "capability": "web_search", "effect": "deny" }
            ]
        },
        "prompt": "Backend work."
    })
    .to_string();
    let diagnostics = validate_content(
        Path::new(".kiro/agents/backend-dev.json"),
        &upgraded,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");

    let legacy = serde_json::json!({
        "name": "legacy",
        "tools": ["fs_read"],
        "allowedTools": ["fs_read"]
    })
    .to_string();
    let diagnostics = validate_content(
        Path::new(".kiro/agents/legacy.json"),
        &legacy,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "KR-AG-015"),
        "{diagnostics:?}"
    );
}

#[test]
fn claude_code_021332_accepts_pre_skill_shell_command_hook() {
    // v2.1.332: "Added a `PreSkillShellCommand` hook event that can refuse a
    // skill or command's inline shell commands as it loads". The hooks
    // reference evaluates `if` on the event and matches it on the tool that
    // runs the command.
    let registry = ValidatorRegistry::with_defaults();
    let settings = serde_json::json!({"hooks": {"PreSkillShellCommand": [
        {
            "matcher": "Bash|PowerShell",
            "hooks": [{"type": "command", "command": "echo x", "if": "Bash(git *)", "onFailure": "block"}]
        },
        {"hooks": [{"type": "command", "command": "echo y"}]}
    ]}})
    .to_string();
    let hook_file = serde_json::json!({"hooks": {
        "PreSkillShellCommand": [{"hooks": [{"type": "command", "command": "echo y"}]}]
    }})
    .to_string();
    for (path, content) in [
        (".claude/settings.json", settings.as_str()),
        (".claude/hooks/hooks.json", hook_file.as_str()),
    ] {
        let diagnostics =
            validate_content(Path::new(path), content, &LintConfig::default(), &registry);
        assert!(
            diagnostics
                .iter()
                .all(|d| d.rule != "CC-HK-001" && d.rule != "CC-HK-021"),
            "{path}: {diagnostics:?}"
        );
    }
}

#[test]
fn claude_code_pins_below_2_1_332_keep_the_error_for_pre_skill_shell_command() {
    // "on 2.1.331 and older, a settings file naming it opens a dialog at
    // start" (v2.1.332 release notes): the hook never runs there.
    fn pinned(version: &str) -> LintConfig {
        LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                claude_code: Some(version.to_string()),
                ..Default::default()
            })
            .build()
            .unwrap()
    }
    let registry = ValidatorRegistry::with_defaults();
    let settings =
        r#"{"hooks":{"PreSkillShellCommand":[{"hooks":[{"type":"command","command":"echo x"}]}]}}"#;
    let frontmatter = "---\nname: demo\ndescription: Demo hooks\nhooks:\n  PreSkillShellCommand:\n    - hooks:\n        - type: command\n          command: echo x\n---\nRun checks.\n";
    for (path, content, rule) in [
        (".claude/settings.json", settings, "CC-HK-001"),
        (".claude/hooks/hooks.json", settings, "CC-HK-001"),
        (".claude/agents/demo.md", frontmatter, "CC-AG-011"),
        (".claude/skills/demo/SKILL.md", frontmatter, "CC-SK-010"),
    ] {
        for version in ["2.1.331", "2.1.332", "2.2.0"] {
            let config = pinned(version);
            let diagnostics = validate_content(Path::new(path), content, &config, &registry);
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.rule == rule).collect();
            let old = version == "2.1.331";
            assert_eq!(
                errors.len(),
                usize::from(old),
                "{path} {version}: {diagnostics:?}"
            );
            if old && rule == "CC-HK-001" {
                assert!(errors[0].message.contains("2.1.332"));
                assert!(errors[0].fixes.is_empty());
            }
            let typo = content.replace("PreSkillShellCommand", "preskillshellcommand");
            let diagnostics = validate_content(Path::new(path), &typo, &config, &registry);
            let error = diagnostics.iter().find(|d| d.rule == rule).unwrap();
            assert_eq!(
                error.message.contains("PreSkillShellCommand"),
                !old,
                "{path} {version}: {error:?}"
            );
            if rule == "CC-HK-001" {
                assert_eq!(
                    error
                        .suggestion
                        .as_deref()
                        .unwrap()
                        .contains("PreSkillShellCommand"),
                    !old
                );
                assert_eq!(error.fixes.len(), usize::from(!old));
                if let Some(fix) = error.fixes.first() {
                    let mut fixed = typo.clone();
                    fixed.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);
                    assert!(fix.safe);
                    assert_eq!(fixed, content);
                }
            }
        }
    }
}

#[test]
fn claude_code_021335_accepts_interrupt_hook_event() {
    // v2.1.335: "Added an `Interrupt` hook event that fires when a turn is
    // interrupted and says whether a person, another session or the system
    // stopped it". The hooks reference has no `Interrupt` section yet. The
    // matcher field, `source`, is read from the v2.1.336 and v2.1.337 binaries
    // (`case"SessionStart":case"Interrupt":return e.source`), and its values
    // from the type declarations (`'user' | 'session' | 'system'` in
    // `mods/types/claude-code.d.ts`). The declarations already carry the type
    // at tag v2.1.334, so the 2.1.335 floor rests on the release note and on
    // the v2.1.334 binary, which lacks the event.
    fn pinned(version: &str) -> LintConfig {
        LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                claude_code: Some(version.to_string()),
                ..Default::default()
            })
            .build()
            .unwrap()
    }
    fn hooks(event: &str, matcher: Option<&str>) -> String {
        let matcher = matcher
            .map(|value| format!(r#""matcher":"{value}","#))
            .unwrap_or_default();
        format!(
            r#"{{"hooks":{{"{event}":[{{{matcher}"hooks":[{{"type":"command","command":"echo x"}}]}}]}}}}"#
        )
    }
    let registry = ValidatorRegistry::with_defaults();
    let unpinned = LintConfig::default();
    let frontmatter = "---\nname: demo\ndescription: Demo hooks\nhooks:\n  Interrupt:\n    - matcher: user\n      hooks:\n        - type: command\n          command: echo x\n---\nRun checks.\n";
    let files = [".claude/settings.json", ".claude/hooks/hooks.json"];

    // The latest release knows the event and its three `source` values.
    for path in files {
        for matcher in [None, Some("user"), Some("session|system")] {
            let content = hooks("Interrupt", matcher);
            let diagnostics = validate_content(Path::new(path), &content, &unpinned, &registry);
            assert!(
                diagnostics
                    .iter()
                    .all(|d| !["CC-HK-001", "CC-HK-018", "CC-HK-025"].contains(&d.rule.as_str())),
                "{path} {matcher:?}: {diagnostics:?}"
            );
        }
        // A value `source` never takes is still reported.
        let content = hooks("Interrupt", Some("bogus"));
        let diagnostics = validate_content(Path::new(path), &content, &unpinned, &registry);
        assert_eq!(
            diagnostics.iter().filter(|d| d.rule == "CC-HK-025").count(),
            1,
            "{path}: {diagnostics:?}"
        );
        // The name stays case-sensitive, and the typo fix offers it.
        let content = hooks("interrupt", None);
        let diagnostics = validate_content(Path::new(path), &content, &unpinned, &registry);
        let error = diagnostics.iter().find(|d| d.rule == "CC-HK-001").unwrap();
        assert!(
            error.suggestion.as_deref().unwrap().contains("Interrupt"),
            "{path}: {error:?}"
        );
        assert!(error.fixes.first().is_some_and(|fix| fix.safe));
    }
    for (path, rule) in [
        (".claude/agents/demo.md", "CC-AG-011"),
        (".claude/skills/demo/SKILL.md", "CC-SK-010"),
    ] {
        let diagnostics = validate_content(Path::new(path), frontmatter, &unpinned, &registry);
        assert!(
            diagnostics.iter().all(|d| d.rule != rule),
            "{path}: {diagnostics:?}"
        );
    }

    // The v2.1.334 binary has no such event: its hook loader reports
    // "unknown hook event; entry ignored", so the hook never runs there. The
    // start dialog is documented for PreSkillShellCommand only, and the
    // Interrupt message does not claim it.
    let settings = hooks("Interrupt", None);
    for (path, content, rule) in [
        (".claude/settings.json", settings.as_str(), "CC-HK-001"),
        (".claude/hooks/hooks.json", settings.as_str(), "CC-HK-001"),
        (".claude/agents/demo.md", frontmatter, "CC-AG-011"),
        (".claude/skills/demo/SKILL.md", frontmatter, "CC-SK-010"),
    ] {
        for version in ["2.1.334", "2.1.335", "2.2.0"] {
            let config = pinned(version);
            let diagnostics = validate_content(Path::new(path), content, &config, &registry);
            let errors: Vec<_> = diagnostics.iter().filter(|d| d.rule == rule).collect();
            let old = version == "2.1.334";
            assert_eq!(
                errors.len(),
                usize::from(old),
                "{path} {version}: {diagnostics:?}"
            );
            if old && rule == "CC-HK-001" {
                assert!(errors[0].message.contains("2.1.335"), "{:?}", errors[0]);
                assert!(!errors[0].message.contains("dialog"), "{:?}", errors[0]);
                assert!(
                    errors[0].suggestion.as_deref().unwrap().contains("2.1.335"),
                    "{:?}",
                    errors[0]
                );
                assert!(errors[0].fixes.is_empty());
                // The typo fix does not offer an event that pin lacks.
                let typo = content.replace("Interrupt", "interrupt");
                let diagnostics = validate_content(Path::new(path), &typo, &config, &registry);
                let error = diagnostics.iter().find(|d| d.rule == rule).unwrap();
                assert!(!error.message.contains("Interrupt"), "{error:?}");
            }
        }
    }

    // The PreSkillShellCommand gate keeps its own release and wording.
    let diagnostics = validate_content(
        Path::new(".claude/settings.json"),
        &hooks("PreSkillShellCommand", None),
        &pinned("2.1.331"),
        &registry,
    );
    let error = diagnostics.iter().find(|d| d.rule == "CC-HK-001").unwrap();
    assert!(error.message.contains("2.1.332"), "{error:?}");
    assert!(error.message.contains("dialog"), "{error:?}");
    assert!(
        error.suggestion.as_deref().unwrap().contains("2.1.332"),
        "{error:?}"
    );
}

/// CC-SET-034 hits for `content` in a Claude Code settings file at `path`.
fn claude_code_scope_findings(path: &str, content: &str) -> Vec<String> {
    validate_content(
        Path::new(path),
        content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .filter(|d| d.rule == "CC-SET-034")
    .map(|d| d.message)
    .collect()
}

#[test]
fn claude_code_021336_reports_new_managed_only_keys() {
    // v2.1.336: "Added the `allowedAdminConsoleOrgUUIDs` managed setting".
    // v2.1.335: "Windows: Added the `disableWindowsBashCommandSplit` managed
    // setting". The settings reference index lists both with Scope `Managed`.
    for (key, content) in [
        (
            "allowedAdminConsoleOrgUUIDs",
            r#"{"allowedAdminConsoleOrgUUIDs": ["0189c4f2-7d3a-7b1e-9c5d-2f6a8b0e1d34"]}"#,
        ),
        (
            "disableWindowsBashCommandSplit",
            r#"{"disableWindowsBashCommandSplit": true}"#,
        ),
    ] {
        for (path, expected) in [
            (".claude/settings.json", 1),
            (".claude/settings.local.json", 1),
            (".claude/managed-settings.json", 0),
        ] {
            let found = claude_code_scope_findings(path, content);
            assert_eq!(found.len(), expected, "{key} in {path}: {found:?}");
            assert!(found.iter().all(|message| message.contains(key)));
        }
    }
}

#[test]
fn claude_code_021337_reports_launch_only_env_variable() {
    // v2.1.337: "set `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1` to opt out". The
    // settings reference lists it among the variables "which Claude Code
    // reads from the launch environment only, are ignored from every file".
    let content = r#"{"env": {"CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR": "1"}}"#;
    for path in [
        ".claude/settings.json",
        ".claude/settings.local.json",
        ".claude/managed-settings.json",
    ] {
        let found = claude_code_scope_findings(path, content);
        assert_eq!(found.len(), 1, "{path}: {found:?}");
        assert!(found[0].contains("CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR"));
    }
}

#[test]
fn claude_code_settings_index_scopes_read_on_2026_12_05() {
    // Keys whose Scope in the settings reference index is not `Any file` and
    // that the CC-SET-034 table lacked: (key path, content, project, local,
    // managed).
    for (key, content, project, local, managed) in [
        // Managed
        (
            "attributionProjectPolicy",
            r#"{"attributionProjectPolicy": {"default": "0189c4f2-7d3a-7b1e-9c5d-2f6a8b0e1d34"}}"#,
            1,
            1,
            0,
        ),
        (
            "disableDirectMcpSkills",
            r#"{"disableDirectMcpSkills": false}"#,
            1,
            1,
            0,
        ),
        (
            "disableRemotePreviewScripts",
            r#"{"disableRemotePreviewScripts": true}"#,
            1,
            1,
            0,
        ),
        (
            "enforceAnthropicSignIn",
            r#"{"enforceAnthropicSignIn": true}"#,
            1,
            1,
            0,
        ),
        // User or managed
        ("axScreenReader", r#"{"axScreenReader": true}"#, 1, 1, 0),
        (
            "permissions.denyInsteadOfPrompting",
            r#"{"permissions": {"denyInsteadOfPrompting": true}}"#,
            1,
            1,
            0,
        ),
        (
            "sshHostCommands",
            r#"{"sshHostCommands": [{"id": "dev", "name": "Dev box", "command": "acme-dev create"}]}"#,
            1,
            1,
            0,
        ),
        // "Claude Code ignores a `true` in a project's `.claude/settings.json`
        // or `.claude/settings.local.json`. ... A `false` counts from any file".
        (
            "sandbox.allowNestedUserNamespaces",
            r#"{"sandbox": {"allowNestedUserNamespaces": true}}"#,
            1,
            1,
            0,
        ),
        (
            "sandbox.allowNestedUserNamespaces",
            r#"{"sandbox": {"allowNestedUserNamespaces": false}}"#,
            0,
            0,
            0,
        ),
    ] {
        for (path, expected) in [
            (".claude/settings.json", project),
            (".claude/settings.local.json", local),
            (".claude/managed-settings.json", managed),
        ] {
            let found = claude_code_scope_findings(path, content);
            assert_eq!(found.len(), expected, "{content} in {path}: {found:?}");
            assert!(found.iter().all(|message| message.contains(key)));
        }
    }
}

#[test]
fn claude_code_env_variables_ignored_per_settings_reference_2026_12_05() {
    // "Variables Claude Code ignores in `env`" (settings reference).
    // Project and local settings can't set these; managed settings can.
    for var in [
        "OTEL_RESOURCE_INCLUDE_HOST",
        "CLAUDE_CODE_OAUTH_TOKEN",
        "CLAUDE_CODE_OAUTH_REFRESH_TOKEN",
        "CLAUDE_CODE_OAUTH_SCOPES",
        "CLAUDE_AX_SCREEN_READER",
        "CLAUDE_AX_STARTUP_QUIET_MS",
    ] {
        let content = format!(r#"{{"env": {{"{var}": "1"}}}}"#);
        for (path, expected) in [
            (".claude/settings.json", 1),
            (".claude/settings.local.json", 1),
            (".claude/managed-settings.json", 0),
        ] {
            let found = claude_code_scope_findings(path, &content);
            assert_eq!(found.len(), expected, "{var} in {path}: {found:?}");
            assert!(found.iter().all(|message| message.contains(var)));
        }
    }
    // Read "from the launch environment only" and "ignored from every file".
    for var in [
        "CLAUDE_CODE_ATTRIBUTION_PROJECT",
        "CLAUDE_CODE_STRICT_INLINE_SHELL_RM_PROMPT",
        "CLAUDE_CODE_DISABLE_MOUNTED_DRIVE_RM_PROMPT",
        "CLAUDE_CODE_DISABLE_ULTRAREVIEW_TRUST_CHECK",
        "CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS",
        "CLAUDE_CODE_WARN_DISK_FREE_GIB",
        "CLAUDE_CODE_WARN_MEMORY_FREE_GIB",
    ] {
        let content = format!(r#"{{"env": {{"{var}": "1"}}}}"#);
        for path in [".claude/settings.json", ".claude/managed-settings.json"] {
            let found = claude_code_scope_findings(path, &content);
            assert_eq!(found.len(), 1, "{var} in {path}: {found:?}");
            assert!(found[0].contains(var));
        }
    }
    // A variable the section does not name stays unreported.
    let content = r#"{"env": {"CLAUDE_CODE_WEBFETCH_SILENCE_MS": "0"}}"#;
    assert!(claude_code_scope_findings(".claude/settings.json", content).is_empty());
}

#[test]
fn claude_code_tools_reference_names_read_on_2026_12_23_are_known() {
    // Every name in the first column of the tools reference table
    // (code.claude.com/docs/en/tools-reference) as read on 2026-12-23, in the
    // page's order. The page says its names "are the exact strings you use in
    // permission rules, subagent tool lists, and hook matchers", so each one
    // has to pass in all three places agnix checks tool names.
    const TOOLS_REFERENCE_NAMES: &[&str] = &[
        "Agent",
        "Artifact",
        "AskUserQuestion",
        "Bash",
        "CodeHost",
        "CronCreate",
        "CronDelete",
        "CronList",
        "Edit",
        "EndConversation",
        "EnterPlanMode",
        "EnterWorktree",
        "ExitPlanMode",
        "ExitWorktree",
        "Glob",
        "Grep",
        "ListAgents",
        "ListConnectors",
        "ListMcpResourcesTool",
        "ListPlugins",
        "ListSkills",
        "LSP",
        "McpEvents",
        "Monitor",
        "NotebookEdit",
        "PowerShell",
        "propose_skills",
        "PushNotification",
        "Read",
        "ReadMcpResourceTool",
        "ReadNotifications",
        "RemoteTrigger",
        "REPL",
        "ReportFindings",
        "ScheduleWakeup",
        "SearchMcpRegistry",
        "SearchPlugins",
        "SearchSkills",
        "SendFeedback",
        "SendMessage",
        "SendUserFile",
        "ShareOnboardingGuide",
        "Skill",
        "SubagentHandback",
        "SuggestConnectors",
        "SuggestPluginInstall",
        "SuggestSkills",
        "TaskCreate",
        "TaskGet",
        "TaskList",
        "TaskOutput",
        "TaskStop",
        "TaskUpdate",
        "TodoWrite",
        "ToolSearch",
        "WaitForMcpServers",
        "WebFetch",
        "WebSearch",
        "Workflow",
        "Write",
    ];
    assert_eq!(TOOLS_REFERENCE_NAMES.len(), 60);
    let registry = ValidatorRegistry::with_defaults();
    let config = LintConfig::default();
    for name in TOOLS_REFERENCE_NAMES {
        for field in ["tools", "disallowedTools"] {
            let agent = format!(
                "---\nname: catalog\ndescription: Looks things up\n{field}: {name}\n---\nLook things up.\n"
            );
            let diagnostics = validate_content(
                Path::new(".claude/agents/catalog.md"),
                &agent,
                &config,
                &registry,
            );
            assert!(
                diagnostics
                    .iter()
                    .all(|d| d.rule != "CC-AG-009" && d.rule != "CC-AG-010"),
                "{field}: {name}: {diagnostics:?}"
            );
        }
        for field in ["allowed-tools", "disallowed-tools"] {
            let skill = format!(
                "---\nname: catalog\ndescription: Use when looking things up\n{field}: {name}\n---\nLook things up.\n"
            );
            let diagnostics = validate_content(
                Path::new(".claude/skills/catalog/SKILL.md"),
                &skill,
                &config,
                &registry,
            );
            assert!(
                diagnostics.iter().all(|d| d.rule != "CC-SK-008"),
                "{field}: {name}: {diagnostics:?}"
            );
        }
        for list in ["deny", "ask"] {
            let settings = format!(r#"{{"permissions": {{"{list}": ["{name}"]}}}}"#);
            let diagnostics = validate_content(
                Path::new(".claude/settings.json"),
                &settings,
                &config,
                &registry,
            );
            assert!(
                diagnostics.iter().all(|d| d.rule != "CC-SET-035"),
                "{list}: {name}: {diagnostics:?}"
            );
        }
    }
    // The names the earlier lists lacked, among them the lowercase
    // `propose_skills`, are on the page.
    for name in [
        "REPL",
        "ListPlugins",
        "ListSkills",
        "SearchPlugins",
        "SearchSkills",
        "SuggestPluginInstall",
        "SuggestSkills",
        "SendFeedback",
        "propose_skills",
    ] {
        assert!(TOOLS_REFERENCE_NAMES.contains(&name), "{name}");
    }
    // A name the table lacks still gets the unknown-tool error or warning.
    let agent = "---\nname: catalog\ndescription: Looks things up\ntools: Read, propose_skill\n---\nLook things up.\n";
    let diagnostics = validate_content(
        Path::new(".claude/agents/catalog.md"),
        agent,
        &config,
        &registry,
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "CC-AG-009"),
        "{diagnostics:?}"
    );
    let skill = "---\nname: catalog\ndescription: Use when looking things up\nallowed-tools: Read propose_skill\n---\nLook things up.\n";
    let diagnostics = validate_content(
        Path::new(".claude/skills/catalog/SKILL.md"),
        skill,
        &config,
        &registry,
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "CC-SK-008"),
        "{diagnostics:?}"
    );
    let diagnostics = validate_content(
        Path::new(".claude/settings.json"),
        r#"{"permissions": {"deny": ["Repl", "ListThings"]}}"#,
        &config,
        &registry,
    );
    let warnings: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.rule == "CC-SET-035")
        .collect();
    assert_eq!(warnings.len(), 2, "{diagnostics:?}");
    assert!(
        warnings
            .iter()
            .any(|d| d.suggestion.as_deref().is_some_and(|s| s.contains("REPL"))),
        "{warnings:?}"
    );
}

#[test]
fn claude_code_021331_accepts_optional_plugin_dependencies() {
    // v2.1.331: "Added `optionalDependencies` to plugin manifests: plugins
    // that install with the plugin listing them and can be disabled or
    // uninstalled on their own". A marketplace entry carries the same key.
    let registry = ValidatorRegistry::with_defaults();
    let manifest = r#"{"name":"my-plugin","description":"demo plugin","version":"1.0.0","dependencies":[{"name":"required-helper","version":"^1.0.0"}],"optionalDependencies":[{"name":"optional-helper","version":"^1.0.0"}]}"#;
    let diagnostics = validate_content(
        Path::new("my-plugin/.claude-plugin/plugin.json"),
        manifest,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics.iter().all(|d| d.rule != "CC-PL-017"),
        "{diagnostics:?}"
    );

    let optional_only =
        r#"{"name":"demo","optionalDependencies":[{"name":"helper","version":"latest"}]}"#;
    let diagnostics = validate_content(
        Path::new("demo/.claude-plugin/plugin.json"),
        optional_only,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "CC-PL-019" && d.message.contains("latest")),
        "{diagnostics:?}"
    );
    let diagnostics = validate_content(
        Path::new("demo/plugin.json"),
        optional_only,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "CC-PL-001" && d.level == agnix_core::DiagnosticLevel::Error),
        "{diagnostics:?}"
    );

    // A misspelling is still unknown to Claude Code.
    let misspelled = manifest.replace("\"optionalDependencies\"", "\"optionalDependencies2\"");
    let diagnostics = validate_content(
        Path::new("my-plugin/.claude-plugin/plugin.json"),
        &misspelled,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "CC-PL-017"),
        "{diagnostics:?}"
    );

    let marketplace = r#"{"name":"acme","description":"Acme plugins","owner":{"name":"acme"},"plugins":[{"name":"with-optional","source":"./plugins/with-optional","description":"d","version":"1.0.0","optionalDependencies":[{"name":"optional-helper","version":"^1.0.0"}]}]}"#;
    let diagnostics = validate_content(
        Path::new(".claude-plugin/marketplace.json"),
        marketplace,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .all(|d| !(d.rule == "CC-MP-005" && d.message.contains("optionalDependencies"))),
        "{diagnostics:?}"
    );
}

#[test]
fn claude_code_021328_accepts_plugin_network_field() {
    // v2.1.328: the manifest reference lists a `network` object: "The hosts
    // your plugin reaches, such as `"network": { "hosts": ["api.example.com"] }`
    // ... Requires Claude Code v2.1.328 or later". The v2.1.328 release notes
    // do not name it, so the reference table is the source (read 2026-12-02).
    let registry = ValidatorRegistry::with_defaults();
    let manifest = r#"{"name":"my-plugin","description":"demo plugin","version":"1.0.0","network":{"hosts":["api.example.com"]}}"#;
    let diagnostics = validate_content(
        Path::new("my-plugin/.claude-plugin/plugin.json"),
        manifest,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics.iter().all(|d| d.rule != "CC-PL-017"),
        "{diagnostics:?}"
    );

    // A misspelling is still unknown to Claude Code.
    let misspelled = manifest.replace("\"network\"", "\"netwrk\"");
    let diagnostics = validate_content(
        Path::new("my-plugin/.claude-plugin/plugin.json"),
        &misspelled,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "CC-PL-017" && d.message.contains("netwrk")),
        "{diagnostics:?}"
    );

    // Outside `.claude-plugin/`, a manifest whose only distinctive Claude
    // Code field is `network` is classified as a Claude Code manifest, so
    // the location check (CC-PL-001) runs instead of the shared-root note.
    let network_only = r#"{"name":"demo","description":"demo plugin","version":"1.0.0","network":{"hosts":["api.example.com"]}}"#;
    let diagnostics = validate_content(
        Path::new("demo/plugin.json"),
        network_only,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "CC-PL-001" && d.level == agnix_core::DiagnosticLevel::Error),
        "{diagnostics:?}"
    );

    // A marketplace entry may carry the same field: the 2.1.333 binary's
    // `claude plugin validate` reports no unknown field for it, and suggests
    // `network` for the misspelling `netwrk`.
    let marketplace = r#"{"name":"acme","description":"Acme plugins","owner":{"name":"acme"},"plugins":[{"name":"with-network","source":"./plugins/with-network","description":"d","version":"1.0.0","network":{"hosts":["api.example.com"]}}]}"#;
    let diagnostics = validate_content(
        Path::new(".claude-plugin/marketplace.json"),
        marketplace,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .all(|d| !(d.rule == "CC-MP-005" && d.message.contains("network"))),
        "{diagnostics:?}"
    );
    let misspelled_entry = marketplace.replace("\"network\"", "\"netwrk\"");
    let diagnostics = validate_content(
        Path::new(".claude-plugin/marketplace.json"),
        &misspelled_entry,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "CC-MP-005" && d.message.contains("netwrk")),
        "{diagnostics:?}"
    );
}

#[test]
fn codex_0172_accepts_tagged_feature_flags_and_per_tool_reviewer() {
    // The tagged rust-v0.172.0 schema adds connector_tool_result_passthrough
    // and realtime_frames_local to [features], approvals_reviewer to
    // apps.<app>.tools.<tool>, and the tui.keymap.agents bindings. None are
    // named in the release notes, so the allowlists behind CDX-CFG-011 and
    // CDX-CFG-006 are reconciled against the tagged schema.
    let value = serde_json::json!({
        "features": {
            "connector_tool_result_passthrough": true,
            "realtime_frames_local": true,
            "guardianv3": {
                "enabled": true,
                "message_board_in_memory": true,
                "max_instruction_tokens": 4096,
                "housekeeper": {"batch_timeout_ms": 30000, "routing_instructions": "x"},
                "reviewer": {"retrieval_instructions": "y"}
            }
        },
        "apps": {
            "browser": {"tools": {"search": {"enabled": true, "approvals_reviewer": "user"}}}
        },
        "tui": {"keymap": {"agents": {"next_group": "n", "previous_group": "p"}}}
    });
    for (file, content) in [
        (".codex/config.json", value.to_string()),
        (".codex/config.yaml", serde_yaml::to_string(&value).unwrap()),
        (".codex/config.toml", toml::to_string(&value).unwrap()),
    ] {
        let diagnostics = validate_content(
            Path::new(file),
            &content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(diagnostics.is_empty(), "{file}: {diagnostics:?}");
    }
}

#[test]
fn codex_0172_locates_each_app_tool_reviewer() {
    for (file, content, expected) in [
        (
            ".codex/config.toml",
            "approvals_reviewer = \"user\"\n[apps.\"a.b\".tools.one]\napprovals_reviewer = \"typo\"\n[apps.\"a.b\".tools.two]\napprovals_reviewer = 42\n",
            [(3, 1), (5, 1)],
        ),
        (
            ".codex/config.json",
            r#"{
  "approvals_reviewer": "user",
  "apps": {"a.b": {"tools": {
    "one": {
      "approvals_reviewer": "typo"},
    "two": {
      "approvals_reviewer": 42}
  }}}}"#,
            [(5, 7), (7, 7)],
        ),
        (
            ".codex/config.yaml",
            "approvals_reviewer: user\napps:\n  a.b:\n    tools:\n      one:\n        approvals_reviewer: typo\n      two:\n        approvals_reviewer: 42\n",
            [(6, 9), (8, 9)],
        ),
        (
            ".codex/config.yaml",
            r#"approvals_reviewer: user
apps: {a.b: {tools: {
  one: {approvals_reviewer: typo},
  two: {approvals_reviewer: 42}
}}}"#,
            [(3, 9), (4, 9)],
        ),
    ] {
        let diagnostics = validate_content(
            Path::new(file),
            content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        let positions: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .map(|d| (d.line, d.column))
            .collect();
        assert_eq!(positions, expected, "{file}: {diagnostics:?}");
    }
}

#[test]
fn opencode_2_4_1_accepts_root_automations() {
    // v2.4.0: "Set `\"automations\": false` in your config if you don't want
    // them": a native OpenCode 2 root key.
    let registry = ValidatorRegistry::with_defaults();
    let content = r#"{"$schema":"https://opencode.ai/config.json","automations":false}"#;
    for version in [None, Some("2.4"), Some("2.4.0"), Some("2.4.1")] {
        let config = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                opencode: version.map(str::to_string),
                ..Default::default()
            })
            .build()
            .unwrap();
        let diagnostics = validate_content(Path::new("opencode.json"), content, &config, &registry);
        assert!(
            diagnostics.iter().all(|d| d.rule != "OC-004"),
            "{version:?}: {diagnostics:?}"
        );
    }

    for version in ["2.3.2", "2.3"] {
        let older = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                opencode: Some(version.into()),
                ..Default::default()
            })
            .build()
            .unwrap();
        let diagnostics = validate_content(Path::new("opencode.json"), content, &older, &registry);
        assert!(
            diagnostics.iter().any(|d| d.rule == "OC-004"),
            "{version}: {diagnostics:?}"
        );
    }

    for bad in ["null", "0", r#""false""#, "{}", "[]"] {
        let content = format!(r#"{{"automations":{bad}}}"#);
        let diagnostics = validate_content(
            Path::new("opencode.json"),
            &content,
            &LintConfig::default(),
            &registry,
        );
        assert!(
            diagnostics.iter().any(|d| d.rule == "OC-004"
                && d.message.contains("automations")
                && d.message.contains("boolean")),
            "{bad}: {diagnostics:?}"
        );
    }

    // OpenCode 1 does not read the key.
    let pinned_v1 = LintConfig::builder()
        .tool_versions(agnix_core::config::ToolVersions {
            opencode: Some("1.19.6".into()),
            ..Default::default()
        })
        .build()
        .unwrap();
    let diagnostics = validate_content(Path::new("opencode.json"), content, &pinned_v1, &registry);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "OC-004" && d.message.contains("OpenCode 2")),
        "{diagnostics:?}"
    );
}

#[test]
fn cursor_environment_accepts_clone_root_field() {
    // The published environment.schema.json carries a root `clone` object
    // (`depth`, `shallowSince`, `singleBranch`, `tags`, `filter`,
    // `bundleUri`, `extraArgs`), re-checked 2026-11-25.
    let registry = ValidatorRegistry::with_defaults();
    let content =
        serde_json::json!({"install": "npm ci", "clone": {"depth": 1, "singleBranch": true}})
            .to_string();
    let diagnostics = validate_content(
        Path::new(".cursor/environment.json"),
        &content,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics.iter().all(|d| d.rule != "CUR-016"),
        "{diagnostics:?}"
    );

    use serde_json::json;
    for clone in [
        json!({}),
        json!({"tags": false, "shallowSince": "2.weeks.ago", "singleBranch": true, "filter": "blob:none", "extraArgs": []}),
        json!({"bundleUri": true}),
        json!({"depth":1, "singleBranch":false}),
        json!({"extraArgs":["--depth=3", "--no-single-branch", "--no-tags"]}),
        json!({"bundleUri": "https://example.com/bundle", "extraArgs": ["--no-tags"]}),
    ] {
        let diagnostics = validate_content(
            Path::new(".cursor/environment.json"),
            &json!({"clone":clone}).to_string(),
            &LintConfig::default(),
            &registry,
        );
        assert!(diagnostics.is_empty(), "{clone}: {diagnostics:?}");
    }
    for clone in [
        json!(null),
        json!(false),
        json!({"typo":1}),
        json!({"depth":"1"}),
        json!({"depth":0}),
        json!({"depth":2147483648_i64}),
        json!({"tags":1}),
        json!({"singleBranch":"true"}),
        json!({"bundleUri":false}),
        json!({"bundleUri":"http://example.com"}),
        json!({"filter":1}),
        json!({"filter":"none"}),
        json!({"shallowSince":false}),
        json!({"shallowSince":"yesterday"}),
        json!({"extraArgs":"--no-tags"}),
        json!({"extraArgs":[3]}),
        json!({"extraArgs":["--bare"]}),
        json!({"depth":1, "shallowSince":"1.days.ago"}),
        json!({"bundleUri":true, "extraArgs":["--depth=1"]}),
        json!({"extraArgs":["--shallow-since=2.weeks.ago", "--bundle-uri=https://example.com/b"]}),
        json!({"singleBranch":false, "extraArgs":["--shallow-since=2.weeks.ago"]}),
        json!({"shallowSince":"2.weeks.ago", "extraArgs":["--no-single-branch"]}),
        json!({"depth":1, "extraArgs":["--depth=2"]}),
        json!({"shallowSince":"1.days.ago", "extraArgs":["--shallow-since=2.days.ago"]}),
        json!({"singleBranch":true, "extraArgs":["--no-single-branch"]}),
        json!({"tags":true, "extraArgs":["--no-tags"]}),
        json!({"filter":"blob:none", "extraArgs":["--filter=blob:limit=2k"]}),
        json!({"bundleUri":true, "extraArgs":["--bundle-uri=https://example.com/b"]}),
        json!({"extraArgs":["--bundle-uri=https://example.com/b", "--config=transfer.bundleURI=true"]}),
        json!({"extraArgs":["--single-branch", "--no-single-branch"]}),
    ] {
        let diagnostics = validate_content(
            Path::new(".cursor/environment.json"),
            &json!({"clone":clone}).to_string(),
            &LintConfig::default(),
            &registry,
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.rule == "CUR-016" && d.message.contains("clone")),
            "{clone}: {diagnostics:?}"
        );
    }

    let unknown = r#"{"install":"npm ci","clon":{}}"#;
    let diagnostics = validate_content(
        Path::new(".cursor/environment.json"),
        unknown,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "CUR-016" && d.message.contains("clon")),
        "{diagnostics:?}"
    );
}

#[test]
fn grok_1_0_92_reports_unknown_sandbox_keys_from_1_0_90() {
    // 1.0.90: "unknown keys in sandbox.toml are reported as errors". Grok
    // then ignores the whole file, so every profile it defined is missing.
    // A pin below 1.0.90 keeps the open shape; unpinned files take the
    // latest release.
    fn pinned(version: &str) -> LintConfig {
        LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                grok_code: Some(version.to_string()),
                ..Default::default()
            })
            .build()
            .unwrap()
    }
    let registry = ValidatorRegistry::with_defaults();
    let sandbox = "profile = \"workspace\"\n\n[profiles.typo]\nextends = \"workspace\"\nread_onlys = [\"/data\"]\nworkspace_writ = true\nworkspace_write = true\n";
    for config in [&LintConfig::default(), &pinned("1.0.90"), &pinned("1.0.92")] {
        let diagnostics =
            validate_content(Path::new(".grok/sandbox.toml"), sandbox, config, &registry);
        let found: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "GRK-SBX-002")
            .collect();
        assert_eq!(found.len(), 3, "{diagnostics:?}");
    }
    for version in ["1.0.89", "1.0.82"] {
        let diagnostics = validate_content(
            Path::new(".grok/sandbox.toml"),
            sandbox,
            &pinned(version),
            &registry,
        );
        assert!(
            diagnostics.iter().all(|d| d.rule != "GRK-SBX-002"),
            "{version}: {diagnostics:?}"
        );
    }
}

#[test]
fn grok_1_0_82_types_workspace_write_and_accepts_extends_minimal() {
    // 1.0.82: "New `minimal` sandbox profile and `workspace_write` option
    // let custom profiles control launch-folder writes". The bundled
    // configuration reference types `workspace_write` as a boolean.
    fn pinned(version: &str) -> LintConfig {
        LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                grok_code: Some(version.to_string()),
                ..Default::default()
            })
            .build()
            .unwrap()
    }
    let registry = ValidatorRegistry::with_defaults();
    let sandbox = "[profiles.tiny]\nextends = \"minimal\"\nread_only = [\"/usr\"]\nread_write = [\"~/.cache\"]\nworkspace_write = true\n";
    let diagnostics = validate_content(
        Path::new(".grok/sandbox.toml"),
        sandbox,
        &pinned("1.0.81"),
        &registry,
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "GRK-SBX-002" && d.line == 2),
        "{diagnostics:?}"
    );
    let custom = "[profiles.minimal]\nextends = \"workspace\"\n";
    let diagnostics = validate_content(
        Path::new(".grok/sandbox.toml"),
        custom,
        &pinned("1.0.81"),
        &registry,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    for version in ["1.0.82", "1.0.92"] {
        let diagnostics = validate_content(
            Path::new(".grok/sandbox.toml"),
            sandbox,
            &pinned(version),
            &registry,
        );
        assert!(diagnostics.is_empty(), "{version}: {diagnostics:?}");
    }
    let diagnostics = validate_content(
        Path::new(".grok/sandbox.toml"),
        sandbox,
        &LintConfig::default(),
        &registry,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");

    let wrong = "[profiles.tiny]\nextends = \"workspace\"\nworkspace_write = \"yes\"\n";
    for version in ["1.0.81", "1.0.77"] {
        let diagnostics = validate_content(
            Path::new(".grok/sandbox.toml"),
            wrong,
            &pinned(version),
            &registry,
        );
        assert!(
            diagnostics.iter().all(|d| d.rule != "GRK-SBX-002"),
            "{version}: {diagnostics:?}"
        );
    }
    for version in ["1.0.82", "1.0.92"] {
        let diagnostics = validate_content(
            Path::new(".grok/sandbox.toml"),
            wrong,
            &pinned(version),
            &registry,
        );
        assert_eq!(diagnostics.len(), 1, "{version}: {diagnostics:?}");
        assert_eq!(
            diagnostics[0].rule, "GRK-SBX-002",
            "{version}: {diagnostics:?}"
        );
    }
    let diagnostics = validate_content(
        Path::new(".grok/sandbox.toml"),
        wrong,
        &LintConfig::default(),
        &registry,
    );
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0].rule, "GRK-SBX-002", "{diagnostics:?}");
}

#[test]
fn grok_2_0_accepts_installer_written_unified_channel() {
    // Grok Build 2.0 (changelog 2.0.5): "Switch from the legacy Grok CLI with
    // `grok update --channel unified`". The unified installer
    // (x.ai/cli/unified/install.sh, `record_channel`) selects the feed's
    // channel in config.toml and defines it: `[cli] channel = "unified"` (or
    // "unified-alpha"), `installer = "internal"` and a
    // `[cli.channels.<feed>]` table. The CLI's bundled reference types
    // `cli.channel` as "`stable` / `alpha` / `enterprise` / other": "Set it
    // to a public channel or a custom channel `cli.channels.<name>` defines;
    // Grok ignores any other value". A closed enum reported the installer's
    // own file (GRK-CFG-003).
    let registry = ValidatorRegistry::with_defaults();
    let config = LintConfig::default();
    let channel_findings = |content: &str| {
        validate_content(Path::new(".grok/config.toml"), content, &config, &registry)
            .into_iter()
            .filter(|d| d.rule == "GRK-CFG-003")
            .collect::<Vec<_>>()
    };
    for feed in ["unified", "unified-alpha"] {
        let installed = format!(
            "[cli]\nchannel = \"{feed}\"\ninstaller = \"internal\"\n\n[cli.channels.{feed}]\nbinary = \"agent-host\"\nsources = [\n    {{ url = \"https://x.ai/cli/{feed}\", auth = \"anonymous\" }},\n    {{ url = \"https://storage.googleapis.com/grok-build-public-artifacts/cli/{feed}\", auth = \"anonymous\" }},\n]\n"
        );
        // The file is linted at a project path here, so the only finding is
        // the project-scope notice for the [cli] section (GRK-CFG-002).
        let diagnostics = validate_content(
            Path::new(".grok/config.toml"),
            &installed,
            &config,
            &registry,
        );
        assert!(
            diagnostics.iter().all(|d| d.rule == "GRK-CFG-002"),
            "{feed}: {diagnostics:?}"
        );
    }

    // The public channels stay valid, and the value is "trimmed and
    // lowercased; blank means stable".
    for channel in ["", "stable", "alpha", "enterprise", " Alpha "] {
        let found = channel_findings(&format!("[cli]\nchannel = \"{channel}\"\n"));
        assert!(found.is_empty(), "{channel:?}: {found:?}");
    }

    // A name that is neither public nor defined in this file is still
    // reported: Grok ignores it.
    let found = channel_findings("[cli]\nchannel = \"nightly\"\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line, 2, "{found:?}");
    assert!(found[0].message.contains("nightly"), "{found:?}");
    // A table for another channel does not define this one.
    let found = channel_findings(
        "[cli]\nchannel = \"nightly\"\n\n[cli.channels.unified]\nbinary = \"agent-host\"\n",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    // The table that defines it clears the finding.
    let found = channel_findings(
        "[cli]\nchannel = \"nightly\"\n\n[cli.channels.nightly]\nbinary = \"grok\"\n",
    );
    assert!(found.is_empty(), "{found:?}");
    // A key under `[cli.channels]` that is not a table defines no channel.
    let found =
        channel_findings("[cli]\nchannel = \"nightly\"\n\n[cli.channels]\nnightly = false\n");
    assert_eq!(found.len(), 1, "{found:?}");
    // The field is still a string.
    let found = channel_findings("[cli]\nchannel = 7\n");
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn kiro_360_accepts_subagent_stop_hook() {
    let registry = ValidatorRegistry::with_defaults();
    let hooks = serde_json::json!([{"name":"subagent-stop","trigger":"SubagentStop","action":{"type":"command","command":"echo done"}}]);
    for (path, content, rule) in [
        (
            ".kiro/hooks/end.json",
            serde_json::json!({"version":"v1","hooks":hooks}),
            "KR-HK-012",
        ),
        (
            ".kiro/agents/demo.json",
            serde_json::json!({"name":"demo","hooks":hooks}),
            "KR-HK-005",
        ),
    ] {
        for pin in [None, Some("3.5.9"), Some("3.6.0")] {
            let config = LintConfig::builder()
                .tool_versions(agnix_core::config::ToolVersions {
                    kiro: pin.map(str::to_owned),
                    ..Default::default()
                })
                .build()
                .unwrap();
            let content = content.to_string();
            let diagnostics = validate_content(Path::new(path), &content, &config, &registry);
            let hits: Vec<_> = diagnostics.iter().filter(|d| d.rule == rule).collect();
            assert_eq!(
                hits.len(),
                usize::from(pin == Some("3.5.9")),
                "{path} {pin:?}: {diagnostics:?}"
            );
            if let Some(d) = hits.first() {
                assert_eq!(d.level, agnix_core::DiagnosticLevel::Info);
                assert!(d.message.contains("3.6.0") && d.fixes.is_empty(), "{d:?}");
            }
            let typo = content.replace("SubagentStop", "subagentStop");
            let diagnostics = validate_content(Path::new(path), &typo, &config, &registry);
            assert!(
                diagnostics
                    .iter()
                    .any(|d| d.rule == rule && d.message.contains("subagentStop")),
                "{path}: {diagnostics:?}"
            );
        }
    }
    let legacy = r#"{"name":"demo","hooks":{"SubagentStop":[{"command":"echo done"}]}}"#;
    let diagnostics = validate_content(
        Path::new(".kiro/agents/demo.json"),
        legacy,
        &LintConfig::default(),
        &registry,
    );
    assert!(
        diagnostics.iter().any(|d| d.rule == "KR-HK-005"),
        "{diagnostics:?}"
    );
}
