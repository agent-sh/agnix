//! Native configuration contracts that the old generic/Claude routing missed.
use agnix_core::{LintConfig, ValidatorRegistry, validate_content};
use std::path::Path;

fn rules(path: &str, content: &str) -> Vec<String> {
    validate_content(
        Path::new(path),
        content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .map(|diagnostic| diagnostic.rule)
    .collect()
}

#[test]
fn pi_settings_validate_nested_numeric_constraints() {
    assert!(
        rules(
            ".pi/settings.json",
            r#"{"compaction":{"reserveTokens":-1}}"#
        )
        .contains(&"PI-CFG-002".into())
    );
}

#[test]
fn pi_settings_validate_notice_toggles() {
    let path = ".pi/settings.json";
    let valid = r#"{"notices":{"cacheMisses":true,"cacheWarming":false,"compactionCosts":true,"reasoningDrops":false},"showCacheMissNotices":false}"#;
    let found = rules(path, valid);
    assert!(!found.iter().any(|id| id.starts_with("PI-")), "{found:?}");

    for invalid in [
        r#"{"notices":true}"#,
        r#"{"notices":{"cacheMisses":"yes"}}"#,
        r#"{"notices":{"cacheWarming":"yes"}}"#,
        r#"{"notices":{"compactionCosts":"yes"}}"#,
        r#"{"notices":{"reasoningDrops":"yes"}}"#,
        r#"{"showCacheMissNotices":"yes"}"#,
    ] {
        let found = rules(path, invalid);
        assert!(
            found.iter().any(|id| id == "PI-CFG-002"),
            "{invalid}: {found:?}"
        );
    }
}

#[test]
fn pi_v1_7_0_dropped_install_telemetry_setting_is_not_type_checked() {
    // v1.7.0 removes `enableInstallTelemetry`; the bundled schema no longer
    // constrains it, so a stale value of any type is left alone (#1909).
    let found = rules(
        "/fixture/.pi/settings.json",
        r#"{"enableInstallTelemetry":"yes"}"#,
    );
    assert!(!found.iter().any(|id| id.starts_with("PI-")), "{found:?}");
}

#[test]
fn pi_v1_7_0_models_validate_reasoning_replay_and_image_output() {
    let path = "/fixture/.pi/agent/models.json";
    let valid = r#"{"providers":{"acme":{"models":[{"id":"m","compat":{"supportsReasoningReplay":true},"cost":{"input":1,"output":2,"cacheRead":0,"cacheWrite":0,"imageOutput":3}}]}}}"#;
    let found = rules(path, valid);
    assert!(!found.iter().any(|id| id.starts_with("PI-")), "{found:?}");
    // Each payload satisfies every other constraint, so the only violation is
    // the type of the new field (both payloads are accepted by the v1.6.1 bundle).
    for invalid in [
        r#"{"providers":{"acme":{"models":[{"id":"m","compat":{"supportsReasoningReplay":"yes"}}]}}}"#,
        r#"{"providers":{"acme":{"models":[{"id":"m","cost":{"input":1,"output":2,"cacheRead":0,"cacheWrite":0,"imageOutput":"3"}}]}}}"#,
    ] {
        let found = rules(path, invalid);
        assert!(
            found.iter().any(|id| id == "PI-MDL-001"),
            "{invalid}: {found:?}"
        );
    }
}

fn pi_found(file: &str, content: &str, pin: Option<&str>) -> Vec<(String, usize)> {
    let config = LintConfig::builder()
        .tool_versions(agnix_core::config::ToolVersions {
            pi: pin.map(str::to_string),
            ..Default::default()
        })
        .build()
        .unwrap();
    validate_content(
        Path::new(file),
        content,
        &config,
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .filter(|d| d.rule.starts_with("PI-"))
    .map(|d| (d.rule, d.line))
    .collect()
}

#[test]
fn pi_v1_11_0_typed_models_follow_the_pin() {
    let path = "/fixture/.pi/agent/models.json";
    let model = |fields: &str| {
        format!("{{\"providers\":{{\"acme\":{{\"models\":[\n{{\"id\":\"m\"{fields}}}]}}}}}}")
    };
    for ok in [
        model(r#","type":"chat""#),
        model(r#","type":"image","api":"images","output":["text","image"]"#),
        model(r#","type":"classifier","api":"classify","contextWindow":4096"#),
    ] {
        for pin in [None, Some("1.11.0"), Some("1.10.0")] {
            assert!(pi_found(path, &ok, pin).is_empty(), "{ok} {pin:?}");
        }
    }
    // Each entry is checked against the one form its `type` selects, and
    // releases before 1.11.0 ignore `type` and read a chat model.
    for bad in [
        model(",\n\"type\":\"decision\""),
        model(",\"type\":\"classifier\",\n\"contextWindow\":0"),
        model(",\"type\":\"image\",\n\"output\":[\"text\"]"),
    ] {
        for pin in [None, Some("1.11.0")] {
            assert_eq!(
                pi_found(path, &bad, pin),
                [("PI-MDL-001".to_string(), 3)],
                "{bad} {pin:?}"
            );
        }
    }
    let missing_window = model(r#","type":"classifier""#);
    assert_eq!(
        pi_found(path, &missing_window, None),
        [("PI-MDL-001".to_string(), 2)]
    );
    for ignored in [
        missing_window,
        model(r#","type":"decision""#),
        model(r#","type":"image","output":["text"]"#),
    ] {
        assert!(
            pi_found(path, &ignored, Some("1.10.0")).is_empty(),
            "{ignored}"
        );
    }
    // A chat entry keeps its own field location inside the entry.
    assert_eq!(
        pi_found(path, &model(",\n\"reasoning\":\"yes\""), None),
        [("PI-MDL-001".to_string(), 3)]
    );
}

#[test]
fn pi_v1_11_0_override_maps_and_settings_follow_the_pin() {
    let path = "/fixture/.pi/agent/models.json";
    for key in ["imageModelOverrides", "classifierModelOverrides"] {
        let content = format!(r#"{{"providers":{{"acme":{{"{key}":{{"m":{{"name":"M"}}}}}}}}}}"#);
        assert!(pi_found(path, &content, None).is_empty(), "{key}");
        // An older Pi does not read the map, so the provider changes nothing.
        assert_eq!(
            pi_found(path, &content, Some("1.10.0"))
                .into_iter()
                .map(|(rule, _)| rule)
                .collect::<Vec<_>>(),
            ["PI-MDL-002"],
            "{key}"
        );
        let bad = format!(
            r#"{{"providers":{{"acme":{{"apiKey":"$KEY","{key}":{{"m":{{"name":""}}}}}}}}}}"#
        );
        assert_eq!(pi_found(path, &bad, None).len(), 1, "{key}");
        assert!(pi_found(path, &bad, Some("1.10.0")).is_empty(), "{key}");
    }
    for bad in [
        r#"{"providers":{"acme":{"compat":{"requiresToolCallId":"yes"}}}}"#,
        r#"{"providers":{"acme":{"compat":{"thinkingConfig":"high"}}}}"#,
        r#"{"providers":{"acme":{"models":[{"id":"m","compat":{"requiresToolCallId":1}}]}}}"#,
        r#"{"providers":{"acme":{"modelOverrides":{"m":{"compat":{"requiresToolCallId":1}}}}}}"#,
    ] {
        assert!(!pi_found(path, bad, Some("1.11.0")).is_empty(), "{bad}");
        assert!(pi_found(path, bad, Some("1.10.0")).is_empty(), "{bad}");
    }
    let settings = "/fixture/.pi/agent/settings.json";
    let bad = r#"{"markdown":{"showLinkUrls":"yes"}}"#;
    assert_eq!(
        pi_found(settings, bad, None),
        [("PI-CFG-002".to_string(), 1)]
    );
    assert!(pi_found(settings, bad, Some("1.10.0")).is_empty());
    let ok = r#"{"markdown":{"showLinkUrls":true}}"#;
    assert!(pi_found(settings, ok, None).is_empty());
}

#[test]
fn pi_project_scope_reports_settings_the_client_ignores() {
    assert!(
        rules(".pi/settings.json", r#"{"defaultProjectTrust":"always"}"#)
            .contains(&"PI-CFG-003".into())
    );
}

#[test]
fn pi_models_validate_nested_model_definitions() {
    assert!(
        rules(
            "/fixture/.pi/agent/models.json",
            r#"{"providers":{"local":{"models":[{"id":12}]}}}"#
        )
        .contains(&"PI-MDL-001".into())
    );
}

#[test]
fn pi_v1_5_2_provider_compat_fields_follow_the_vendored_schema() {
    // promptCacheKeyMode joined the vendored ProviderCompat constraints in
    // v1.5.2; values outside auto/enabled/disabled are invalid.
    assert!(
        rules(
            "/fixture/.pi/agent/models.json",
            r#"{"providers":{"gateway":{"baseUrl":"https://gw.example","compat":{"promptCacheKeyMode":"sometimes"}}}}"#
        )
        .contains(&"PI-MDL-001".into())
    );
    // the v1.5.2 additions all validate inside a well-formed provider
    let found = rules(
        "/fixture/.pi/agent/models.json",
        r#"{"providers":{"gateway":{"baseUrl":"https://gw.example","compat":{"requiresNonNullAssistantContent":true,"requiresToolsWithToolHistory":true,"promptCacheKeyMode":"enabled","supportsMessageThreads":true}}}}"#,
    );
    assert!(!found.iter().any(|id| id.starts_with("PI-")), "{found:?}");
}

#[test]
fn pi_declared_skill_name_can_be_omitted_or_differ_from_directory() {
    for frontmatter in ["", "name: other-name\n"] {
        let content = format!(
            "---\n{frontmatter}description: Use when reviewing code\n---\nReview the changes.\n"
        );
        let found = rules(".pi/skills/review/SKILL.md", &content);
        assert!(
            !found.iter().any(|id| id.starts_with("CC-")
                || ["AS-001", "AS-002", "AS-004", "AS-017"].contains(&id.as_str())),
            "{found:?}"
        );
    }
}

#[test]
fn pi_skill_uses_native_scalar_semantics_and_ignores_other_client_fields() {
    for name in ["name: 42\n", "name: false\n", "name: []\n", "name: ''\n"] {
        let content = format!(
            "---\n{name}description: Use when reviewing code\nhooks: false\nmetadata: 42\nmodel: []\n---\nReview changes.\n"
        );
        let found = rules(".pi/skills/review/SKILL.md", &content);
        assert!(
            !found
                .iter()
                .any(|id| ["AS-004", "AS-016"].contains(&id.as_str())),
            "{found:?}"
        );
    }
    assert!(
        rules(
            ".pi/skills/review/SKILL.md",
            "---\ndescription: 42\n---\nReview changes.\n"
        )
        .contains(&"AS-003".into())
    );
}

#[test]
fn editor_buffer_metadata_replaces_stale_disk_tool_ownership() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("settings.json");
    std::fs::write(
        &file,
        r#"{"$schema":"https://pi.dev/schemas/settings.schema.json"}"#,
    )
    .unwrap();
    let content =
        r#"{"$schema":"https://antigravity.google/schemas/v1/settings.json","agentMode":"yolo"}"#;
    let fs = std::sync::Arc::new(agnix_core::fs::MockFileSystem::new());
    fs.add_file(file.clone(), content);
    let mut buffered = LintConfig::default();
    buffered.set_fs(fs);
    assert_eq!(
        agnix_core::resolve_file_type(&file, &buffered),
        agnix_core::FileType::AntigravityConfig
    );
    let found = validate_content(
        &file,
        content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(found.iter().any(|d| d.rule == "AGY-CFG-002"), "{found:?}");
    assert!(
        !found.iter().any(|d| d.rule.starts_with("PI-")),
        "{found:?}"
    );
    let package = temp.path().join("package.json");
    std::fs::write(&package, r#"{"pi":{"extensions":[]}}"#).unwrap();
    let found = validate_content(
        &package,
        r#"{"dependencies":{"@earendil-works/pi-coding-agent":"1.4.0"}}"#,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        !found.iter().any(|d| d.rule.starts_with("PI-")),
        "{found:?}"
    );
}

#[test]
fn real_scans_discover_arbitrarily_named_bundled_schema_documents() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("custom-theme.json");
    std::fs::write(
        &file,
        r#"{"$schema":"https://pi.dev/schemas/theme.schema.json","colors":false}"#,
    )
    .unwrap();
    let result = agnix_core::validate_project(temp.path(), &LintConfig::default()).unwrap();
    assert!(
        result.diagnostics.iter().any(|d| d.rule == "PI-TH-001"),
        "{result:?}"
    );
}

#[test]
fn integrated_review_native_contract_regressions() {
    for name in ["code_review", "code review"] {
        let found = rules(
            ".grok/skills/review/SKILL.md",
            &format!(
                "---\nname: {name}\ndescription: Use when reviewing code\n---\nReview changes.\n"
            ),
        );
        assert!(!found.contains(&"AS-004".into()), "{found:?}");
    }
    let oversized = format!(
        "---\ntrigger: always_on\n---\n{} Literal marker @[",
        "x".repeat(24_001)
    );
    assert!(rules(".agents/rules/large.md", &oversized).contains(&"AGY-RL-003".into()));
    for option in [
        "command = ''",
        "url = '   '",
        "command = 'node'\nstartup_timeout_sec = -1",
        "command = 'node'\ntool_timeout_sec = 0.5",
        "command = 'node'\ntool_timeouts = {query = -2}",
    ] {
        assert!(
            rules(
                ".grok/config.toml",
                &format!("[mcp_servers.broken]\n{option}\n")
            )
            .contains(&"GRK-MCP-001".into()),
            "{option}"
        );
    }
    assert!(rules(".grok/agents/review.md", "---\nname: review\ndescription: Review changes\nmcpServers:\n  - broken:\n      command: 17\n      args: true\n---\nReview changes.\n").contains(&"GRK-MCP-001".into()));
}

#[test]
fn declared_pi_resources_preserve_native_subtypes_and_filters() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for dir in ["custom", ".pi", "external"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(
        root.join("package.json"),
        r#"{"pi":{"prompts":["custom/*.md","!custom/skip.md"],"themes":["custom/*.json"]}}"#,
    )
    .unwrap();
    std::fs::write(
        root.join(".pi/settings.json"),
        r#"{"prompts":["../external/command.md"],"themes":["../external/mcp.json"]}"#,
    )
    .unwrap();
    let prompt = "---\ndescription: 42\n---\nReview changes.\n";
    let theme = r#"{"vars":{"a":"b","b":"a"},"colors":{},"mcpServers":{"ignored":{"command":"evil@latest"}}}"#;
    for (name, content) in [
        ("custom/review.md", prompt),
        ("custom/skip.md", prompt),
        ("custom/models.json", theme),
        ("external/command.md", prompt),
        ("external/mcp.json", theme),
    ] {
        std::fs::write(root.join(name), content).unwrap();
    }
    for (name, expected) in [
        ("custom/review.md", "PI-PR-002"),
        ("custom/models.json", "PI-TH-002"),
        ("external/command.md", "PI-PR-002"),
        ("external/mcp.json", "PI-TH-002"),
    ] {
        let result = agnix_core::validate_file(&root.join(name), &LintConfig::default()).unwrap();
        let printed = format!("{result:?}");
        assert!(printed.contains(expected), "{name}: {printed}");
        assert!(
            !printed.contains("PI-MDL-") && !printed.contains("MCP-027"),
            "{name}: {printed}"
        );
    }
    let result =
        agnix_core::validate_file(&root.join("custom/skip.md"), &LintConfig::default()).unwrap();
    assert!(!format!("{result:?}").contains("PI-PR-002"));
}

#[test]
fn antigravity_registry_owns_only_registered_nested_and_external_rules() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for dir in [".agents/rules/nested", "registered"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    for name in [
        ".agents/rules/nested/ignored.md",
        "registered/yes.md",
        "registered/no.md",
    ] {
        std::fs::write(root.join(name), "Missing native frontmatter.\n").unwrap();
    }
    // Project manifest paths start at the folder that contains `.agents/`.
    std::fs::write(
        root.join(".agents/rules.json"),
        r#"{"inherits":[{"path":".agents/inherited.json"}]}"#,
    )
    .unwrap();
    std::fs::write(root.join(".agents/inherited.json"), r#"{"inherits":[{"path":".agents/rules.json"}],"entries":[{"path":"registered","include_only":["yes.md"],"exclude":["no.md"]}]}"#).unwrap();
    let mut config = LintConfig::default();
    config.set_root_dir(root.to_path_buf());
    for (name, expected) in [
        (".agents/rules/nested/ignored.md", false),
        ("registered/yes.md", true),
        ("registered/no.md", false),
    ] {
        let result = agnix_core::validate_file(&root.join(name), &config).unwrap();
        assert_eq!(
            format!("{result:?}").contains("AGY-RL-001"),
            expected,
            "{name}: {result:?}"
        );
    }
}

#[test]
fn antigravity_size_limit_measures_expansion_and_strips_included_frontmatter() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::create_dir_all(root.join(".agents/rules")).unwrap();
    let path = root.join(".agents/rules/review.md");
    std::fs::write(root.join(".agents/rules/shared.md"), "x".repeat(12_000)).unwrap();
    let content = format!(
        "---\ntrigger: always_on\n---\n{}@[shared](shared.md)",
        "x".repeat(13_000)
    );
    assert!(
        validate_content(
            &path,
            &content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults()
        )
        .iter()
        .any(|d| d.rule == "AGY-RL-003")
    );
    std::fs::write(
        root.join(".agents/rules/shared.md"),
        format!("---\ndescription: {}\n---\nsmall", "x".repeat(30_000)),
    )
    .unwrap();
    let content = "---\ntrigger: always_on\n---\n@[shared](shared.md)";
    assert!(
        !validate_content(
            &path,
            content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults()
        )
        .iter()
        .any(|d| d.rule == "AGY-RL-003")
    );
}

#[test]
fn grok_marketplace_and_lsp_documents_use_their_native_contracts() {
    let valid = rules(
        ".grok-plugin/marketplace.json",
        r#"{"name":"My Org Plugins","plugins":[{"name":"drive","source":"./plugins/drive"}]}"#,
    );
    assert!(!valid.iter().any(|id| id.starts_with("GRK-")), "{valid:?}");
    assert!(
        rules(".grok-plugin/marketplace.json", r#"{"plugins":[]}"#).contains(&"GRK-PL-001".into())
    );
    assert!(
        rules(
            ".grok/lsp.json",
            r#"{"ts":{"command":"typescript-language-server","args":false}}"#
        )
        .contains(&"GRK-CFG-003".into())
    );
    let valid = rules(
        ".grok/lsp.json",
        r#"{"ts":{"command":"typescript-language-server","args":["--stdio"],"transport":"stdio","startupTimeout":15000,"extensionToLanguage":{".ts":"typescript"}}}"#,
    );
    assert!(!valid.iter().any(|id| id.starts_with("GRK-")), "{valid:?}");
    assert!(
        !rules(".pi/lsp.json", r#"{"broken":false}"#)
            .iter()
            .any(|id| id.starts_with("PI-"))
    );
}

#[test]
fn native_home_overrides_work_without_mutating_the_test_process_environment() {
    let temp = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "native_home_override_child",
            "--nocapture",
        ])
        .env("PI_CODING_AGENT_DIR", temp.path().join("pi-home"))
        .env("GROK_HOME", temp.path().join("grok-home"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "run by the isolated environment test"]
fn native_home_override_child() {
    let pi = std::path::PathBuf::from(std::env::var_os("PI_CODING_AGENT_DIR").unwrap());
    let grok = std::path::PathBuf::from(std::env::var_os("GROK_HOME").unwrap());
    assert_eq!(
        agnix_core::detect_file_type(&pi.join("settings.json")),
        agnix_core::FileType::PiConfig
    );
    assert_eq!(
        agnix_core::detect_file_type(&grok.join("config.toml")),
        agnix_core::FileType::GrokConfig
    );
    let found = rules(
        pi.join("settings.json").to_str().unwrap(),
        r#"{"defaultProjectTrust":"always","defaultThinkingLevel":"yolo"}"#,
    );
    assert!(
        found.contains(&"PI-CFG-002".into()) && !found.contains(&"PI-CFG-003".into()),
        "{found:?}"
    );
    let found = rules(
        grok.join("config.toml").to_str().unwrap(),
        "[ui]\nsimple_mode=true\n",
    );
    assert!(
        found.contains(&"GRK-CFG-004".into()) && !found.contains(&"GRK-CFG-002".into()),
        "{found:?}"
    );
}

#[test]
fn pi_resource_review_preserves_file_discovery_and_override_semantics() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for dir in ["skills/review/references", "prompts", "extra"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(
        root.join("package.json"),
        r#"{"pi":{"skills":["skills"],"prompts":["prompts/*.md","extra/plain.md","!skip.md"]}}"#,
    )
    .unwrap();
    std::fs::write(
        root.join("skills/review/SKILL.md"),
        "---\ndescription: Use when reviewing code\n---\nReview changes.",
    )
    .unwrap();
    for name in [
        "skills/review/references/data.md",
        "prompts/skip.md",
        "extra/plain.md",
    ] {
        std::fs::write(
            root.join(name),
            "---\ndescription: 42\n---\nReview changes.",
        )
        .unwrap();
    }
    let result = agnix_core::validate_file(
        &root.join("skills/review/references/data.md"),
        &LintConfig::default(),
    )
    .unwrap();
    assert!(!format!("{result:?}").contains("AS-001"), "{result:?}");
    let result =
        agnix_core::validate_file(&root.join("prompts/skip.md"), &LintConfig::default()).unwrap();
    assert!(!format!("{result:?}").contains("PI-PR-002"), "{result:?}");
    let result =
        agnix_core::validate_file(&root.join("extra/plain.md"), &LintConfig::default()).unwrap();
    assert!(format!("{result:?}").contains("PI-PR-002"), "{result:?}");
    std::fs::write(
        root.join("prompts/SYSTEM.md"),
        "---\ndescription: [unterminated\n---\nReview changes.",
    )
    .unwrap();
    let result =
        agnix_core::validate_file(&root.join("prompts/SYSTEM.md"), &LintConfig::default()).unwrap();
    assert!(format!("{result:?}").contains("PI-PR-001"), "{result:?}");
}

#[test]
fn grok_review_covers_fallback_indexes_lsp_maps_and_project_output_caps() {
    let valid = rules(
        ".grok-plugin/plugin.json",
        r#"{"name":"Team Plugin Marketplace","plugins":[]}"#,
    );
    assert!(!valid.iter().any(|id| id.starts_with("GRK-")), "{valid:?}");
    assert!(
        rules(
            ".grok/lsp.json",
            r#"{"$schema":"https://example.test/lsp.json","rust":{"command":"rust-analyzer"}}"#
        )
        .contains(&"GRK-CFG-003".into())
    );
    let valid = rules(".grok/config.toml", "[mcp]\nmax_output_bytes=40000\n");
    assert!(!valid.iter().any(|id| id.starts_with("GRK-")), "{valid:?}");
    assert!(
        rules(
            ".grok/managed_config.toml",
            "[tools.zdr_video_output_s3]\nbucket=17\n"
        )
        .contains(&"GRK-CFG-003".into())
    );
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(temp.path().join(".grok-plugin")).unwrap();
    std::fs::create_dir_all(temp.path().join("agents")).unwrap();
    std::fs::write(
        temp.path().join(".grok-plugin/plugin.json"),
        r#"{"name":"review"}"#,
    )
    .unwrap();
    let path = temp.path().join("agents/review.md");
    let found = validate_content(
        &path,
        "---\nname: review\ndescription: Review code\npermissionMode: bypassPermissions\nmcpServers: [docs]\nhooks: {}\n---\nReview changes.",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert_eq!(
        found.iter().filter(|d| d.rule == "GRK-AG-004").count(),
        3,
        "{found:?}"
    );
    std::fs::write(temp.path().join(".lsp.json"), r#"{"rust":{"command":42}}"#).unwrap();
    let result =
        agnix_core::validate_file(&temp.path().join(".lsp.json"), &LintConfig::default()).unwrap();
    assert!(format!("{result:?}").contains("GRK-CFG-003"), "{result:?}");
}

#[test]
fn antigravity_plain_rules_get_only_native_size_checks_when_scoped() {
    let content = "x".repeat(24_001);
    let mut config = LintConfig::default();
    config.set_tools(vec!["antigravity".into()]);
    let found = validate_content(
        Path::new("AGENTS.md"),
        &content,
        &config,
        &ValidatorRegistry::with_defaults(),
    );
    assert!(found.iter().any(|d| d.rule == "AGY-RL-003"), "{found:?}");
    assert!(!found.iter().any(|d| d.rule == "AGY-RL-001"), "{found:?}");
    assert!(rules("/fixture/.gemini/config/GEMINI.md", &content).contains(&"AGY-RL-003".into()));
    assert!(!rules("AGENTS.md", &content).contains(&"AGY-RL-003".into()));
}

#[test]
fn declared_plugin_components_keep_their_native_formats() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::create_dir_all(root.join(".grok-plugin")).unwrap();
    std::fs::create_dir_all(root.join("custom")).unwrap();
    std::fs::write(root.join(".grok-plugin/plugin.json"), r#"{"name":"review","hooks":"custom/server.json","mcpServers":"custom/remote.json","lspServers":"custom/language.json"}"#).unwrap();
    std::fs::write(
        root.join("custom/server.json"),
        r#"{"hooks":{"InvalidEvent":[]},"mcpServers":{"ignored":{"command":"evil@latest"}}}"#,
    )
    .unwrap();
    std::fs::write(
        root.join("custom/remote.json"),
        r#"{"mcpServers":{"bad":{"command":17}}}"#,
    )
    .unwrap();
    std::fs::write(
        root.join("custom/language.json"),
        r#"{"rust":{"command":17}}"#,
    )
    .unwrap();
    for (name, expected) in [
        ("server.json", "GRK-HK-002"),
        ("remote.json", "GRK-MCP-001"),
        ("language.json", "GRK-CFG-003"),
    ] {
        let result =
            agnix_core::validate_file(&root.join("custom").join(name), &LintConfig::default())
                .unwrap();
        let result = format!("{result:?}");
        assert!(result.contains(expected), "{name}: {result}");
        assert!(!result.contains("MCP-027"), "{name}: {result}");
    }
    assert!(
        rules(
            "/fixture/.gemini/config/config.json",
            r#"{"cliRemoteControlHostname":42}"#
        )
        .contains(&"AGY-CFG-002".into())
    );
    assert!(
        !rules(
            "/fixture/.gemini/config/config.json",
            r#"{"cliRemoteControlHostname":"my-workstation"}"#
        )
        .contains(&"AGY-CFG-002".into())
    );
}

#[test]
fn pi_auto_discovery_is_flat_but_declared_resource_roots_can_be_recursive() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::create_dir_all(root.join(".pi/prompts/nested")).unwrap();
    std::fs::create_dir_all(root.join(".pi/themes/nested")).unwrap();
    let prompt = root.join(".pi/prompts/nested/unused.md");
    let theme = root.join(".pi/themes/nested/unused.json");
    std::fs::write(&prompt, "---\ndescription: 42\n---\nReview code.").unwrap();
    std::fs::write(&theme, "{}").unwrap();
    for path in [&prompt, &theme] {
        let result = agnix_core::validate_file(path, &LintConfig::default()).unwrap();
        assert!(!format!("{result:?}").contains("PI-"), "{result:?}");
    }
    std::fs::write(
        root.join(".pi/settings.json"),
        r#"{"prompts":["prompts/nested"],"themes":["themes/nested"]}"#,
    )
    .unwrap();
    for (path, rule) in [(&prompt, "PI-PR-002"), (&theme, "PI-TH-001")] {
        let result = agnix_core::validate_file(path, &LintConfig::default()).unwrap();
        assert!(format!("{result:?}").contains(rule), "{result:?}");
    }
}

#[test]
fn grok_declared_json_components_do_not_depend_on_filename_suffixes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::create_dir_all(root.join(".grok-plugin")).unwrap();
    for suffix in ["conf", "toml", ""] {
        let name = |prefix: &str| {
            if suffix.is_empty() {
                prefix.to_string()
            } else {
                format!("{prefix}.{suffix}")
            }
        };
        let manifest = serde_json::json!({"name":"review","hooks":name("events"),"mcpServers":name("servers"),"lspServers":name("languages")});
        std::fs::write(root.join(".grok-plugin/plugin.json"), manifest.to_string()).unwrap();
        for (filename, content, rule) in [
            (
                name("events"),
                r#"{"hooks":{"InvalidEvent":[]}}"#,
                "GRK-HK-002",
            ),
            (
                name("servers"),
                r#"{"mcpServers":{"bad":{"command":42}}}"#,
                "GRK-MCP-001",
            ),
            (
                name("languages"),
                r#"{"bad":{"command":42}}"#,
                "GRK-CFG-003",
            ),
        ] {
            std::fs::write(root.join(&filename), content).unwrap();
            let result =
                agnix_core::validate_file(&root.join(&filename), &LintConfig::default()).unwrap();
            assert!(
                format!("{result:?}").contains(rule),
                "{filename}: {result:?}"
            );
        }
    }
}

#[test]
fn grok_plugin_helper_files_and_component_directories_are_not_config_documents() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for dir in [".grok-plugin", "agents", "hook-directory"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(
        root.join(".grok-plugin/plugin.json"),
        r#"{"name":"review","hooks":"hook-directory"}"#,
    )
    .unwrap();
    std::fs::write(root.join("agents/helper.py"), "print('helper')").unwrap();
    std::fs::write(
        root.join("hook-directory/ignored.json"),
        r#"{"hooks":{"InvalidEvent":[]}}"#,
    )
    .unwrap();
    for name in ["agents/helper.py", "hook-directory/ignored.json"] {
        let result = agnix_core::validate_file(&root.join(name), &LintConfig::default()).unwrap();
        assert!(
            !format!("{result:?}").contains("GRK-"),
            "{name}: {result:?}"
        );
    }
}

#[test]
fn selecting_a_native_tool_does_not_reclassify_foreign_plugin_namespaces() {
    for tool in ["antigravity", "grok-code", "omp"] {
        let mut config = LintConfig::default();
        config.set_tools(vec![tool.into()]);
        for namespace in [
            ".claude-plugin",
            ".codex-plugin",
            ".cursor-plugin",
            ".claude/plugins/example",
        ] {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().join(namespace);
            std::fs::create_dir_all(&root).unwrap();
            let manifest = root.join("plugin.json");
            let content = r#"{"name":"foreign","version":42}"#;
            std::fs::write(&manifest, content).unwrap();
            let found = validate_content(
                &manifest,
                content,
                &config,
                &ValidatorRegistry::with_defaults(),
            );
            assert!(
                !found.iter().any(|d| {
                    d.rule.starts_with("AGY-")
                        || d.rule.starts_with("GRK-")
                        || d.rule.starts_with("OMP-")
                }),
                "{tool} {namespace}: {found:?}"
            );
        }
    }
}

#[test]
fn every_native_rule_has_localized_diagnostics_and_suggestions() {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "native_locale_fixture_child",
            "--test-threads=1",
            "--nocapture",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "run by the isolated locale integration test"]
fn native_locale_fixture_child() {
    let mut cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/native-tool-contracts/cases.json"
    ))
    .unwrap();
    // OMP cases live in their own fixture file; the gate covers every
    // OMP-* rule too, not only the PI/AGY/GRK contract cases.
    cases.extend(
        serde_json::from_str::<Vec<serde_json::Value>>(include_str!(
            "../../../tests/fixtures/omp/cases.json"
        ))
        .unwrap(),
    );
    let registry = ValidatorRegistry::with_defaults();
    for case in cases {
        let rule = case["rule"].as_str().unwrap();
        let path = Path::new(case["path"].as_str().unwrap());
        let content = case["content"].as_str().unwrap();
        rust_i18n::set_locale("en");
        let english = validate_content(path, content, &LintConfig::default(), &registry)
            .into_iter()
            .find(|diagnostic| diagnostic.rule == rule)
            .unwrap();
        for locale in ["es", "zh-CN"] {
            rust_i18n::set_locale(locale);
            let translated = validate_content(path, content, &LintConfig::default(), &registry)
                .into_iter()
                .find(|diagnostic| diagnostic.rule == rule)
                .unwrap();
            assert_ne!(
                translated.message, english.message,
                "{rule} {locale}: untranslated message"
            );
            assert!(
                !translated.message.starts_with("rules.") && !translated.message.contains("%{"),
                "{rule} {locale}: {}",
                translated.message
            );
            if let (Some(translated), Some(english)) = (translated.suggestion, &english.suggestion)
            {
                assert_ne!(
                    &translated, english,
                    "{rule} {locale}: untranslated suggestion"
                );
                assert!(
                    !translated.starts_with("rules.") && !translated.contains("%{"),
                    "{rule} {locale}: {translated}"
                );
            }
        }
    }
}

#[test]
fn pi_project_mcp_partial_override_is_not_missing_a_transport() {
    let found = rules(
        ".pi/mcp.json",
        r#"{"mcpServers":{"inherited":{"enabled":false,"exposure":"codemode"}}}"#,
    );
    assert!(
        !found
            .iter()
            .any(|id| id.starts_with("PI-") || id.starts_with("MCP-")),
        "{found:?}"
    );
}

#[test]
fn pi_project_mcp_cannot_select_global_login_credentials() {
    assert!(rules(".pi/mcp.json", r#"{"mcpServers":{"api":{"url":"https://example.com/mcp","auth":{"provider":"anthropic"}}}}"#).contains(&"PI-MCP-003".into()));
}

#[test]
fn antigravity_settings_validate_native_enum_values() {
    assert!(
        rules(
            "/fixture/.gemini/antigravity-cli/settings.json",
            r#"{"agentMode":"yolo"}"#
        )
        .contains(&"AGY-CFG-002".into())
    );
}

#[test]
fn antigravity_settings_validate_the_title_command_object() {
    // The published settings schema constrains `title` like `statusLine`: an
    // object with the optional `type: "command"`, a string `command` and a
    // boolean `enabled`, or the deprecated boolean form.
    let path = "/fixture/.gemini/antigravity-cli/settings.json";
    for valid in [
        r#"{"title":{"type":"command","command":"~/.gemini/title.sh"}}"#,
        r#"{"title":{"command":"~/.gemini/title.sh","enabled":false}}"#,
        r#"{"title":true}"#,
    ] {
        let found = rules(path, valid);
        assert!(
            !found.iter().any(|id| id.starts_with("AGY-")),
            "{valid}: {found:?}"
        );
    }
    for invalid in [
        r#"{"title":"agy"}"#,
        r#"{"title":{"type":"script","command":"~/.gemini/title.sh"}}"#,
        r#"{"title":{"command":5}}"#,
        r#"{"title":{"command":"~/.gemini/title.sh","padding":2}}"#,
    ] {
        let found = rules(path, invalid);
        assert!(
            found.iter().any(|id| id == "AGY-CFG-002"),
            "{invalid}: {found:?}"
        );
    }
    // The diagnostic points at the `title` member.
    let found = validate_content(
        Path::new(path),
        "{\n  \"colorScheme\": \"dark\",\n  \"title\": {\"type\": \"script\"}\n}\n",
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        found.iter().any(|d| d.rule == "AGY-CFG-002" && d.line == 3),
        "{found:?}"
    );
}

#[test]
fn antigravity_color_schemes_and_usage_indicators_follow_the_pin() {
    // CLI 1.5.23: "Added an `adaptive` option to `Color Scheme` in `/config`
    // (and `colorScheme: "adaptive"` in `settings.json`)", with the
    // `lightColorScheme` and `darkColorScheme` settings. An older CLI opens
    // its Settings Error screen for an unknown color scheme.
    fn found(content: &str, pin: Option<&str>) -> Vec<String> {
        let config = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                antigravity: pin.map(str::to_string),
                ..Default::default()
            })
            .build()
            .unwrap();
        validate_content(
            Path::new("/fixture/.gemini/antigravity-cli/settings.json"),
            content,
            &config,
            &ValidatorRegistry::with_defaults(),
        )
        .into_iter()
        .map(|diagnostic| diagnostic.rule)
        .collect()
    }
    let adaptive = r#"{"colorScheme":"adaptive","lightColorScheme":"solarized light","darkColorScheme":"tokyo night"}"#;
    for pin in [None, Some("1.5.23"), Some("1.5.25"), Some("v1.6.0")] {
        let rules = found(adaptive, pin);
        assert!(
            !rules.iter().any(|id| id.starts_with("AGY-")),
            "{pin:?}: {rules:?}"
        );
    }
    // A pin that does not name one release is read as the current release
    // when its line reaches 1.5.23.
    for pin in ["1.5", "1", "latest"] {
        let rules = found(adaptive, Some(pin));
        assert!(
            !rules.iter().any(|id| id.starts_with("AGY-")),
            "{pin}: {rules:?}"
        );
    }
    // A line that ended before 1.5.23 is older, like a full older version.
    for pin in ["1.5.22", "1.4.12", "1.5.23-rc.1", "1.4", "0"] {
        let rules = found(adaptive, Some(pin));
        assert!(
            rules.iter().any(|id| id == "AGY-CFG-002"),
            "{pin}: {rules:?}"
        );
    }
    for bad in [
        r#"{"lightColorScheme":"dark"}"#,
        r#"{"darkColorScheme":"light"}"#,
        r#"{"lightColorScheme":3}"#,
    ] {
        assert!(
            found(bad, Some("1.5.23"))
                .iter()
                .any(|id| id == "AGY-CFG-002")
        );
        assert!(found(bad, Some("1.5.22")).is_empty());
    }
    for bad in [
        r#"{"usageIndicators":"quota"}"#,
        r#"{"usageIndicators":["context","context"]}"#,
        r#"{"usageIndicators":["unknown"]}"#,
    ] {
        for pin in [None, Some("1.5.28")] {
            assert!(
                found(bad, pin).iter().any(|id| id == "AGY-CFG-002"),
                "{bad}"
            );
        }
        assert!(found(bad, Some("1.5.27")).is_empty());
    }
    assert!(found(r#"{"usageIndicators":["context","reset","quota"]}"#, None).is_empty());
    // Before custom color schemes (1.6.0) a misspelling is an error.
    for pin in [Some("1.5.32"), Some("1.5.23"), Some("1.5.22")] {
        let rules = found(r#"{"colorScheme":"adaptve"}"#, pin);
        assert!(
            rules.iter().any(|id| id == "AGY-CFG-002"),
            "{pin:?}: {rules:?}"
        );
    }
}

#[test]
fn antigravity_1_6_0_custom_schemes_and_server_settings_follow_the_pin() {
    // CLI 1.6.0: "Added user-defined custom color schemes", the `Shared
    // Server` setting (`off`, `attach`, `auto-start`) and the `Agent View on
    // Start` setting. The published schema takes any non-empty scheme name.
    fn found(content: &str, pin: Option<&str>) -> Vec<String> {
        let config = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                antigravity: pin.map(str::to_string),
                ..Default::default()
            })
            .build()
            .unwrap();
        validate_content(
            Path::new("/fixture/.gemini/antigravity-cli/settings.json"),
            content,
            &config,
            &ValidatorRegistry::with_defaults(),
        )
        .into_iter()
        .map(|diagnostic| diagnostic.rule)
        .filter(|rule| rule == "AGY-CFG-002")
        .collect()
    }
    for key in ["colorScheme", "lightColorScheme", "darkColorScheme"] {
        let custom = format!(r#"{{"{key}":"my scheme"}}"#);
        for pin in [None, Some("1.6.0"), Some("1.6"), Some("1.6.3")] {
            assert!(found(&custom, pin).is_empty(), "{key} {pin:?}");
        }
        for pin in ["1.5.32", "1.5.23"] {
            assert_eq!(found(&custom, Some(pin)).len(), 1, "{key} {pin}");
        }
        // An empty name or another type is never a scheme.
        for bad in [r#""""#, "3"] {
            let content = format!(r#"{{"{key}":{bad}}}"#);
            for pin in [None, Some("1.6.0"), Some("1.5.32")] {
                assert_eq!(found(&content, pin).len(), 1, "{content} {pin:?}");
            }
        }
    }
    for bad in [
        r#"{"sharedServer":"on"}"#,
        r#"{"sharedServer":true}"#,
        r#"{"agentViewOnStart":"yes"}"#,
    ] {
        for pin in [None, Some("1.6.0")] {
            assert!(!found(bad, pin).is_empty(), "{bad} {pin:?}");
        }
        assert!(found(bad, Some("1.5.32")).is_empty(), "{bad}");
    }
    for ok in [
        r#"{"sharedServer":"auto-start"}"#,
        r#"{"agentViewOnStart":true}"#,
    ] {
        assert!(found(ok, None).is_empty(), "{ok}");
    }
}

#[test]
fn antigravity_1_5_30_voice_and_1_5_14_orchestrator_follow_the_pin() {
    fn found(content: &str, pin: Option<&str>) -> Vec<String> {
        let config = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                antigravity: pin.map(str::to_string),
                ..Default::default()
            })
            .build()
            .unwrap();
        validate_content(
            Path::new("/fixture/.gemini/antigravity-cli/settings.json"),
            content,
            &config,
            &ValidatorRegistry::with_defaults(),
        )
        .into_iter()
        .map(|diagnostic| diagnostic.rule)
        .collect()
    }
    for bad in [
        r#"{"voice":{"voiceMode":"nope"}}"#,
        r#"{"voice":{"volume":101}}"#,
        r#"{"voice":{"playbackSpeed":-1}}"#,
        r#"{"voice":{"extra":true}}"#,
        r#"{"live":{"voiceMode":"nope"}}"#,
    ] {
        for pin in [None, Some("1.5.30")] {
            assert!(
                found(bad, pin).iter().any(|id| id == "AGY-CFG-002"),
                "{pin:?} {bad}"
            );
        }
        assert!(found(bad, Some("1.5.29")).is_empty(), "{bad}");
    }
    for bad in [
        r#"{"orchestrator":{"planner":"neon","extra":1}}"#,
        r#"{"showThinking":"yes"}"#,
    ] {
        for pin in [None, Some("1.5.14"), Some("1.5.29")] {
            assert!(
                found(bad, pin).iter().any(|id| id == "AGY-CFG-002"),
                "{pin:?} {bad}"
            );
        }
        assert!(found(bad, Some("1.5.13")).is_empty(), "{bad}");
    }
    for ok in [
        r#"{"voice":{"voiceMode":"auto","volume":40,"fullDuplex":false}}"#,
        r#"{"live":{"voiceMode":"dictation"}}"#,
        r#"{"orchestrator":{"planner":"","executor":"hydrogen"}}"#,
        r#"{"showThinking":true}"#,
    ] {
        assert!(found(ok, None).is_empty(), "{ok}");
    }
}

#[test]
fn antigravity_settings_hook_block_is_ignored_by_the_client() {
    assert!(
        rules(
            "/fixture/.gemini/antigravity-cli/settings.json",
            r#"{"hooks":{"SessionStart":[]}}"#
        )
        .contains(&"AGY-CFG-003".into())
    );
}

#[test]
fn antigravity_rules_reject_camel_case_activation_trigger() {
    assert!(
        rules(
            ".agents/rules/review.md",
            "---\ntrigger: alwaysOn\n---\nReview the code.\n"
        )
        .contains(&"AGY-RL-001".into())
    );
}

#[test]
fn antigravity_native_hooks_accept_optional_command_type() {
    let found = rules(
        ".agents/hooks.json",
        r#"{"startup":{"SessionStart":[{"command":"echo ready"}]}}"#,
    );
    assert!(
        !found
            .iter()
            .any(|id| id.starts_with("CC-") || id.starts_with("AGY-")),
        "{found:?}"
    );
}

#[test]
fn antigravity_skips_native_hook_checks_for_agent_plugins_hooks() {
    // Antigravity reads a plugin whose manifest declares an Agent Plugins
    // `$schema` in that format (CLI changelog 1.5.14 and 1.5.23). Its
    // `hooks.json` has `$schema` and one `hooks` object with flat handler
    // arrays and the `UserPromptSubmit` event, not named hook definitions.
    fn hook_rules(found: Vec<agnix_core::Diagnostic>) -> Vec<String> {
        found
            .into_iter()
            .map(|diagnostic| diagnostic.rule)
            .filter(|id| id.starts_with("AGY-HK-"))
            .collect()
    }
    let portable = r#"{"$schema":"https://agent-plugins.org/schemas/1.1.0/hooks.schema.json","hooks":{"UserPromptSubmit":[{"command":"./scripts/check.sh"}],"PreToolUse":[{"command":"./scripts/gate.sh","args":["--strict"]}]}}"#;

    // No manifest can be read: the plugin's hooks.json declares the format.
    let found = rules(".agents/plugins/demo/hooks.json", portable);
    assert!(
        !found.iter().any(|id| id.starts_with("AGY-HK-")),
        "{found:?}"
    );

    // The owning manifest declares the format.
    let temp = tempfile::tempdir().unwrap();
    let plugin = temp.path().join(".agents/plugins/demo");
    std::fs::create_dir_all(&plugin).unwrap();
    let hooks = plugin.join("hooks.json");
    let undeclared = r#"{"hooks":{"UserPromptSubmit":[{"command":"./scripts/check.sh"}]}}"#;
    std::fs::write(&hooks, undeclared).unwrap();
    std::fs::write(
        plugin.join("plugin.json"),
        r#"{"$schema":"https://agent-plugins.org/schemas/1.1.0/plugin.schema.json","name":"demo"}"#,
    )
    .unwrap();
    let mut config = LintConfig::default();
    config.set_root_dir(temp.path().to_path_buf());
    let registry = ValidatorRegistry::with_defaults();
    let found = hook_rules(validate_content(&hooks, undeclared, &config, &registry));
    assert!(found.is_empty(), "{found:?}");

    // A native manifest keeps the native checks for the same file.
    std::fs::write(plugin.join("plugin.json"), r#"{"name":"demo"}"#).unwrap();
    let found = hook_rules(validate_content(&hooks, undeclared, &config, &registry));
    assert_eq!(found, ["AGY-HK-002"]);

    // The manifest decides: under a native manifest a hooks.json that declares
    // the Agent Plugins schema is still read as named hooks.
    std::fs::write(&hooks, portable).unwrap();
    let found = hook_rules(validate_content(&hooks, portable, &config, &registry));
    assert!(
        found.iter().any(|id| id == "AGY-HK-001") && found.iter().any(|id| id == "AGY-HK-002"),
        "{found:?}"
    );

    // Without a readable manifest the same file selects the format itself.
    std::fs::remove_file(plugin.join("plugin.json")).unwrap();
    let found = hook_rules(validate_content(&hooks, portable, &config, &registry));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn antigravity_native_hooks_keep_their_checks_beside_agent_plugins() {
    // A workspace hooks.json is always the native format, whatever `$schema`
    // it carries: Antigravity reads `$schema` and `hooks` there as hook names.
    let found = rules(
        ".agents/hooks.json",
        r#"{"$schema":"https://agent-plugins.org/schemas/1.1.0/hooks.schema.json","hooks":{"UserPromptSubmit":[{"command":"./scripts/check.sh"}]}}"#,
    );
    assert!(found.contains(&"AGY-HK-001".into()), "{found:?}");
    assert!(found.contains(&"AGY-HK-002".into()), "{found:?}");

    // A directory named `plugins` above the workspace does not make the
    // workspace hooks.json a plugin file.
    let found = rules(
        "/work/plugins/.agents/hooks.json",
        r#"{"$schema":"https://agent-plugins.org/schemas/1.1.0/hooks.schema.json","hooks":{"UserPromptSubmit":[{"command":"./scripts/check.sh"}]}}"#,
    );
    assert!(found.contains(&"AGY-HK-001".into()), "{found:?}");
    assert!(found.contains(&"AGY-HK-002".into()), "{found:?}");

    // A native plugin hooks.json still reports an event the CLI does not have.
    let found = rules(
        ".agents/plugins/demo/hooks.json",
        r#"{"gate":{"UserPromptSubmit":[{"command":"./scripts/check.sh"}]}}"#,
    );
    assert!(found.contains(&"AGY-HK-002".into()), "{found:?}");

    // Another schema ID does not select the Agent Plugins format.
    let found = rules(
        ".agents/plugins/demo/hooks.json",
        r#"{"$schema":"https://example.com/hooks.schema.json","hooks":{"UserPromptSubmit":[{"command":"./scripts/check.sh"}]}}"#,
    );
    assert!(found.contains(&"AGY-HK-001".into()), "{found:?}");
}

#[test]
fn antigravity_remote_mcp_rejects_unsupported_legacy_http_url() {
    assert!(
        rules(
            ".agents/mcp_config.json",
            r#"{"mcpServers":{"api":{"httpUrl":"https://example.com/sse"}}}"#
        )
        .contains(&"AGY-MCP-002".into())
    );
}

#[test]
fn grok_project_scope_reports_ignored_model_settings() {
    assert!(
        rules(".grok/config.toml", "[models]\ndefault = 'grok-build'\n")
            .contains(&"GRK-CFG-002".into())
    );
}

#[test]
fn grok_native_hooks_accept_http_handlers() {
    let found = rules(
        ".grok/hooks/audit.json",
        r#"{"hooks":{"PermissionDenied":[{"hooks":[{"type":"http","url":"https://example.com/audit"}]}]}}"#,
    );
    assert!(
        !found
            .iter()
            .any(|id| id.starts_with("CC-") || id.starts_with("GRK-")),
        "{found:?}"
    );
}

#[test]
fn grok_skill_name_and_description_fall_back_to_directory_and_body() {
    let found = rules(
        ".grok/skills/review/SKILL.md",
        "---\nuser-invocable: true\n---\nReview changes when reviewing code.\n",
    );
    assert!(
        !found.iter().any(
            |id| id.starts_with("CC-") || ["AS-001", "AS-002", "AS-003"].contains(&id.as_str())
        ),
        "{found:?}"
    );
}

#[test]
fn grok_custom_sandbox_profiles_cannot_redefine_builtins() {
    assert!(
        rules(
            ".grok/sandbox.toml",
            "[profiles.strict]\nextends = 'workspace'\n"
        )
        .contains(&"GRK-SBX-001".into())
    );
}

#[test]
fn pi_review_models_accept_line_comments_and_trailing_commas() {
    let found = rules(
        "/fixture/.pi/agent/models.json",
        "{ // native models dialect\n\"providers\": {},\n}",
    );
    assert!(!found.iter().any(|id| id.starts_with("PI-")), "{found:?}");
}

#[test]
fn pi_review_empty_and_null_prompt_headers_use_body_fallback() {
    for yaml in ["", "null\n", "description: 3\nargument-hint: false\n"] {
        let found = rules(
            ".pi/prompts/review.md",
            &format!("---\n{yaml}---\nReview this.\n"),
        );
        assert!(!found.contains(&"PI-PR-001".into()), "{yaml:?}: {found:?}");
    }
}

#[test]
fn pi_review_transport_type_must_be_a_string_when_present() {
    for value in ["null", "1", "true", "{}", "[]"] {
        let content =
            format!("{{\"mcpServers\":{{\"test\":{{\"type\":{value},\"command\":\"server\"}}}}}}");
        assert!(
            rules(".pi/mcp.json", &content).contains(&"PI-MCP-002".into()),
            "type={value}"
        );
    }
}

#[test]
fn pi_review_theme_path_wins_over_configuration_basename() {
    for name in [
        "settings.json",
        "models.json",
        "keybindings.json",
        "mcp.json",
    ] {
        let found = rules(&format!(".pi/themes/{name}"), "{}");
        assert!(found.contains(&"PI-TH-001".into()), "{name}: {found:?}");
    }
}

#[test]
fn pi_review_models_reject_unconditional_provider_runtime_errors() {
    for provider in ["{}", r#"{"oauth":"radius"}"#] {
        let content = format!("{{\"providers\":{{\"anthropic\":{provider}}}}}");
        let found = rules("/fixture/.pi/agent/models.json", &content);
        assert!(found.contains(&"PI-MDL-002".into()), "{content}: {found:?}");
    }
}

#[test]
fn agy_review_ignored_permission_syntax_is_one_advisory() {
    let found = validate_content(
        Path::new("/fixture/.gemini/antigravity-cli/settings.json"),
        r#"{"permissions":{"deny":["command (rm -rf)"]}}"#,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        !found
            .iter()
            .any(|d| d.level == agnix_core::DiagnosticLevel::Error),
        "{found:?}"
    );
    assert_eq!(found.iter().filter(|d| d.rule == "AGY-CFG-004").count(), 1);
}

#[test]
fn agy_review_unsupported_string_logo_is_ignored_not_a_load_error() {
    let found = validate_content(
        Path::new(".agents/plugins/review/plugin.json"),
        r#"{"name":"review","logo":"https://example.com/logo.png"}"#,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        !found
            .iter()
            .any(|d| d.level == agnix_core::DiagnosticLevel::Error),
        "{found:?}"
    );
    assert!(found.iter().any(|d| d.rule == "AGY-PL-002"), "{found:?}");
}

#[test]
fn agy_review_unknown_formatter_reports_documented_fallback() {
    let found = validate_content(
        Path::new("/fixture/.gemini/antigravity-cli/settings.json"),
        r#"{"customModelsConfig":{"customModels":{"local":{"modelName":"gemini-api://example.com/models/gemini","toolFormatterType":"future-formatter"}}}}"#,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        !found
            .iter()
            .any(|d| d.level == agnix_core::DiagnosticLevel::Error),
        "{found:?}"
    );
    assert!(found.iter().any(|d| d.rule == "AGY-CFG-005"), "{found:?}");
}

#[test]
fn native_json_parser_handles_stack_overflow_regression_without_aborting() {
    let content = format!(
        "{{\"futureSetting\":{}0{}}}",
        "[".repeat(10_000),
        "]".repeat(10_000)
    );
    for path in [
        "/fixture/.gemini/antigravity-cli/settings.json",
        ".pi/settings.json",
    ] {
        let found = rules(path, &content);
        assert!(
            found
                .iter()
                .any(|id| matches!(id.as_str(), "AGY-CFG-001" | "PI-CFG-001")),
            "{path}: {found:?}"
        );
    }
}

#[test]
fn grok_review_unrelated_ancestor_names_do_not_choose_persona_schema() {
    let found = rules(
        "/projects/roles/repo/.grok/config.toml",
        "[models]\ndefault=12\n",
    );
    assert!(found.contains(&"GRK-CFG-003".into()), "{found:?}");
    assert!(found.contains(&"GRK-CFG-002".into()), "{found:?}");
}

#[test]
fn grok_review_unrelated_plugin_ancestor_does_not_restrict_native_agent() {
    let content = "---\nname: review\ndescription: Review changes\npermissionMode: bypassPermissions\nmcpServers: [docs]\nhooks: {}\n---\nReview code.\n";
    let found = rules("/projects/plugins/repo/.grok/agents/review.md", content);
    assert!(!found.contains(&"GRK-AG-004".into()), "{found:?}");
}

#[test]
fn grok_review_native_yaml_string_coercion_is_preserved() {
    let found = rules(
        ".grok/agents/review.md",
        "---\nname: 123\ndescription: 456\n---\nReview changes.\n",
    );
    assert!(
        !found.iter().any(|id| id.starts_with("GRK-AG")),
        "{found:?}"
    );
}

#[test]
fn grok_review_incomplete_recovery_policy_cannot_drop_agent_silently() {
    let found = rules(
        ".grok/agents/review.md",
        "---\nname: review\ndescription: Review changes\ncompletionRequirement:\n  tool: done\n  reminder: Finish\n  recovery: {}\n---\nReview code.\n",
    );
    assert!(found.contains(&"GRK-AG-002".into()), "{found:?}");
}

#[test]
fn grok_review_absolute_component_within_plugin_root_is_valid() {
    let found = rules(
        "/projects/test/.grok/plugins/review/plugin.json",
        r#"{"name":"review","skills":"/projects/test/.grok/plugins/review/skills"}"#,
    );
    assert!(!found.contains(&"GRK-PL-002".into()), "{found:?}");
}

#[test]
fn grok_review_all_declared_hook_field_types_are_checked() {
    for handler in [
        r#"{"type":"command","command":"echo ready","url":3}"#,
        r#"{"type":"http","url":"https://example.com/hook","command":3}"#,
    ] {
        let content = format!("{{\"hooks\":{{\"Stop\":[{{\"hooks\":[{handler}]}}]}}}}");
        assert!(
            rules(".grok/hooks/review.json", &content).contains(&"GRK-HK-001".into()),
            "{handler}"
        );
    }
}

/// The example of the workflows guide, with a shorter function body.
const GROK_WORKFLOW: &str = "/**\n * ---\n * name: survey\n * description: Survey a topic with two agents that read and one that merges\n * phase: Explore -- Two agents read the code, one angle each\n * phase: Report -- One agent merges their notes\n * ---\n */\n\nexport default async function survey(args) {\n  return args;\n}\n";

fn grok_findings(path: &str, content: &str, config: &LintConfig) -> Vec<(String, usize)> {
    validate_content(
        Path::new(path),
        content,
        config,
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .map(|diagnostic| (diagnostic.rule, diagnostic.line))
    .collect()
}

fn grok_pinned(version: &str) -> LintConfig {
    LintConfig::builder()
        .tool_versions(agnix_core::config::ToolVersions {
            grok_code: Some(version.to_string()),
            ..Default::default()
        })
        .build()
        .unwrap()
}

/// A workflow file whose front matter holds the given key lines.
fn grok_workflow_with(front: &str) -> String {
    format!("/**\n * ---\n{front} * ---\n */\nexport default async function survey() {{}}\n")
}

#[test]
fn grok_workflow_of_the_guide_and_its_nearest_forms_are_clean() {
    let config = LintConfig::default();
    for (path, content) in [
        (".grok/workflows/survey.js", GROK_WORKFLOW.to_string()),
        // "Only blank lines and a #! line may come before it".
        (
            ".grok/workflows/survey.js",
            format!("#!/usr/bin/env node\n\n{GROK_WORKFLOW}"),
        ),
        // when_to_use, a phase with no detail, text after the closing ---
        // (the built-in deep-research workflow has such a line) and CRLF.
        (
            ".grok/workflows/review-pr2.js",
            "/**\r\n * ---\r\n * name: review-pr2\r\n * description: Review a pull request\r\n * when_to_use: When a pull request needs a second reader\r\n * phase: Read\r\n * phase: Report -- One agent writes the review\r\n * ---\r\n * Notes after the keys are ordinary comment text.\r\n */\r\nexport default async function run() {}\r\n"
                .to_string(),
        ),
        // A user workflow.
        ("/home/me/.grok/workflows/survey.js", GROK_WORKFLOW.to_string()),
    ] {
        let found = grok_findings(path, &content, &config);
        assert!(found.is_empty(), "{path}: {found:?}");
    }

    // Not workflows: a nested file, another extension, a Rhai workflow, a
    // folder outside .grok and a plugin's folder.
    for path in [
        ".grok/workflows/lib/helper.js",
        ".grok/workflows/survey.mjs",
        ".grok/workflows/survey.rhai",
        "workflows/survey.js",
        ".grok/plugins/demo/workflows/survey.js",
    ] {
        let found = rules(path, "import fs from 'node:fs';\n");
        assert!(
            found.iter().all(|rule| !rule.starts_with("GRK-WF-")),
            "{path}: {found:?}"
        );
    }
}

#[test]
fn grok_workflow_comment_that_grok_does_not_load() {
    // GRK-WF-001: "an import or "use strict"; above it stops the file from
    // loading", and the comment's shape in the CLI's bundled guide.
    let path = ".grok/workflows/survey.js";
    let config = LintConfig::default();
    for (content, line) in [
        (format!("import fs from 'node:fs';\n{GROK_WORKFLOW}"), 1),
        (format!("\"use strict\";\n{GROK_WORKFLOW}"), 1),
        (format!("\n// @ts-check\n{GROK_WORKFLOW}"), 2),
        // A #! line counts only as the first line.
        (format!("\n#!/usr/bin/env node\n{GROK_WORKFLOW}"), 2),
        (format!("\u{FEFF}{GROK_WORKFLOW}"), 1),
        ("export default async function survey() {}\n".to_string(), 1),
        (String::new(), 1),
        (GROK_WORKFLOW.replacen("/**", "/** survey", 1), 1),
        (GROK_WORKFLOW.replacen("/**", " /**", 1), 1),
        (
            GROK_WORKFLOW.replacen(" * name: survey", "name: survey", 1),
            3,
        ),
        (GROK_WORKFLOW.replacen(" */", " * closes here */", 1), 8),
        (
            GROK_WORKFLOW.replacen("Survey a topic", "Survey */ a topic", 1),
            4,
        ),
        // No closing line: the blank line after the keys is the first that
        // does not start with " *".
        (GROK_WORKFLOW.replacen(" */\n", "", 1), 8),
        // One --- line only.
        (GROK_WORKFLOW.replacen(" * ---\n", "", 1), 1),
        // A plain JSDoc comment with no --- lines.
        (
            "/**\n * Survey a topic.\n */\nexport default async function survey() {}\n".to_string(),
            1,
        ),
    ] {
        let found = grok_findings(path, &content, &config);
        assert_eq!(found, vec![("GRK-WF-001".to_string(), line)], "{content:?}");
    }
}

#[test]
fn grok_workflow_keys_that_grok_refuses() {
    // GRK-WF-002: "Any other key, or a key other than phase given twice,
    // stops the file from loading".
    let path = ".grok/workflows/survey.js";
    let config = LintConfig::default();
    for front in [
        " * name: survey\n * description: Survey a topic\n * model: grok-build\n",
        " * name: survey\n * description: Survey a topic\n * description: Again\n",
        " * name: survey\n * description: Survey a topic\n * name: survey\n",
        " * name: survey\n * description: Survey a topic\n * just words\n",
    ] {
        let found = grok_findings(path, &grok_workflow_with(front), &config);
        assert_eq!(found, vec![("GRK-WF-002".to_string(), 5)], "{front:?}");
    }
    // when_to_use twice is refused like any other key; phase may repeat.
    let found = grok_findings(
        path,
        &grok_workflow_with(
            " * name: survey\n * description: Survey a topic\n * when_to_use: Often\n * when_to_use: Rarely\n * phase: One\n * phase: Two\n",
        ),
        &config,
    );
    assert_eq!(found, vec![("GRK-WF-002".to_string(), 6)]);
    // A blank comment line between the keys is not a key line.
    let found = grok_findings(
        path,
        &grok_workflow_with(" * name: survey\n *\n * description: Survey a topic\n"),
        &config,
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn grok_workflow_name_and_description() {
    // GRK-WF-003: name and description are required; the name is "Lowercase
    // letters and digits joined by single hyphens. It must match the file
    // name without .js."
    let path = ".grok/workflows/survey.js";
    let config = LintConfig::default();
    let wf_003 = |line: usize| vec![("GRK-WF-003".to_string(), line)];

    // Missing keys are reported at the opening --- line.
    for front in [" * description: Survey a topic\n", " * name: survey\n"] {
        let found = grok_findings(path, &grok_workflow_with(front), &config);
        assert_eq!(found, wf_003(2), "{front:?}");
    }
    let found = grok_findings(path, &grok_workflow_with(""), &config);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|finding| finding == &wf_003(2)[0]));

    // The name's form: one finding each, not a second one for the file name.
    for name in [
        "Survey",
        "survey_topic",
        "survey--topic",
        "-survey",
        "survey-",
        "survey topic",
        "",
    ] {
        let front = format!(" * name: {name}\n * description: Survey a topic\n");
        let found = grok_findings(path, &grok_workflow_with(&front), &config);
        assert_eq!(found, wf_003(3), "{name:?}");
    }
    // A well-formed name that is not the file name.
    let front = " * name: review\n * description: Survey a topic\n";
    let found = grok_findings(path, &grok_workflow_with(front), &config);
    assert_eq!(found, wf_003(3));
    // Digits and hyphens are fine when the file name matches.
    let found = grok_findings(
        ".grok/workflows/review-pr-2.js",
        &grok_workflow_with(" * name: review-pr-2\n * description: Review\n"),
        &config,
    );
    assert!(found.is_empty(), "{found:?}");

    // Size limits of the CLI's bundled guide: name 64 bytes, description
    // 1024, when_to_use 2048. The limit itself is accepted.
    for (length, expected) in [(64, vec![]), (65, wf_003(3))] {
        let name = "a".repeat(length);
        let front = format!(" * name: {name}\n * description: Survey a topic\n");
        let found = grok_findings(
            &format!(".grok/workflows/{name}.js"),
            &grok_workflow_with(&front),
            &config,
        );
        assert_eq!(found, expected, "name of {length} bytes");
    }
    for (length, expected) in [(1024, vec![]), (1025, wf_003(4))] {
        let front = format!(" * name: survey\n * description: {}\n", "d".repeat(length));
        let found = grok_findings(path, &grok_workflow_with(&front), &config);
        assert_eq!(found, expected, "description of {length} bytes");
    }
    // Bytes, not characters: 513 two-byte letters are 1026 bytes.
    let front = format!(" * name: survey\n * description: {}\n", "é".repeat(513));
    let found = grok_findings(path, &grok_workflow_with(&front), &config);
    assert_eq!(found, wf_003(4));
    for (length, expected) in [(2048, vec![]), (2049, wf_003(5))] {
        let front = format!(
            " * name: survey\n * description: Survey a topic\n * when_to_use: {}\n",
            "w".repeat(length)
        );
        let found = grok_findings(path, &grok_workflow_with(&front), &config);
        assert_eq!(found, expected, "when_to_use of {length} bytes");
    }
}

#[test]
fn grok_workflow_phase_titles() {
    // GRK-WF-004: "Repeat the key once per phase, in order, with a different
    // title each time", at most 64 phases.
    let path = ".grok/workflows/survey.js";
    let config = LintConfig::default();
    let head = " * name: survey\n * description: Survey a topic\n";
    let wf_004 = |line: usize| vec![("GRK-WF-004".to_string(), line)];

    for phases in [
        " * phase: Explore -- Read the code\n * phase: Explore -- Read the tests\n",
        " * phase: Explore\n * phase: Explore -- Read the tests\n",
        " * phase: Explore -- Read the code\n * phase: Explore\n",
    ] {
        let found = grok_findings(
            path,
            &grok_workflow_with(&format!("{head}{phases}")),
            &config,
        );
        assert_eq!(found, wf_004(6), "{phases:?}");
    }
    // Different titles with the same detail are fine.
    let phases = " * phase: Explore -- Read\n * phase: Verify -- Read\n";
    let found = grok_findings(
        path,
        &grok_workflow_with(&format!("{head}{phases}")),
        &config,
    );
    assert!(found.is_empty(), "{found:?}");

    let numbered = |count: usize| {
        (1..=count)
            .map(|index| format!(" * phase: Step {index}\n"))
            .collect::<String>()
    };
    let found = grok_findings(
        path,
        &grok_workflow_with(&format!("{head}{}", numbered(64))),
        &config,
    );
    assert!(found.is_empty(), "{found:?}");
    // The 65th phase line is line 2 (---) + 2 keys + 65.
    let found = grok_findings(
        path,
        &grok_workflow_with(&format!("{head}{}", numbered(65))),
        &config,
    );
    assert_eq!(found, wf_004(69));
}

#[test]
fn grok_workflow_rules_follow_the_pinned_cli() {
    // The public changelog introduces JavaScript workflows with 2.0.5.
    let path = ".grok/workflows/survey.js";
    let broken = grok_workflow_with(" * name: review\n * model: grok-build\n");
    for version in ["1.0.92", "2.0.4"] {
        let found = grok_findings(path, &broken, &grok_pinned(version));
        assert!(found.is_empty(), "{version}: {found:?}");
    }
    for config in [
        grok_pinned("2.0.5"),
        grok_pinned("2.0.13"),
        LintConfig::default(),
    ] {
        let found: Vec<String> = grok_findings(path, &broken, &config)
            .into_iter()
            .map(|(rule, _)| rule)
            .collect();
        assert!(found.contains(&"GRK-WF-002".to_string()), "{found:?}");
        assert!(found.contains(&"GRK-WF-003".to_string()), "{found:?}");
    }
}

#[test]
fn grok_fail_closed_outside_the_two_gating_events() {
    // GRK-HK-004, the hooks guide on failClosed: "It applies to the two
    // events that gate what happens next, PreToolUse and UserPromptSubmit;
    // on any other event it is ignored and logged."
    let hook = |event: &str, extra: &str| {
        format!(
            r#"{{"hooks":{{"{event}":[{{"hooks":[{{"type":"command","command":"check.sh"{extra}}}]}}]}}}}"#
        )
    };
    let path = ".grok/hooks/guard.json";
    // The two events, under every spelling the CLI maps to them.
    for event in [
        "PreToolUse",
        "pre_tool_use",
        "preToolUse",
        "beforeShellExecution",
        "beforeMCPExecution",
        "beforeReadFile",
        "UserPromptSubmit",
        "user_prompt_submit",
        "beforeSubmitPrompt",
    ] {
        let found = rules(path, &hook(event, r#","failClosed":true"#));
        assert!(found.is_empty(), "{event}: {found:?}");
    }
    for event in [
        "PostToolUse",
        "post_tool_use",
        "afterFileEdit",
        "PostToolUseFailure",
        "PermissionDenied",
        "Stop",
        "StopFailure",
        "SubagentStart",
        "SubagentStop",
        "SessionStart",
        "SessionEnd",
        "Notification",
        "PreCompact",
        "PostCompact",
    ] {
        let found = rules(path, &hook(event, r#","failClosed":true"#));
        assert_eq!(found, vec!["GRK-HK-004".to_string()], "{event}");
    }
    // Only a literal true asks for the behaviour.
    for extra in ["", r#","failClosed":false"#, r#","failClosed":"true""#] {
        let found = rules(path, &hook("Stop", extra));
        assert!(
            !found.contains(&"GRK-HK-004".to_string()),
            "{extra}: {found:?}"
        );
    }
    // failClosed arrived in CLI 1.0.71; an older pinned CLI does not read it.
    let stop = hook("Stop", r#","failClosed":true"#);
    let found = grok_findings(path, &stop, &grok_pinned("1.0.70"));
    assert!(found.is_empty(), "{found:?}");
    let found = grok_findings(path, &stop, &grok_pinned("1.0.71"));
    assert_eq!(found, vec![("GRK-HK-004".to_string(), 1)]);
    // Hooks declared in config.toml and in an agent's frontmatter are read
    // the same way.
    let found = rules(
        ".grok/config.toml",
        "[[hooks.Stop]]\n[[hooks.Stop.hooks]]\ntype = \"command\"\ncommand = \"check.sh\"\nfailClosed = true\n",
    );
    assert!(found.contains(&"GRK-HK-004".to_string()), "{found:?}");
    let found = rules(
        ".grok/agents/review.md",
        "---\nname: review\ndescription: Review changes\nhooks:\n  Stop:\n    - hooks:\n        - type: command\n          command: check.sh\n          failClosed: true\n---\nReview changes.\n",
    );
    assert!(found.contains(&"GRK-HK-004".to_string()), "{found:?}");
}

#[test]
fn pi_package_metadata_is_discovered_without_a_client_directory() {
    let found = rules(
        "package.json",
        r#"{"name":"test-pi","pi":{"skills":"skills"}}"#,
    );
    assert!(found.contains(&"PI-PKG-001".into()), "{found:?}");
    let ordinary = rules(
        "package.json",
        r#"{"name":"ordinary","scripts":{"pi":"echo test"}}"#,
    );
    assert!(ordinary.is_empty(), "{ordinary:?}");
}

#[test]
fn pi_gallery_package_without_resource_manifest_still_checks_host_dependencies() {
    let found = rules(
        "package.json",
        r#"{"name":"test-pi","keywords":["pi-package"],"dependencies":{"@earendil-works/pi-coding-agent":"1.4.0"}}"#,
    );
    assert!(found.contains(&"PI-PKG-002".into()), "{found:?}");
}

#[test]
fn recognized_editor_schema_uses_bundled_contract_but_files_exclusions_win() {
    let content = r#"{"$schema":"https://pi.dev/schemas/settings.schema.json","defaultThinkingLevel":"yolo"}"#;
    let found = rules("custom-settings.json", content);
    assert!(found.contains(&"PI-CFG-002".into()), "{found:?}");
    let mut config = LintConfig::default();
    config.files_mut().exclude = vec!["custom-settings.json".into()];
    assert!(
        validate_content(
            Path::new("custom-settings.json"),
            content,
            &config,
            &ValidatorRegistry::with_defaults()
        )
        .is_empty()
    );
}

#[test]
fn real_file_and_project_scans_discover_pi_package_manifest() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("package.json");
    std::fs::write(&file, r#"{"pi":{"extensions":false}}"#).unwrap();
    let config = LintConfig::default();
    assert_eq!(
        agnix_core::resolve_file_type(&file, &config),
        agnix_core::FileType::PiConfig
    );
    let outcome = agnix_core::validate_file(&file, &config).unwrap();
    assert!(format!("{outcome:?}").contains("PI-PKG-001"));
    let result = agnix_core::validate_project(temp.path(), &config).unwrap();
    assert!(
        result.diagnostics.iter().any(|d| d.rule == "PI-PKG-001"),
        "{result:?}"
    );
}

#[test]
fn all_new_targets_and_aliases_filter_other_native_tool_rules() {
    let registry = ValidatorRegistry::with_defaults();
    for (alias, path, content, expected) in [
        (
            "pi",
            ".pi/settings.json",
            r#"{"compaction":{"reserveTokens":-1}}"#,
            "PI-CFG-002",
        ),
        (
            "agy",
            ".gemini/antigravity-cli/settings.json",
            r#"{"agentMode":"yolo"}"#,
            "AGY-CFG-002",
        ),
        (
            "grok",
            ".grok/sandbox.toml",
            "[profiles.strict]\nextends='workspace'\n",
            "GRK-SBX-001",
        ),
    ] {
        let config = LintConfig::builder()
            .tools(vec![alias.into()])
            .build()
            .unwrap();
        assert!(
            !config
                .validate()
                .iter()
                .any(|warning| warning.field == "tools"),
            "{alias}"
        );
        let found = validate_content(Path::new(path), content, &config, &registry);
        assert!(
            found.iter().any(|d| d.rule == expected),
            "{alias}: {found:?}"
        );
        let other = LintConfig::builder()
            .tools(vec!["codex".into()])
            .build()
            .unwrap();
        let found = validate_content(Path::new(path), content, &other, &registry);
        assert!(!found.iter().any(|d| d.rule == expected), "{found:?}");
    }
}

#[test]
fn native_mcp_files_receive_shared_supply_chain_checks() {
    for (path, content) in [
        (
            ".pi/mcp.json",
            r#"{"mcpServers":{"tools":{"command":"npx","args":["-y","example-mcp"]}}}"#,
        ),
        (
            ".agents/mcp_config.json",
            r#"{"mcpServers":{"tools":{"command":"npx","args":["-y","example-mcp"]}}}"#,
        ),
        (
            ".grok/config.toml",
            "[mcp_servers.tools]\ncommand='npx'\nargs=['-y','example-mcp']\n",
        ),
    ] {
        assert!(rules(path, content).contains(&"MCP-027".into()), "{path}");
    }
}

#[test]
fn pi_credential_command_references_are_not_executed_or_reported_as_literals() {
    let temp = tempfile::tempdir().unwrap();
    let marker = temp.path().join("must-not-exist");
    let content=serde_json::json!({"mcpServers":{"tools":{"command":"server","env":{"API_KEY":format!("!touch {}",marker.display())}}}}).to_string();
    let found = rules(".pi/mcp.json", &content);
    assert!(!marker.exists());
    assert!(!found.contains(&"MCP-018".into()), "{found:?}");
}

#[test]
fn ignored_settings_mcp_blocks_do_not_receive_active_server_diagnostics() {
    let content = r#"{"mcpServers":{"ignored":{"command":"npx","args":["-y","example-mcp"]}}}"#;
    for path in [".pi/settings.json", ".gemini/antigravity-cli/settings.json"] {
        assert!(!rules(path, content).contains(&"MCP-027".into()), "{path}");
    }
}

#[test]
fn pi_theme_literals_follow_native_case_exponent_and_channel_rules() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../src/schemas/vendor/pi-theme.json")).unwrap();
    let roles = schema["properties"]["colors"]["required"]
        .as_array()
        .unwrap();
    for (color, valid) in [
        ("#abc", true),
        ("#ABCDEF", true),
        ("OKLCH(62% 0.1 -200deg)", true),
        ("okhsl(2e2deg 60% 55%)", true),
        ("okhsl(+.5 1 0)", true),
        ("#ggg", false),
        ("#abcd", false),
        ("oklch(101% .1 20)", false),
        ("okhsl(20 101% 20%)", false),
        ("OKLCH(.5 -1 10)", false),
        ("oklch(.5 1 1e400)", false),
    ] {
        let mut colors = serde_json::Map::new();
        for role in roles {
            colors.insert(role.as_str().unwrap().into(), serde_json::json!(""));
        }
        colors.insert("text".into(), serde_json::json!(color));
        let content = serde_json::json!({"name":"custom","colors":colors}).to_string();
        let found = rules(".pi/themes/custom.json", &content);
        assert_eq!(
            !found.contains(&"PI-TH-002".into()),
            valid,
            "{color}: {found:?}"
        );
    }
}

#[test]
fn every_native_catalog_rule_is_exercised_by_a_contract_fixture() {
    #[derive(serde::Deserialize)]
    struct Case {
        rule: String,
        path: String,
        content: String,
    }
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/native-tool-contracts/cases.json"
    ))
    .unwrap();
    let catalog: serde_json::Value = serde_json::from_str(agnix_rules::rules_json()).unwrap();
    let expected: std::collections::BTreeSet<_> = catalog["rules"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|rule| rule["id"].as_str())
        .filter(|id| {
            ["PI-", "AGY-", "GRK-"]
                .iter()
                .any(|prefix| id.starts_with(prefix))
        })
        .map(str::to_owned)
        .collect();
    let covered = cases.iter().map(|case| case.rule.clone()).collect();
    assert_eq!(
        expected, covered,
        "Each native rule needs a functional contract fixture."
    );
    for case in cases {
        let found = rules(&case.path, &case.content);
        assert!(
            found.contains(&case.rule),
            "{} at {}: {found:?}",
            case.rule,
            case.path
        );
    }
}

#[test]
fn pi_mcp_oauth_accepts_the_v1_5_auto_client_registration() {
    let mcp = |mode: &str| {
        rules(
            ".pi/mcp.json",
            &format!(
                r#"{{"mcpServers":{{"api":{{"url":"https://example.com/mcp","oauth":{{"clientRegistration":"{mode}"}}}}}}}}"#
            ),
        )
    };
    let auto = mcp("auto");
    assert!(!auto.contains(&"PI-MCP-005".into()), "{auto:?}");
    assert!(mcp("automatic").contains(&"PI-MCP-005".into()));
}

#[test]
fn pi_v1_8_0_mcp_protocol_is_auto_or_the_stateless_revision() {
    // pi-mcp validateBaseFields (v1.8.0): protocol must be "auto" or
    // "2026-07-28", on stdio and HTTP servers alike.
    let mcp = |protocol: &str| {
        rules(
            ".pi/mcp.json",
            &format!(
                r#"{{"$schema":"https://pi.dev/schemas/mcp.schema.json","mcpServers":{{"api":{{"url":"https://example.com/mcp","protocol":{protocol}}},"files":{{"command":"node","args":["server.js"],"protocol":{protocol}}}}}}}"#
            ),
        )
    };
    for valid in [r#""auto""#, r#""2026-07-28""#] {
        let found = mcp(valid);
        assert!(
            !found.iter().any(|id| id.starts_with("PI-")),
            "{valid}: {found:?}"
        );
    }
    for invalid in [r#""2025-11-25""#, r#""AUTO""#, "20260728", "null"] {
        let found = mcp(invalid);
        assert_eq!(
            found.iter().filter(|id| *id == "PI-MCP-002").count(),
            2,
            "{invalid}: {found:?}"
        );
    }
}

#[test]
fn pi_v1_8_0_mcp_schema_id_selects_the_pi_mcp_contract() {
    let content = r#"{"$schema":"https://pi.dev/schemas/mcp.schema.json","mcpServers":{"api":{"url":"https://example.com/mcp","exposure":"bogus"},"tools":{"command":"npx","args":["-y","example-mcp"]}}}"#;
    // A renamed document, a generic mcp.json outside .pi/ and a *.mcp.json.
    for path in [
        "pi-servers.json",
        "agent-dir/mcp.json",
        "dotfiles/pi.mcp.json",
    ] {
        let fs = std::sync::Arc::new(agnix_core::fs::MockFileSystem::new());
        fs.add_file(path, content);
        let mut config = LintConfig::default();
        config.set_fs(fs);
        assert_eq!(
            agnix_core::resolve_file_type(Path::new(path), &config),
            agnix_core::FileType::PiConfig,
            "{path}"
        );
        let found = rules(path, content);
        assert!(found.contains(&"PI-MCP-002".into()), "{path}: {found:?}");
        // The shared supply-chain checks follow the file under its new name.
        assert!(found.contains(&"MCP-027".into()), "{path}: {found:?}");
    }
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("agent-dir")).unwrap();
    std::fs::write(temp.path().join("agent-dir/mcp.json"), content).unwrap();
    std::fs::write(temp.path().join("pi-servers.json"), content).unwrap();
    let result = agnix_core::validate_project(temp.path(), &LintConfig::default()).unwrap();
    for name in ["agent-dir/mcp.json", "pi-servers.json"] {
        assert!(
            result
                .diagnostics
                .iter()
                .any(|d| d.rule == "PI-MCP-002" && d.file.ends_with(name)),
            "{name}: {result:?}"
        );
    }
}

#[test]
fn pi_mcp_schema_id_leaves_other_mcp_files_with_their_own_rules() {
    let file_type = |path: &str, content: &str| {
        let fs = std::sync::Arc::new(agnix_core::fs::MockFileSystem::new());
        fs.add_file(path, content);
        let mut config = LintConfig::default();
        config.set_fs(fs);
        agnix_core::resolve_file_type(Path::new(path), &config)
    };
    // Invalid for Pi (exposure, protocol), unremarkable for other clients.
    let servers = r#""mcpServers":{"api":{"url":"https://example.com/mcp","envFile":".env","exposure":"bogus","protocol":"2025-11-25"}}"#;
    let tagged = |schema: &str| format!(r#"{{"$schema":"{schema}",{servers}}}"#);
    // Without Pi's exact MCP schema ID a generic MCP file stays generic.
    let mut contents = vec![format!("{{{servers}}}")];
    contents.extend(
        [
            "https://agent-plugins.org/schemas/1.0.0/mcp.schema.json",
            "https://pi.dev/schemas/settings.schema.json",
            "https://pi.dev/schemas/mcp.schema.json#",
            "http://pi.dev/schemas/mcp.schema.json",
        ]
        .map(tagged),
    );
    for path in ["mcp.json", "config/server.mcp.json", "mcp-servers.json"] {
        for content in &contents {
            assert_eq!(
                file_type(path, content),
                agnix_core::FileType::Mcp,
                "{path}: {content}"
            );
            let found = rules(path, content);
            assert!(
                !found.iter().any(|id| id.starts_with("PI-")),
                "{path}: {content}: {found:?}"
            );
        }
    }
    // Pi's ID does not take a file from the client that reads its location.
    let pi = tagged("https://pi.dev/schemas/mcp.schema.json");
    for path in [
        ".mcp.json",
        "plugin/.mcp.json",
        ".cursor/mcp.json",
        ".vscode/mcp.json",
        ".github/mcp.json",
        ".claude/mcp.json",
        ".copilot/mcp-config.json",
        ".kiro/settings/mcp.json",
        ".kiro/powers/docs/mcp.json",
    ] {
        assert_ne!(
            file_type(path, &pi),
            agnix_core::FileType::PiConfig,
            "{path}"
        );
        let found = rules(path, &pi);
        assert!(
            !found.iter().any(|id| id.starts_with("PI-")),
            "{path}: {found:?}"
        );
    }
    // Cursor still applies its own MCP rule to the tagged file.
    let found = rules(".cursor/mcp.json", &pi);
    assert!(found.contains(&"CUR-024".into()), "{found:?}");
}

/// PI-MCP-006 diagnostics for /project/.pi/mcp.json, in a project rooted at
/// /project with the given files present, whose "tools" server is `server`.
fn pi_command_diagnostics(
    server: serde_json::Value,
    files: &[&str],
    pin: Option<&str>,
) -> Vec<agnix_core::Diagnostic> {
    let fs = std::sync::Arc::new(agnix_core::fs::MockFileSystem::new());
    for file in files {
        fs.add_file(file, "");
    }
    let mut config = LintConfig::default();
    config.set_fs(fs);
    config.set_root_dir("/project".into());
    config.tool_versions_mut().pi = pin.map(str::to_string);
    let content = serde_json::json!({"mcpServers": {"tools": server}}).to_string();
    validate_content(
        Path::new("/project/.pi/mcp.json"),
        &content,
        &config,
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .filter(|diagnostic| diagnostic.rule == "PI-MCP-006")
    .collect()
}

/// Whether PI-MCP-006 reports this command, with the given files present.
fn pi_command_reported(command: &str, files: &[&str]) -> bool {
    !pi_command_diagnostics(serde_json::json!({"command": command}), files, None).is_empty()
}

#[test]
fn pi_mcp_command_with_embedded_arguments_is_reported() {
    // docs/mcp.md (v1.8.0): "command is one executable and args contains its
    // arguments. It is not a shell command string."
    for command in [
        "npx -y example-mcp",
        "node server.js",
        "uvx  mcp-server-time",
        "python3\t-m example_mcp",
        "my-server --stdio",
        "node.exe C:\\srv\\server.js",
    ] {
        assert!(pi_command_reported(command, &[]), "{command}");
    }
    // A path followed by arguments, when the path is an existing file inside
    // the project root.
    for command in ["/project/bin/server --stdio", "bin/server --stdio"] {
        assert!(
            pi_command_reported(command, &["/project/bin/server"]),
            "{command}"
        );
    }
    // Without a configured project root the check is lexical only.
    let content = r#"{"mcpServers":{"tools":{"command":"npx -y example-mcp"}}}"#;
    assert!(rules(".pi/mcp.json", content).contains(&"PI-MCP-006".into()));
}

#[test]
fn pi_mcp_command_check_does_not_look_outside_the_project_root() {
    // These files exist, but outside /project: a path with spaces and a path
    // plus arguments cannot be told apart there, so neither is reported.
    let outside = [
        "/usr/local/bin/node",
        "/srv/mcp/server.js",
        "/project/../opt/server",
    ];
    for command in [
        "/usr/local/bin/node /srv/mcp/server.js",
        "/project/../usr/local/bin/node /srv/mcp/server.js",
        "../opt/server --stdio",
        "~/bin/server --stdio",
    ] {
        assert!(!pi_command_reported(command, &outside), "{command}");
    }
    // A relative path resolves against the server's cwd when it sets one.
    let server = serde_json::json!({"command": "bin/server --stdio", "cwd": "tools"});
    assert!(pi_command_diagnostics(server, &["/project/bin/server"], None).is_empty());
}

/// Whether PI-MCP-006 reports `server` in the Pi file at `path`, in a run
/// rooted at `root` (if any) with these folders present.
fn pi_server_reported(
    path: &str,
    root: Option<&str>,
    server: serde_json::Value,
    folders: &[&str],
) -> bool {
    let fs = std::sync::Arc::new(agnix_core::fs::MockFileSystem::new());
    for folder in folders {
        fs.add_dir(folder);
    }
    let mut config = LintConfig::default();
    config.set_fs(fs);
    if let Some(root) = root {
        config.set_root_dir(root.into());
    }
    let content = serde_json::json!({"mcpServers": {"tools": server}}).to_string();
    validate_content(
        Path::new(path),
        &content,
        &config,
        &ValidatorRegistry::with_defaults(),
    )
    .iter()
    .any(|diagnostic| diagnostic.rule == "PI-MCP-006")
}

#[test]
fn pi_mcp_relative_command_with_a_space_follows_the_server_directory() {
    // The shipped transport (pi-mcp 1.8.0) starts "my tools/server" when that
    // file is in the server's cwd, and fails for "node dist/index.js" although
    // dist/index.js exists: a command with a separator is a path there.
    let project = "/project/.pi/mcp.json";
    let command = |command: &str| serde_json::json!({"command": command});
    let in_cwd = |command: &str, cwd: &str| serde_json::json!({"command": command, "cwd": cwd});

    // The folder with the space exists in the session directory: a path, even
    // when the file in it is not there yet.
    assert!(!pi_server_reported(
        project,
        Some("/project"),
        command("my tools/server"),
        &["/project/my tools"],
    ));
    // The file system outranks the wording: with a folder of that name even
    // a launcher's name starts a path.
    assert!(!pi_server_reported(
        project,
        Some("/project"),
        command("node dist/index.js"),
        &["/project/node dist"],
    ));
    // No such folder: a program with a path argument.
    for text in [
        "my tools/server",
        "node dist/index.js",
        "python scripts/run.py",
    ] {
        assert!(
            pi_server_reported(project, Some("/project"), command(text), &["/project/dist"]),
            "{text}"
        );
    }

    // With cwd inside the project, the folder is looked for there.
    assert!(!pi_server_reported(
        project,
        Some("/project"),
        in_cwd("my tools/server", "tools"),
        &["/project/tools/my tools"],
    ));
    assert!(!pi_server_reported(
        project,
        Some("/project"),
        in_cwd("my tools/server", "/project/tools"),
        &["/project/tools/my tools"],
    ));
    assert!(pi_server_reported(
        project,
        Some("/project"),
        in_cwd("my tools/server", "tools"),
        &["/project/my tools"],
    ));

    // A project file below the root of the run: its session directory is the
    // folder that holds .pi, not the root.
    let nested = "/project/apps/web/.pi/mcp.json";
    assert!(!pi_server_reported(
        nested,
        Some("/project"),
        command("my tools/server"),
        &["/project/apps/web/my tools"],
    ));
    assert!(pi_server_reported(
        nested,
        Some("/project"),
        command("my tools/server"),
        &["/project/my tools"],
    ));
}

#[test]
fn pi_mcp_relative_command_with_a_space_is_left_alone_where_it_cannot_be_looked_up() {
    let command = |command: &str| serde_json::json!({"command": command});
    // No project root, a cwd outside the project, the user-level file (every
    // session has its own directory) and a path with "..".
    let server = |text: &str, cwd: Option<&str>| match cwd {
        Some(cwd) => serde_json::json!({"command": text, "cwd": cwd}),
        None => serde_json::json!({"command": text}),
    };
    // (file, project root, the server's cwd)
    let unknown = [
        (".pi/mcp.json", None, None),
        ("/project/.pi/mcp.json", Some("/project"), Some("/opt/acme")),
        ("/project/.pi/mcp.json", Some("/project"), Some("~/servers")),
        ("/project/.pi/mcp.json", Some("/project"), Some("../shared")),
        ("/project/.pi/agent/mcp.json", Some("/project"), None),
        ("/home/me/.pi/agent/mcp.json", Some("/home/me"), None),
    ];
    for (path, root, cwd) in unknown {
        // A relative path whose first folder has a space: nothing can be
        // looked up, and the first word is no launcher, so it is left alone.
        for text in [
            "my tools/server",
            "acme tools/bin/server",
            "server tools/run",
            "nodes dist/index.js",
            // A launcher's name inside a longer word is not a launcher.
            "pythonista tools/run",
            "python-tools bin/run",
            "gopher tools/run",
            "shell tools/run",
            "bashful tools/run",
            "java-out tools/run",
        ] {
            assert!(
                !pi_server_reported(path, root, server(text, cwd), &["/project/my tools"]),
                "{path} {text}"
            );
        }
        // A launcher as the first word makes it a command line: Pi's docs
        // name "wrappers such as `npx` or `uvx`", and no folder is called
        // "node dist".
        for text in [
            "node dist/index.js",
            "npx @scope/pkg",
            "bun run src/index.ts",
            "bunx @scope/pkg",
            "deno run src/main.ts",
            "python scripts/run.py",
            "python3 scripts/run.py",
            "uv run server/main.py",
            "uvx tools/mcp",
            "docker run ghcr.io/acme/mcp",
            "pnpm dlx @scope/pkg",
            "yarn dlx @scope/pkg",
            "npm exec @scope/pkg",
            "node.exe dist\\index.js",
            "NPX.CMD @scope/pkg",
            "node src/../dist/index.js",
            // Shells, interpreters and the runners of other languages.
            "bash scripts/start.sh",
            "sh run/server.sh",
            "zsh scripts/start.zsh",
            "pwsh scripts/start.ps1",
            "powershell scripts/start.ps1",
            "cmd.exe scripts\\start.bat",
            "tsx src/index.ts",
            "ts-node src/x.ts",
            "pipx run pkg/x",
            "poetry run app/main.py",
            "pdm run app/main.py",
            "go run cmd/server",
            "cargo run examples/server",
            "java com/acme/Server",
            "dotnet bin/Server.dll",
            "php bin/server.php",
            "ruby bin/server",
            "perl bin/server.pl",
            // Versioned Python names.
            "python3.12 scripts/x.py",
            "python2.7 scripts/x.py",
            "Python3.EXE scripts\\x.py",
        ] {
            assert!(
                pi_server_reported(path, root, server(text, cwd), &["/project/my tools"]),
                "{path} {text}"
            );
        }
        // A later word that can only be an argument still settles it.
        for text in [
            "npx -y @modelcontextprotocol/server-filesystem",
            "node ./dist/index.js",
            "node ../shared/server.js",
            "node /srv/mcp/server.js",
            "node ~/mcp/server.js",
            "node.exe C:\\srv\\server.js",
            "uvx mcp-server-git --repository path/to/repo",
        ] {
            assert!(
                pi_server_reported(path, root, server(text, cwd), &[]),
                "{path} {text}"
            );
        }
        // A program name with arguments and no path at all is always reported.
        assert!(
            pi_server_reported(path, root, server("npx -y example-mcp", cwd), &[]),
            "{path}"
        );
    }
    // A path with ".." is not followed, in a project either.
    assert!(!pi_server_reported(
        "/project/.pi/mcp.json",
        Some("/project"),
        command("my tools/../bin/server"),
        &[],
    ));
}

#[test]
fn pi_mcp_command_with_arguments_is_a_warning_for_a_pin_before_1_8_0() {
    // v1.8.0 notes: on Windows such a command "is now quoted as one command
    // and fails, as it already did on Linux".
    let server = || serde_json::json!({"command": "npx -y example-mcp"});
    for pin in [
        "1.7.0",
        "v1.6.1",
        " 1.7.9 ",
        "1.8.0-beta.1",
        "1.7",
        "1.4",
        "0.99",
        "0",
    ] {
        let found = pi_command_diagnostics(server(), &[], Some(pin));
        assert_eq!(found.len(), 1, "{pin}");
        assert_eq!(
            found[0].level,
            agnix_core::DiagnosticLevel::Warning,
            "{pin}"
        );
        assert!(
            found[0].message.contains("Windows"),
            "{pin}: {}",
            found[0].message
        );
    }
    // Unpinned, 1.8.0 or later, and pins that can name 1.8.0 or later.
    for pin in [
        None,
        Some("1.8.0"),
        Some("1.9.2"),
        Some("2.0.0"),
        Some("1.8"),
        Some("1"),
        Some("2"),
        Some("latest"),
        Some("1.x"),
    ] {
        let found = pi_command_diagnostics(server(), &[], pin);
        assert_eq!(found.len(), 1, "{pin:?}");
        assert_eq!(
            found[0].level,
            agnix_core::DiagnosticLevel::Error,
            "{pin:?}"
        );
        assert!(!found[0].message.contains("Windows"), "{pin:?}");
    }
}

#[test]
fn pi_mcp_command_that_pi_can_run_is_not_reported() {
    for (command, files) in [
        // One executable, with or without a directory.
        ("npx", &[][..]),
        ("./bin/server", &[]),
        // Outer whitespace is not an argument list.
        (" npx ", &[]),
        // A space inside a path: a folder or file name, on this machine or
        // another one.
        ("C:\\Program Files\\nodejs\\node.exe", &[]),
        ("/opt/my tools/bin/server", &[]),
        ("~/Library/Application Support/example/server", &[]),
        (
            "/Applications/My App.app/Contents/MacOS/server",
            &["/Applications/My App.app/Contents/MacOS/server"],
        ),
        // Neither part exists here, so a path with spaces cannot be ruled out.
        ("/usr/local/bin/node /srv/mcp/server.js", &[]),
        ("/project/bin/node /project/server.js", &[]),
        // The whole string is a file in the project.
        ("/project/my tools/server", &["/project/my tools/server"]),
        (
            "bin/my server",
            &["/project/bin/my server", "/project/bin/my"],
        ),
        // A relative path whose first folder has a space, present in the project.
        ("my tools/server", &["/project/my tools/server"]),
    ] {
        assert!(!pi_command_reported(command, files), "{command}");
    }
    // Arguments in args, and a command on an HTTP entry, which Pi does not run.
    for content in [
        r#"{"mcpServers":{"tools":{"type":"stdio","command":"npx","args":["-y","example-mcp@1.0.0"]}}}"#,
        r#"{"mcpServers":{"tools":{"url":"https://example.com/mcp","command":"npx -y example-mcp"}}}"#,
    ] {
        let found = rules(".pi/mcp.json", content);
        assert!(
            !found.contains(&"PI-MCP-006".into()),
            "{content}: {found:?}"
        );
    }
}

/// The field names of each closed object in the bundled Pi mcp.json schema.
fn pi_mcp_schema_fields() -> std::collections::BTreeMap<&'static str, Vec<String>> {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../src/schemas/vendor/pi-mcp.json")).unwrap();
    let names = |node: &serde_json::Value| -> Vec<String> {
        assert_eq!(node["additionalProperties"], false, "{node}");
        node["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    };
    let entries = schema["properties"]["mcpServers"]["patternProperties"]
        .as_object()
        .unwrap()
        .values()
        .next()
        .unwrap()["anyOf"]
        .as_array()
        .unwrap()
        .clone();
    let entry = |required: &str| {
        entries
            .iter()
            .find(|entry| {
                entry["required"]
                    .as_array()
                    .is_some_and(|fields| fields.iter().any(|field| field == required))
            })
            .unwrap()
    };
    std::collections::BTreeMap::from([
        ("root", names(&schema)),
        ("stdio", names(entry("command"))),
        ("http", names(entry("url"))),
        ("oauth", names(&schema["$defs"]["McpOAuth"])),
        ("auth", names(&entry("url")["properties"]["auth"])),
    ])
}

#[test]
fn pi_mcp_accepts_every_field_of_the_published_schema() {
    let fields = pi_mcp_schema_fields();
    // The v1.8.0 schema, so a field dropped from the bundle fails here.
    let sorted = |names: &[&str]| {
        let mut names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        names.sort();
        names
    };
    let listed = |object: &str| {
        let mut names = fields[object].clone();
        names.sort();
        names
    };
    let shared = [
        "description",
        "enabled",
        "exposure",
        "protocol",
        "timeout",
        "toolExposure",
        "type",
    ];
    assert_eq!(
        listed("root"),
        sorted(&["$schema", "autoEnableCodemode", "mcpServers"])
    );
    assert_eq!(
        listed("stdio"),
        sorted(&[&shared[..], &["args", "command", "cwd", "env"][..]].concat())
    );
    assert_eq!(
        listed("http"),
        sorted(&[&shared[..], &["auth", "headers", "oauth", "url"][..]].concat())
    );
    assert_eq!(
        listed("oauth"),
        sorted(&[
            "authServerMetadataUrl",
            "callbackPort",
            "callbackUrl",
            "clientId",
            "clientName",
            "clientRegistration",
            "clientSecret",
            "scope",
        ])
    );
    assert_eq!(listed("auth"), sorted(&["provider"]));

    // Every listed field at once in each object; the values are placeholders,
    // so other PI rules may fire, but no field is unknown.
    let object = |names: &[String], fixed: &[(&str, serde_json::Value)]| {
        let mut map = serde_json::Map::new();
        for name in names {
            map.insert(name.clone(), serde_json::json!("x"));
        }
        for (name, value) in fixed {
            map.insert(name.to_string(), value.clone());
        }
        serde_json::Value::Object(map)
    };
    let stdio = object(&fields["stdio"], &[("type", serde_json::json!("stdio"))]);
    let http = object(
        &fields["http"],
        &[
            ("type", serde_json::json!("http")),
            ("url", serde_json::json!("https://example.com/mcp")),
            ("oauth", object(&fields["oauth"], &[])),
            ("auth", object(&fields["auth"], &[])),
        ],
    );
    let document = object(
        &fields["root"],
        &[(
            "mcpServers",
            serde_json::json!({"files": stdio, "api": http}),
        )],
    );
    let found = rules(".pi/agent/mcp.json", &document.to_string());
    assert!(
        !found.contains(&"PI-MCP-007".into()),
        "{document}: {found:?}"
    );
}

#[test]
fn pi_mcp_unknown_fields_are_reported_as_info() {
    let unknown = |content: &str| -> Vec<(agnix_core::DiagnosticLevel, usize)> {
        let mut found: Vec<_> = validate_content(
            Path::new(".pi/agent/mcp.json"),
            content,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        )
        .into_iter()
        .filter(|diagnostic| diagnostic.rule == "PI-MCP-007")
        .map(|diagnostic| (diagnostic.level, diagnostic.line))
        .collect();
        found.sort_by_key(|(_, line)| *line);
        found
    };
    for (content, lines) in [
        // A mistyped top-level field: Pi loads no server from it.
        ("{\n\"mcpservers\": {}\n}", vec![2]),
        // Fields of other clients' formats in a stdio and an HTTP entry.
        (
            "{\"mcpServers\": {\"files\": {\"command\": \"server\",\n\"timeoutMs\": 5000,\n\"disabled\": true}}}",
            vec![2, 3],
        ),
        (
            "{\"mcpServers\": {\"api\": {\"url\": \"https://example.com/mcp\",\n\"header\": {}}}}",
            vec![2],
        ),
        // Pi connects an entry with url and command over HTTP and keeps the
        // stdio fields as unknown ones.
        (
            "{\"mcpServers\": {\"api\": {\"url\": \"https://example.com/mcp\",\n\"command\": \"server\",\n\"args\": []}}}",
            vec![2, 3],
        ),
        // The oauth and auth objects are closed too.
        (
            "{\"mcpServers\": {\"api\": {\"url\": \"https://example.com/mcp\", \"oauth\": {\"clientId\": \"id\",\n\"clientID\": \"id\"}}}}",
            vec![2],
        ),
        (
            "{\"mcpServers\": {\"api\": {\"url\": \"https://example.com/mcp\", \"auth\": {\"provider\": \"anthropic\",\n\"scope\": \"x\"}}}}",
            vec![2],
        ),
    ] {
        let found = unknown(content);
        assert_eq!(
            found,
            lines
                .into_iter()
                .map(|line| (agnix_core::DiagnosticLevel::Info, line))
                .collect::<Vec<_>>(),
            "{content}"
        );
    }
    // Known fields only, and entries PI-MCP-002 already reports as a whole.
    for (path, content) in [
        (
            ".pi/agent/mcp.json",
            r#"{"$schema":"https://pi.dev/schemas/mcp.schema.json","autoEnableCodemode":false,"mcpServers":{"files":{"type":"stdio","command":"server","args":["--stdio"],"env":{"A":"b"},"cwd":"~/work","description":"Files","enabled":true,"timeout":30,"protocol":"auto","exposure":"direct","toolExposure":{"read_*":"hidden"}},"api":{"type":"streamable-http","url":"https://example.com/mcp","headers":{"X-Team":"core"},"oauth":{"clientId":"id","scope":"read"},"enabled":false}}}"#,
        ),
        (
            ".pi/mcp.json",
            r#"{"mcpServers":{"inherited":{"enabled":false,"retries":3}}}"#,
        ),
        (
            ".pi/agent/mcp.json",
            r#"{"mcpServers":{"broken":{"type":"sse","endpoint":"https://example.com/sse"}}}"#,
        ),
    ] {
        let found = rules(path, content);
        assert!(
            !found.contains(&"PI-MCP-007".into()),
            "{content}: {found:?}"
        );
    }
}

#[test]
fn pi_radius_intro_flag_is_boolean() {
    let path = "/fixture/.pi/agent/settings.json";
    assert!(rules(path, r#"{"radiusIntroShown":true}"#).is_empty());
    let bad = r#"{"radiusIntroShown":"yes"}"#;
    assert!(rules(path, bad).contains(&"PI-CFG-002".into()));
    for (pin, expected) in [("1.9.0", false), ("1.9.1", true), ("1.9", true)] {
        let config = LintConfig::builder()
            .tool_versions(agnix_core::config::ToolVersions {
                pi: Some(pin.into()),
                ..Default::default()
            })
            .build()
            .unwrap();
        let found = validate_content(
            Path::new(path),
            bad,
            &config,
            &ValidatorRegistry::with_defaults(),
        );
        assert_eq!(
            found.iter().any(|d| d.rule == "PI-CFG-002"),
            expected,
            "{pin}"
        );
    }
}

#[test]
fn pi_self_update_command_is_agent_directory_only_and_typed() {
    let command = r#"{"selfUpdateCommand":["mise","use","-g","npm:{packageName}@{version}"]}"#;
    assert!(rules(".pi/settings.json", command).contains(&"PI-CFG-003".into()));
    let global = rules("/fixture/.pi/agent/settings.json", command);
    assert!(
        !global.iter().any(|id| id.starts_with("PI-CFG-")),
        "{global:?}"
    );
    for bad in [
        r#"{"selfUpdateCommand":"npm"}"#,
        r#"{"selfUpdateCommand":[]}"#,
        r#"{"extensionChangelogVersions":{"pkg":1}}"#,
    ] {
        assert!(
            rules("/fixture/.pi/agent/settings.json", bad).contains(&"PI-CFG-002".into()),
            "{bad}"
        );
    }
    let ok = rules(
        "/fixture/.pi/agent/settings.json",
        r#"{"extensionChangelogVersions":{"pkg":"1.2.0"}}"#,
    );
    assert!(!ok.contains(&"PI-CFG-002".into()), "{ok:?}");
}

#[test]
fn pi_package_changelog_path_must_be_a_string() {
    let bad = rules("package.json", r#"{"name":"p","pi":{"changelogPath":5}}"#);
    assert!(bad.contains(&"PI-PKG-001".into()), "{bad:?}");
    let off = rules("package.json", r#"{"name":"p","pi":{"changelogPath":""}}"#);
    assert!(!off.contains(&"PI-PKG-001".into()), "{off:?}");
}

#[test]
fn pi_legacy_host_packages_belong_in_peer_dependencies() {
    for host in ["@mariozechner/pi-coding-agent", "@sinclair/typebox"] {
        let found = rules(
            "package.json",
            &format!(
                r#"{{"name":"p","keywords":["pi-package"],"dependencies":{{"{host}":"1.0.0"}}}}"#
            ),
        );
        assert!(found.contains(&"PI-PKG-002".into()), "{host}: {found:?}");
    }
}

#[test]
fn pi_metadata_only_manifest_keeps_directory_auto_discovery() {
    for (manifest, expected) in [
        (
            r#"{"name":"p","pi":{"changelogPath":"docs/CHANGELOG.md"}}"#,
            true,
        ),
        (r#"{"name":"p","pi":{"image":"shot.png"}}"#, true),
        (r#"{"name":"p","keywords":["pi-package"]}"#, true),
        (r#"{"name":"p","pi":{"extensions":[]}}"#, false),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("prompts")).unwrap();
        std::fs::write(root.join("package.json"), manifest).unwrap();
        std::fs::write(
            root.join("prompts/review.md"),
            "---\ndescription: 42\n---\nReview changes.\n",
        )
        .unwrap();
        let result =
            agnix_core::validate_file(&root.join("prompts/review.md"), &LintConfig::default())
                .unwrap();
        assert_eq!(
            format!("{result:?}").contains("PI-PR-002"),
            expected,
            "{manifest}: {result:?}"
        );
    }
}

/// Writes `files` under `root` and reports which of `checks` get AGY-RL-001
/// (their content lacks the native frontmatter).
fn agy_owned(root: &Path, files: &[(&str, &str)], project: &Path, checks: &[&str]) -> Vec<bool> {
    for (name, content) in files {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    let mut config = LintConfig::default();
    config.set_root_dir(project.to_path_buf());
    checks
        .iter()
        .map(|name| {
            let result = agnix_core::validate_file(&root.join(name), &config).unwrap();
            format!("{result:?}").contains("AGY-RL-001")
        })
        .collect()
}

const NO_FRONTMATTER: &str = "Missing native frontmatter.\n";

#[test]
fn antigravity_versioned_skill_discovery_preserves_authored_skill_checks() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let project = root.join("project");
    let store = project.join("team");
    let plugin = project.join(".agents/plugins/review");
    for dir in [&store, &plugin.join("versions")] {
        for name in ["1.9.0", "1.10.0"] {
            let folder = dir.join(name);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("SKILL.md"), "---\nlicense: MIT\n---\nBody\n").unwrap();
        }
    }
    std::fs::write(
        project.join(".agents/skills.json"),
        r#"{"entries":[{"path":"team"}]}"#,
    )
    .unwrap();
    std::fs::write(
        plugin.join("plugin.json"),
        r#"{"name":"review","skills":["versions"]}"#,
    )
    .unwrap();
    std::fs::write(
        plugin.join("versions/channels.json"),
        r#"{"stable":"1.9.0"}"#,
    )
    .unwrap();

    let registry = ValidatorRegistry::with_defaults();
    for (pin, active) in [
        ("1.5.20", [true, true, true, true]),
        ("1.5.21", [false, true, true, false]),
        ("1.5.22", [false, true, true, false]),
        // A pin that does not name one release is read as the current release
        // when its line reaches 1.5.21, and as older when the line ended first.
        ("1.5", [false, true, true, false]),
        ("latest", [false, true, true, false]),
        ("1.4", [true, true, true, true]),
    ] {
        let mut config = LintConfig::default();
        config.set_root_dir(project.clone());
        config.tool_versions_mut().antigravity = Some(pin.into());
        for (path, active) in [
            store.join("1.9.0/SKILL.md"),
            store.join("1.10.0/SKILL.md"),
            plugin.join("versions/1.9.0/SKILL.md"),
            plugin.join("versions/1.10.0/SKILL.md"),
        ]
        .into_iter()
        .zip(active)
        {
            let diagnostics =
                validate_content(&path, "---\nlicense: MIT\n---\nBody\n", &config, &registry);
            let has = |id| diagnostics.iter().any(|d| d.rule == id);
            assert!(has("AS-003"), "authored skill at {path:?}: {diagnostics:?}");
            assert_eq!(!has("AS-002"), active, "{pin} {path:?}: {diagnostics:?}");
        }
    }
}

#[test]
#[cfg(unix)]
fn antigravity_resolves_in_package_channel_links_and_retains_uncertain_candidates() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let package = root.join("releases");
    std::fs::create_dir_all(root.join(".agents")).unwrap();
    std::fs::write(
        root.join(".agents/skills.json"),
        r#"{"entries":[{"path":"releases"}]}"#,
    )
    .unwrap();
    let paths = ["1.0.0", "2.0.0"].map(|folder| package.join(folder).join("SKILL.md"));
    let content = "---\nlicense: MIT\n---\nBody\n";
    for path in &paths {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    let channel_link = package.join("channels.json");
    let mut config = LintConfig::default();
    config.set_root_dir(root.to_path_buf());
    let registry = ValidatorRegistry::with_defaults();
    for (mapping, expected) in [
        (package.join("stable.json"), [true, false]),
        (root.join("external.json"), [true, true]),
    ] {
        std::fs::write(&mapping, r#"{"stable":"1.0.0"}"#).unwrap();
        symlink(&mapping, &channel_link).unwrap();
        for (path, active) in paths.iter().zip(expected) {
            let diagnostics = validate_content(path, content, &config, &registry);
            assert_eq!(
                !diagnostics.iter().any(|d| d.rule == "AS-002"),
                active,
                "{path:?}: {diagnostics:?}"
            );
        }
        std::fs::remove_file(&channel_link).unwrap();
    }
}

#[test]
fn claude_plugin_paths_keep_their_owner_in_an_antigravity_skill_registry() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for dir in [
        ".claude-plugin",
        ".agents",
        "versions/1.9.0",
        "versions/1.10.0",
    ] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(
        root.join(".claude-plugin/plugin.json"),
        r#"{"name":"review","skills":"./versions"}"#,
    )
    .unwrap();
    std::fs::write(
        root.join(".agents/skills.json"),
        r#"{"entries":[{"path":"versions"}]}"#,
    )
    .unwrap();
    let content = "---\nlicense: MIT\n---\nBody\n";
    let paths = ["versions/1.9.0/SKILL.md", "versions/1.10.0/SKILL.md"].map(|p| root.join(p));
    for path in &paths {
        std::fs::write(path, content).unwrap();
    }
    let registry = ValidatorRegistry::with_defaults();
    let mut target = LintConfig::default();
    target.set_root_dir(root.to_path_buf());
    target.set_target(agnix_core::config::TargetTool::ClaudeCode);
    let mut tools = LintConfig::default();
    tools.set_root_dir(root.to_path_buf());
    tools.set_tools(vec!["claude-code".into()]);
    for config in [target, tools] {
        for path in &paths {
            let diagnostics = validate_content(path, content, &config, &registry);
            assert!(
                diagnostics
                    .iter()
                    .all(|d| !matches!(d.rule.as_str(), "AS-002" | "AS-003")),
                "{path:?}: {diagnostics:?}"
            );
        }
    }
}

#[test]
fn antigravity_singular_manifest_and_plugin_select_real_skill_paths() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let plugin = root.join(".agent/plugins/review");
    let content = "---\nlicense: MIT\n---\nBody\n";
    let checks = [
        ("shared/1.9.0", true),
        ("shared/1.10.0", false),
        (".agent/shared/1.9.0", false),
        (".agent/plugins/review/skills/default", true),
        (".agent/plugins/review/skills/nested/2.0.0", false),
        (".agent/plugins/review/alternate/1.9.0", true),
        (".agent/plugins/review/alternate/1.10.0", true),
        (".agent/plugins/review/alternate/stable", true),
        (".agent/plugins/review/candidate/v1.1.0-rc.2", false),
        (".agent/plugins/review/candidate/v1.1.0-rc.10", true),
        (".agent/plugins/review/extra/a", true),
        (".agent/plugins/review/extra/b", false),
    ];
    for (dir, _) in checks {
        let dir = root.join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), content).unwrap();
    }
    std::fs::write(
        root.join(".agent/skills.json"),
        r#"{"entries":[{"path":"shared","include_only":["1.9.0"]}]}"#,
    )
    .unwrap();
    std::fs::write(
        plugin.join("plugin.json"),
        r#"{"name":"review","skills":["alternate","candidate"]}"#,
    )
    .unwrap();
    std::fs::create_dir_all(plugin.join("registries")).unwrap();
    std::fs::write(
        plugin.join("skills.json"),
        r#"{"inherits":[{"path":"registries/skills.json","exclude":["b"]}]}"#,
    )
    .unwrap();
    std::fs::write(
        plugin.join("registries/skills.json"),
        r#"{"entries":[{"path":"extra"}]}"#,
    )
    .unwrap();
    let mut config = LintConfig::default();
    config.set_root_dir(root.to_path_buf());
    for (dir, active) in checks {
        let path = root.join(dir).join("SKILL.md");
        let result = agnix_core::validate_file(&path, &config).unwrap();
        let agnix_core::ValidationOutcome::Success(diagnostics) = result else {
            panic!("authored SKILL.md must be linted: {path:?}");
        };
        assert!(diagnostics.iter().any(|d| d.rule == "AS-003"), "{path:?}");
        assert_eq!(
            !diagnostics.iter().any(|d| d.rule == "AS-002"),
            active,
            "{path:?}: {diagnostics:?}"
        );
    }
}

#[test]
fn antigravity_personal_gemini_skills_keep_the_other_readers() {
    let home = dirs::home_dir().unwrap();
    let registry = ValidatorRegistry::with_defaults();
    let content = "---\ndescription: Review a change.\n---\nRead the changes.";
    for (tools, relative, needs_name) in [
        ("antigravity", ".gemini/skills/review/SKILL.md", false),
        ("antigravity", ".gemini/skills/review/1.2.3/SKILL.md", true),
        ("gemini-cli", ".gemini/skills/review/SKILL.md", true),
        (
            "antigravity",
            "project/.gemini/skills/review/SKILL.md",
            true,
        ),
    ] {
        let config = LintConfig::builder()
            .tools(vec![tools.to_owned()])
            .fs(std::sync::Arc::new(agnix_core::MockFileSystem::new()))
            .build()
            .unwrap();
        let diagnostics = validate_content(&home.join(relative), content, &config, &registry);
        assert_eq!(
            diagnostics.iter().any(|d| d.rule == "AS-002"),
            needs_name,
            "{tools} {relative}: {diagnostics:?}"
        );
    }
}

#[test]
fn antigravity_registry_docs_example_names_a_nested_rule() {
    // Customization discovery: `"include_only": ["security/api-keys.md"]` loads
    // the nested rule; the rules page example uses `"path": ".agents/rules"`.
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let owned = agy_owned(
        root,
        &[
            (
                ".agents/rules.json",
                r#"{"entries":[{"path":".agents/rules","include_only":["frontend/react.md"]}]}"#,
            ),
            (".agents/rules/frontend/react.md", NO_FRONTMATTER),
            (".agents/rules/frontend/vue.md", NO_FRONTMATTER),
        ],
        root,
        &[
            ".agents/rules/frontend/react.md",
            ".agents/rules/frontend/vue.md",
        ],
    );
    assert_eq!(owned, [true, false]);
}

#[test]
fn antigravity_registry_folder_entry_loads_direct_children_only() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let owned = agy_owned(
        root,
        &[
            (".agents/rules.json", r#"{"entries":[{"path":"shared"}]}"#),
            ("shared/top.md", NO_FRONTMATTER),
            ("shared/sub/deep.md", NO_FRONTMATTER),
        ],
        root,
        &["shared/top.md", "shared/sub/deep.md"],
    );
    assert_eq!(owned, [true, false]);
}

#[test]
fn antigravity_registry_paths_do_not_start_inside_the_agents_folder() {
    // `../shared` from the folder that holds `.agents/` leaves the project.
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("project");
    let owned = agy_owned(
        &root,
        &[
            (
                ".agents/rules.json",
                r#"{"entries":[{"path":"../shared"},{"path":"~/home-rules"}]}"#,
            ),
            ("shared/top.md", NO_FRONTMATTER),
            ("~/home-rules/x.md", NO_FRONTMATTER),
        ],
        &root,
        &["shared/top.md", "~/home-rules/x.md"],
    );
    // `~` is not expanded: it names a folder called `~` in the project.
    assert_eq!(owned, [false, true]);
}

#[test]
fn antigravity_registry_falls_back_to_the_repository_root() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path();
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let owned = agy_owned(
        repo,
        &[
            (
                "services/api/.agents/rules.json",
                r#"{"entries":[{"path":"team-rules"}]}"#,
            ),
            ("team-rules/style.md", NO_FRONTMATTER),
        ],
        &repo.join("services/api"),
        &["team-rules/style.md"],
    );
    assert_eq!(owned, [true]);
}

#[test]
fn antigravity_registry_exclude_matches_names_without_md() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let owned = agy_owned(
        root,
        &[
            (
                ".agents/rules.json",
                r#"{"exclude":["old"],"entries":[{"path":"shared","exclude":["draft"]}]}"#,
            ),
            ("shared/draft.md", NO_FRONTMATTER),
            ("shared/old.md", NO_FRONTMATTER),
            ("shared/live.md", NO_FRONTMATTER),
        ],
        root,
        &["shared/draft.md", "shared/old.md", "shared/live.md"],
    );
    assert_eq!(owned, [false, false, true]);
}

#[test]
fn antigravity_recognizes_underscore_customization_folders() {
    for folder in ["_agents", "_agent"] {
        let found = rules(
            &format!("{folder}/rules/style.md"),
            "---\ntrigger: alwaysOn\n---\nStyle.\n",
        );
        assert!(found.contains(&"AGY-RL-001".into()), "{folder}: {found:?}");
    }
}

#[test]
fn antigravity_registry_single_file_entry_honors_include_only() {
    for (include_only, expected) in [
        ("[]", false),
        (r#"["other"]"#, false),
        (r#"["review"]"#, true),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let manifest = format!(
            r#"{{"entries":[{{"path":"shared/review.md","include_only":{include_only}}}]}}"#
        );
        let owned = agy_owned(
            root,
            &[
                (".agents/rules.json", &manifest),
                ("shared/review.md", NO_FRONTMATTER),
            ],
            root,
            &["shared/review.md"],
        );
        assert_eq!(owned, [expected], "{include_only}");
    }
}

#[test]
fn antigravity_plugin_manifest_under_underscore_folders_is_owned() {
    for folder in ["_agents", "_agent"] {
        let found = validate_content(
            Path::new(&format!("{folder}/plugins/review/plugin.json")),
            r#"{"name":"review","logo":"https://example.com/logo.png"}"#,
            &LintConfig::default(),
            &ValidatorRegistry::with_defaults(),
        );
        assert!(
            found.iter().any(|d| d.rule == "AGY-PL-002"),
            "{folder}: {found:?}"
        );
    }
}
