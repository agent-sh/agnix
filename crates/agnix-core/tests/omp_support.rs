//! Oh My Pi (OMP) native configuration validation.
use agnix_core::{LintConfig, ValidatorRegistry, validate_content};
use std::path::Path;

#[test]
fn omp_fixtures_validate_as_expected() {
    assert!(none(
        ".omp/config.yml",
        include_str!("../../../tests/fixtures/omp/.omp/config.yml"),
        "OMP-"
    ));
    let invalid = rules(
        ".omp/config.yml",
        include_str!("../../../tests/fixtures/omp/.omp/config-invalid.yml"),
    );
    for expected in ["OMP-CFG-002", "OMP-CFG-003", "OMP-CFG-004"] {
        assert!(
            invalid.iter().any(|id| id == expected),
            "missing {expected} in {invalid:?}"
        );
    }
    assert!(none(
        ".omp/models.yml",
        include_str!("../../../tests/fixtures/omp/.omp/models.yml"),
        "OMP-"
    ));
    assert!(none(
        ".omp/keybindings.yml",
        include_str!("../../../tests/fixtures/omp/.omp/keybindings.yml"),
        "OMP-"
    ));
    assert!(none(
        ".omp/mcp.json",
        include_str!("../../../tests/fixtures/omp/.omp/mcp.json"),
        "OMP-"
    ));
    assert!(none(
        ".omp-plugin/marketplace.json",
        include_str!("../../../tests/fixtures/omp/.omp-plugin/marketplace.json"),
        "OMP-"
    ));
    assert!(none(
        ".omp-plugin/plugin.json",
        include_str!("../../../tests/fixtures/omp/.omp-plugin/plugin.json"),
        "OMP-"
    ));
}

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

fn diagnostics(path: &str, content: &str) -> Vec<agnix_core::Diagnostic> {
    validate_content(
        Path::new(path),
        content,
        &LintConfig::default(),
        &ValidatorRegistry::with_defaults(),
    )
}

fn has(path: &str, content: &str, rule: &str) -> bool {
    rules(path, content).contains(&rule.to_string())
}

fn none(path: &str, content: &str, prefix: &str) -> bool {
    !rules(path, content).iter().any(|id| id.starts_with(prefix))
}

#[test]
fn omp_config_unknown_container_flags_once() {
    // One typo'd container must produce one OMP-CFG-002, not one per
    // descendant: descendants of an unknown key can never be known
    // settings (settings are keyed by full dotted path).
    let found = rules(
        ".omp/config.yml",
        "notARealSetting:\n  childA: 1\n  childB:\n    grandchild: 2\n",
    );
    assert_eq!(
        found
            .iter()
            .filter(|id| id.as_str() == "OMP-CFG-002")
            .count(),
        1,
        "unknown container must flag exactly once, got {found:?}"
    );
}

#[test]
fn omp_config_enum_values_are_validated() {
    // All 123 enum settings now carry value lists (resolved from
    // upstream v19.9.1), including the four previously unlisted.
    for bad in [
        "treeFilterMode: bogus\n",
        "defaultThinkingLevel: bogus\n",
        "live.model: bogus\n",
        "tier.openai: bogus\n",
    ] {
        assert!(
            has(".omp/config.yml", bad, "OMP-CFG-003"),
            "{bad:?} must flag OMP-CFG-003"
        );
    }
    assert!(none(
        ".omp/config.yml",
        "treeFilterMode: branches\ndefaultThinkingLevel: high\nlive.model: openai/gpt-live-1.1\ntier.openai: flex\n",
        "OMP-"
    ));
}

#[test]
fn omp_config_hindsight_scoping_rejects_ui_labels() {
    // The domain-settings extraction once pulled `ui.options` labels,
    // descriptions, and a tab name into `hindsight.scoping`'s value
    // list; only the three upstream `values` are valid.
    for bad in [
        "hindsight:\n  scoping: Hindsight\n",
        "hindsight:\n  scoping: Global\n",
        "hindsight:\n  scoping: One shared bank\n",
    ] {
        assert!(
            has(".omp/config.yml", bad, "OMP-CFG-003"),
            "{bad:?} must flag OMP-CFG-003"
        );
    }
    assert!(none(
        ".omp/config.yml",
        "hindsight:\n  scoping: per-project-tagged\n",
        "OMP-"
    ));
}

#[test]
fn omp_config_depth_three_settings_do_not_flag_parent() {
    // auth.broker.url is a depth-3 setting: nested YAML must not flag
    // `auth` or `auth.broker` as unknown.
    assert!(none(
        ".omp/config.yml",
        "auth:\n  broker:\n    url: https://broker.example.com\n",
        "OMP-"
    ));
    // Unknown leaf under a known depth-2 container still flags once.
    assert!(has(
        ".omp/config.yml",
        "auth:\n  broker:\n    notASetting: 1\n",
        "OMP-CFG-002"
    ));
}

#[test]
fn omp_config_enum_message_lists_allowed_values() {
    let found = diagnostics(".omp/config.yml", "symbolPreset: nonsense\n");
    let diagnostic = found
        .iter()
        .find(|d| d.rule == "OMP-CFG-003")
        .expect("OMP-CFG-003 fires");
    assert!(
        diagnostic.message.contains("ascii"),
        "enum diagnostic must list allowed values, got: {}",
        diagnostic.message
    );
    assert!(
        !diagnostic.message.contains("%{values}"),
        "enum diagnostic must not contain a placeholder: {}",
        diagnostic.message
    );
}

#[test]
fn omp_config_credential_record_flags_literal_secret() {
    assert!(has(
        ".omp/config.yml",
        "images:\n  urls:\n    credentials:\n      key: sk-live-1234567890abcdef\n",
        "OMP-CFG-004"
    ));
}

#[test]
fn omp_mcp_accepts_bom_and_non_secret_headers() {
    let content = "\u{feff}{\"mcpServers\": {\"docs\": {\"type\": \"http\", \"url\": \"https://example.com/mcp\", \"headers\": {\"Accept\": \"application/json\", \"X-Request-Id\": \"req-12345678\"}}}}";
    assert!(none(".omp/mcp.json", content, "OMP-"));
    // Secret-shaped env names flag; substring lookalikes do not.
    let env = "{\"mcpServers\": {\"ctx\": {\"type\": \"stdio\", \"command\": \"npx\", \"env\": {\"MONKEY\": \"some-long-value\", \"OAUTH_URL\": \"https://example.com/auth\"}}}}";
    assert!(none(".omp/mcp.json", env, "OMP-"));
    let secret_env = "{\"mcpServers\": {\"ctx\": {\"type\": \"stdio\", \"command\": \"npx\", \"env\": {\"API_KEY\": \"sk-live-1234567890abcdef\"}}}}";
    assert!(has(".omp/mcp.json", secret_env, "OMP-MCP-002"));
}

#[test]
fn omp_models_flag_literal_header_secrets() {
    let content = "providers:\n  acme:\n    headers:\n      Authorization: Bearer sk-live-1234567890abcdef\n      Accept: application/json\n    models: []\n";
    assert!(has(".omp/models.yml", content, "OMP-MDL-002"));
    let bare_env = "providers:\n  acme:\n    headers:\n      Authorization: ACME_AUTH_HEADER\n    models: []\n";
    assert!(none(".omp/models.yml", bare_env, "OMP-"));
    let command_ref = "providers:\n  acme:\n    headers:\n      Authorization: \"!printf 'Bearer %s' \\\"$ACME_TOKEN\\\"\"\n    models: []\n";
    assert!(none(".omp/models.yml", command_ref, "OMP-"));
    // OMP does not expand `$VAR` inside `models.yml` headers.
    let unexpanded_dollar = "providers:\n  acme:\n    headers:\n      Authorization: Bearer $ACME_TOKEN\n    models: []\n";
    assert!(has(".omp/models.yml", unexpanded_dollar, "OMP-MDL-002"));
}

#[test]
fn omp_parse_errors_name_their_file_kind() {
    let plugin = diagnostics(".omp-plugin/plugin.json", "{invalid");
    assert!(
        plugin
            .iter()
            .any(|d| d.rule == "OMP-PL-001" && d.message.contains("plugin manifest")),
        "{plugin:?}"
    );
    let models = diagnostics(".omp/models.yml", "providers: {");
    assert!(
        models
            .iter()
            .any(|d| d.rule == "OMP-MDL-001" && d.message.contains("models")),
        "{models:?}"
    );
}

#[test]
fn omp_mcp_secret_env_key_flags_exactly_once() {
    let content = "{\"mcpServers\": {\"ctx\": {\"type\": \"stdio\", \"command\": \"npx\", \"env\": {\"token\": \"sk-live-1234567890abcdef\"}}}}";
    let found = rules(".omp/mcp.json", content);
    assert_eq!(
        found.iter().filter(|id| *id == "OMP-MCP-002").count(),
        1,
        "secret-named env entry must flag once, got {found:?}"
    );
}

#[test]
fn omp_env_reference_forms_are_not_literals() {
    assert!(none(
        ".omp/config.yml",
        "live:\n  apiKey: OPENAI_API_KEY\nmnemopi:\n  llmApiKey: OPENAI_API_KEY\n",
        "OMP-"
    ));
    assert!(none(
        ".omp/config.yml",
        "live:\n  apiKey: \"!pass show openai\"\n",
        "OMP-"
    ));
    assert!(has(
        ".omp/config.yml",
        "mnemopi:\n  llmApiKey: \"!pass show openai\"\n",
        "OMP-CFG-004"
    ));
    assert!(has(
        ".omp/config.yml",
        "auth:\n  broker:\n    token: $OMP_BROKER_TOKEN\n",
        "OMP-CFG-004"
    ));
    assert!(none(
        ".omp/mcp.json",
        "{\"mcpServers\": {\"ctx\": {\"type\": \"stdio\", \"command\": \"npx\", \"env\": {\"TOKEN\": \"Bearer ${TOKEN}\", \"API_KEY\": \"OPENAI_API_KEY\", \"AUTH_TOKEN\": \"!pass show auth\"}, \"oauth\": {\"clientSecret\": \"${OAUTH_SECRET}\"}}}}",
        "OMP-"
    ));
    // Unbraced `$VAR` is not expanded by OMP MCP discovery, and `oauth.clientSecret` does not run `resolveConfigValue`.
    assert!(has(
        ".omp/mcp.json",
        "{\"mcpServers\": {\"ctx\": {\"type\": \"stdio\", \"command\": \"npx\", \"env\": {\"TOKEN\": \"Bearer $TOKEN\"}}}}",
        "OMP-MCP-002"
    ));
    assert!(has(
        ".omp/mcp.json",
        "{\"mcpServers\": {\"ctx\": {\"type\": \"stdio\", \"command\": \"npx\", \"oauth\": {\"clientSecret\": \"OAUTH_SECRET_VAR\"}}}}",
        "OMP-MCP-002"
    ));
}

#[test]
fn omp_config_scalar_given_object_is_type_error() {
    let found = rules(".omp/config.yml", "symbolPreset:\n  nested: 1\n");
    assert!(
        found.contains(&"OMP-CFG-003".to_string()),
        "scalar given an object must be a type error, got {found:?}"
    );
    assert!(
        !found.contains(&"OMP-CFG-002".to_string()),
        "scalar given an object must not flag unknown, got {found:?}"
    );
}

#[test]
fn omp_toggle_disables_omp_rules() {
    let mut config = agnix_core::LintConfig::default();
    config.rules_mut().omp = false;
    let found = agnix_core::validate_content(
        Path::new(".omp/config.yml"),
        "notASetting: 1\n",
        &config,
        &agnix_core::ValidatorRegistry::with_defaults(),
    );
    assert!(
        found.iter().all(|d| !d.rule.starts_with("OMP-")),
        "omp = false must silence OMP rules, got {found:?}"
    );
}

#[test]
fn omp_models_duplicate_id_at_third_model_anchors_at_own_line() {
    // The occurrence index is file-global: a duplicate that is the
    // third `id:` entry must anchor at line 6, not always at the
    // second `id:` entry.
    let content = "providers:\n  acme:\n    models:\n      - id: first\n      - id: second\n      - id: first\n";
    let found = diagnostics(".omp/models.yml", content);
    let duplicate = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-003")
        .expect("OMP-MDL-003 fires");
    assert_eq!(
        duplicate.line, 6,
        "duplicate id must anchor at its own line, got line {}",
        duplicate.line
    );
}

#[test]
fn omp_models_duplicate_id_points_at_second_occurrence() {
    let content = "providers:\n  acme:\n    models:\n      - id: same\n      - id: same\n";
    let found = diagnostics(".omp/models.yml", content);
    let duplicate = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-003")
        .expect("OMP-MDL-003 fires");
    assert_eq!(
        duplicate.line, 5,
        "duplicate id must anchor at the second occurrence, got line {}",
        duplicate.line
    );
}

#[test]
fn omp_config_repeated_leaf_anchors_at_own_parent() {
    // `enabled` appears under two known containers; the bad value is
    // under `archive`, so OMP-CFG-003 must anchor at line 4, not at
    // the first `enabled` under `advisor`.
    let content = "advisor:\n  enabled: true\narchive:\n  enabled: bogus\n";
    let found = diagnostics(".omp/config.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-CFG-003")
        .expect("OMP-CFG-003 fires");
    assert_eq!(
        bad.line, 4,
        "repeated leaf must anchor under its own parent, got line {}",
        bad.line
    );
}

#[test]
fn omp_models_api_key_anchors_at_own_provider() {
    // The literal key is under `beta`; the env reference under `alpha`
    // must not attract the diagnostic.
    let content = "providers:\n  alpha:\n    apiKey: ALPHA_API_KEY\n  beta:\n    apiKey: literal-secret-value\n";
    let found = diagnostics(".omp/models.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-002")
        .expect("OMP-MDL-002 fires");
    assert_eq!(
        bad.line, 5,
        "apiKey must anchor under its own provider, got line {}",
        bad.line
    );
}

#[test]
fn omp_mcp_secret_header_flagged_exactly_once() {
    // A `token` header is handled by the header scan; the generic
    // secret-key scan must not report it a second time.
    let content = r#"{
  "mcpServers": {
    "demo": {
      "type": "stdio",
      "command": "demo-mcp",
      "headers": {
        "token": "literal-secret-value"
      }
    }
  }
}
"#;
    let found = diagnostics(".omp/mcp.json", content);
    assert_eq!(
        found.iter().filter(|d| d.rule == "OMP-MCP-002").count(),
        1,
        "secret header must flag exactly once, got {found:?}"
    );
}

#[test]
fn omp_config_spread_constant_enums_accept_upstream_values() {
    // `snapcompact.shape` and `browser.relayBrowser` resolve from
    // spread constant tables upstream, not literal `values` arrays.
    assert!(none(
        ".omp/config.yml",
        "snapcompact:\n  shape: 8x8u-bw\nbrowser:\n  relayBrowser: chrome\n",
        "OMP-CFG-003"
    ));
    assert!(has(
        ".omp/config.yml",
        "snapcompact:\n  shape: not-a-shape\n",
        "OMP-CFG-003"
    ));
}

#[test]
fn omp_models_schema_error_in_second_model_anchors_there() {
    // The bad `reasoning` is in the second model; the pointer carries
    // index 1, so OMP-MDL-001 must anchor at line 7, not line 5.
    let content = "providers:\n  a:\n    models:\n      - id: one\n        reasoning: true\n      - id: two\n        reasoning: bogus\n";
    let found = diagnostics(".omp/models.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-001")
        .expect("OMP-MDL-001 fires");
    assert_eq!(
        bad.line, 7,
        "schema error must anchor inside its own array entry, got line {}",
        bad.line
    );
}

#[test]
fn omp_models_dotted_provider_id_api_key_anchors_at_own_line() {
    // `llama.cpp` is a valid provider id; the literal key under it
    // must anchor at line 5, not at the first `apiKey` (line 3).
    let content = "providers:\n  openai:\n    apiKey: OPENAI_KEY\n  llama.cpp:\n    apiKey: sk-live-1234567890\n";
    let found = diagnostics(".omp/models.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-002")
        .expect("OMP-MDL-002 fires");
    assert_eq!(
        bad.line, 5,
        "dotted provider id must anchor at its own apiKey, got line {}",
        bad.line
    );
}

#[test]
fn omp_config_flat_dotted_key_anchors_at_its_line() {
    // A flat `secrets.enabled: bogus` line is the setting itself; the
    // diagnostic must anchor at line 1, not fall back to another
    // `enabled` or the file start by coincidence of leaf search.
    let content = "secrets.enabled: bogus\narchive:\n  enabled: true\n";
    let found = diagnostics(".omp/config.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-CFG-003")
        .expect("OMP-CFG-003 fires");
    assert_eq!(
        bad.line, 1,
        "flat dotted key must anchor at its own line, got line {}",
        bad.line
    );
}

#[test]
fn omp_models_secret_header_anchors_at_own_model() {
    // The first model has headers but no Authorization; the literal
    // Authorization is in the second model and must anchor at line 8.
    let content = "providers:\n  a:\n    models:\n      - id: one\n        headers:\n          Accept: application/json\n      - id: two\n        headers:\n          Authorization: Bearer abcdefghijkl\n";
    let found = diagnostics(".omp/models.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-002")
        .expect("OMP-MDL-002 fires");
    assert_eq!(
        bad.line, 9,
        "secret header must anchor in its own model, got line {}",
        bad.line
    );
}

#[test]
fn omp_marketplace_missing_source_anchors_at_own_entry() {
    // Entry `a` has no `source`; the diagnostic must anchor inside
    // entry `a` (its first key, line 6), not at `b`'s `source` line.
    let content = r#"{
  "name": "market",
  "owner": { "name": "me" },
  "plugins": [
    {
      "name": "a"
    },
    {
      "name": "b",
      "source": "./b"
    }
  ]
}
"#;
    let found = diagnostics(".omp-plugin/marketplace.json", content);
    let flagged: Vec<_> = found.iter().filter(|d| d.rule == "OMP-PL-002").collect();
    assert_eq!(flagged.len(), 1, "exactly one OMP-PL-002, got {found:?}");
    assert_eq!(
        flagged[0].line, 6,
        "missing source must anchor at its own entry, got line {}",
        flagged[0].line
    );
}

#[test]
fn omp_config_nested_same_leaf_does_not_shadow_parent() {
    // `github.cache.enabled` is valid; the bad `github.enabled` on
    // line 4 must anchor there, not at the nested leaf on line 3.
    let content = "github:\n  cache:\n    enabled: true\n  enabled: bogus\n";
    let found = diagnostics(".omp/config.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-CFG-003")
        .expect("OMP-CFG-003 fires");
    assert_eq!(
        bad.line, 4,
        "parent leaf must not anchor at a nested sibling, got line {}",
        bad.line
    );
}

#[test]
fn omp_models_secret_header_not_shadowed_by_model_header() {
    // A header inside model 0 must not shadow the provider-level
    // `headers` on line 8.
    let content = "providers:\n  a:\n    models:\n      - id: one\n        headers:\n          Authorization: TOK\n    headers:\n      Authorization: Bearer abcdefghijkl\n";
    let found = diagnostics(".omp/models.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-002")
        .expect("OMP-MDL-002 fires");
    assert_eq!(
        bad.line, 8,
        "provider headers must anchor at their own line, got line {}",
        bad.line
    );
}

#[test]
fn omp_models_unindented_list_items_anchor() {
    // List items at the same indent as `models:` are valid YAML and
    // must stay nested under it; the duplicate anchors at line 6.
    let content = "providers:\n  a:\n    models:\n    - id: one\n    - id: dup\n    - id: dup\n";
    let found = diagnostics(".omp/models.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-003")
        .expect("OMP-MDL-003 fires");
    assert_eq!(
        bad.line, 6,
        "unindented list duplicate must anchor at its own line, got line {}",
        bad.line
    );
}

#[test]
fn omp_models_schema_error_ignores_nested_lists_in_earlier_model() {
    // Model 0's `input` list must not be counted as `models` items:
    // the missing-`id` error for model 1 anchors at line 8.
    let content = "providers:\n  a:\n    models:\n      - id: one\n        input:\n          - text\n          - image\n      - name: two\n";
    let found = diagnostics(".omp/models.yml", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-001")
        .expect("OMP-MDL-001 fires");
    assert_eq!(
        bad.line, 8,
        "schema error must anchor at the second model, got line {}",
        bad.line
    );
}

#[test]
fn omp_mcp_inline_env_object_anchors_at_own_line() {
    // Server `b`'s inline `env` object holds the literal secret; the
    // diagnostic must anchor at line 9, not at `a`'s env on line 5.
    let content = r#"{
  "mcpServers": {
    "a": {
      "command": "x",
      "env": { "API_KEY": "${API_KEY}" }
    },
    "b": {
      "command": "y",
      "env": { "API_KEY": "sk-live-1234567890" }
    }
  }
}
"#;
    let found = diagnostics(".omp/mcp.json", content);
    let bad = found
        .iter()
        .find(|d| d.rule == "OMP-MCP-002")
        .expect("OMP-MCP-002 fires");
    assert_eq!(
        bad.line, 9,
        "inline env secret must anchor at its own line, got line {}",
        bad.line
    );
}

#[test]
fn omp_marketplace_inline_entry_anchors_at_own_line() {
    // Entry `a` is on one line; its missing `source` must anchor at
    // line 5, not inside entry `b`.
    let content = r#"{
  "name": "m",
  "owner": { "name": "me" },
  "plugins": [
    { "name": "a" },
    {
      "name": "b",
      "source": "./b"
    }
  ]
}
"#;
    let found = diagnostics(".omp-plugin/marketplace.json", content);
    let flagged: Vec<_> = found.iter().filter(|d| d.rule == "OMP-PL-002").collect();
    assert_eq!(flagged.len(), 1, "exactly one OMP-PL-002, got {found:?}");
    assert_eq!(
        flagged[0].line, 5,
        "inline entry must anchor at its own line, got line {}",
        flagged[0].line
    );
}

#[test]
fn omp_mcp_server_level_checks_apply() {
    // Shared McpValidator server-level rules run on OMP mcp.json too:
    // an unpinned npx package triggers MCP-027.
    let found = diagnostics(
        ".omp/mcp.json",
        "{\"mcpServers\": {\"local\": {\"command\": \"npx\", \"args\": [\"-y\", \"some-mcp-server\"]}}}",
    );
    assert!(
        found.iter().any(|d| d.rule == "MCP-027"),
        "expected MCP-027 from the shared server checks, got {found:?}"
    );
}

#[test]
fn omp_config_accepts_settings_from_live_install() {
    let content = "theme:\n  dark: dark\n  light: light\nsymbolPreset: ascii\nmodelRoles:\n  default: anthropic/claude-sonnet-4-5\n  smol: splash/meta-models/Muse-Glimmer-1.5-30B-GGUF:INT4-Q4_K\nsetupComplete: true\n";
    assert!(
        none(".omp/config.yml", content, "OMP-"),
        "{:?}",
        rules(".omp/config.yml", content)
    );
    assert!(none("/home/me/.omp/agent/config.yml", content, "OMP-"));
}

#[test]
fn omp_config_rejects_malformed_yaml() {
    assert!(has(".omp/config.yml", "theme: [unclosed\n", "OMP-CFG-001"));
    assert!(has(".omp/models.yml", "providers: {", "OMP-MDL-001"));
}

#[test]
fn omp_config_flags_unknown_settings() {
    assert!(has(
        ".omp/config.yml",
        "themee:\n  dark: dark\n",
        "OMP-CFG-002"
    ));
    assert!(has(
        ".omp/config.yml",
        "setupComplete: true\nbogusKey: 1\n",
        "OMP-CFG-002"
    ));
}

#[test]
fn omp_config_accepts_domain_settings_from_live_install() {
    // Settings declared outside `config/` (extensibility, gc, skills
    // domains) are part of the contract; the live `~/.omp/agent/
    // config.yml` carries `disabledExtensions`, which an earlier
    // extraction pass missed.
    assert!(none(
        ".omp/config.yml",
        "disabledExtensions: []\nenabledExtensions: [foo]\nskills:\n  enablePiProject: true\ngc:\n  retainNewestGlobal: 10\n",
        "OMP-"
    ));
    assert!(has(
        ".omp/config.yml",
        "disabledExtensions: not-a-list\n",
        "OMP-CFG-003"
    ));
}

#[test]
fn omp_config_flags_wrong_types_and_enum_values() {
    assert!(has(
        ".omp/config.yml",
        "colorBlindMode: maybe\n",
        "OMP-CFG-003"
    ));
    assert!(has(
        ".omp/config.yml",
        "symbolPreset: nonsense\n",
        "OMP-CFG-003"
    ));
    assert!(has(
        ".omp/config.yml",
        "theme:\n  dark: 42\n",
        "OMP-CFG-003"
    ));
}

#[test]
fn omp_config_flags_literal_credentials() {
    assert!(has(
        ".omp/config.yml",
        "live:\n  apiKey: sk-live-1234567890abcdef\n",
        "OMP-CFG-004"
    ));
    assert!(has(
        ".omp/config.yml",
        "live:\n  apiKey: \"$OMP_LIVE_API_KEY\"\n",
        "OMP-CFG-004"
    ));
    assert!(!has(
        ".omp/config.yml",
        "live:\n  apiKey: OMP_LIVE_API_KEY\n",
        "OMP-CFG-004"
    ));
}

#[test]
fn omp_models_accept_valid_providers() {
    let content = "providers:\n  splash:\n    baseUrl: https://splash.example/v1\n    api: openai-completions\n    models:\n      - id: meta-models/Muse-Glimmer-1.5-30B-GGUF:INT4-Q4_K\n        contextWindow: 262144\n        maxTokens: 8192\n";
    assert!(
        none(".omp/agent/models.yml", content, "OMP-"),
        "{:?}",
        rules(".omp/agent/models.yml", content)
    );
}

#[test]
fn omp_models_schema_errors() {
    // Provider `api` is an enum upstream.
    assert!(has(
        ".omp/agent/models.yml",
        "providers:\n  x:\n    api: not-a-real-api\n",
        "OMP-MDL-001"
    ));
    // Model entries require an id.
    assert!(has(
        ".omp/agent/models.yml",
        "providers:\n  x:\n    models:\n      - name: no id here\n",
        "OMP-MDL-001"
    ));
}

#[test]
fn omp_models_flags_literal_api_keys_and_duplicate_ids() {
    assert!(has(
        ".omp/agent/models.yml",
        "providers:\n  x:\n    apiKey: sk-secret-1234567890abcdef\n",
        "OMP-MDL-002"
    ));
    assert!(!has(
        ".omp/agent/models.yml",
        "providers:\n  x:\n    apiKey: X_API_KEY\n",
        "OMP-MDL-002"
    ));
    assert!(!has(
        ".omp/agent/models.yml",
        "providers:\n  x:\n    apiKey: \"!pass show x\"\n",
        "OMP-MDL-002"
    ));
    // `$VAR` is not interpolated by OMP's `resolveConfigValue` in `models.yml`.
    assert!(has(
        ".omp/agent/models.yml",
        "providers:\n  x:\n    apiKey: \"$X_API_KEY\"\n",
        "OMP-MDL-002"
    ));
    assert!(has(
        ".omp/agent/models.yml",
        "providers:\n  x:\n    models:\n      - id: dup\n      - id: dup\n",
        "OMP-MDL-003"
    ));
}

#[test]
fn omp_mcp_accepts_schema_valid_servers() {
    let content = r#"{
  "$schema": "https://raw.githubusercontent.com/can1357/oh-my-pi/main/packages/coding-agent/src/config/mcp-schema.json",
  "mcpServers": {
    "ctx": { "type": "stdio", "command": "npx", "args": ["-y", "ctx7-mcp@latest"] },
    "docs": { "type": "http", "url": "https://example.com/mcp" }
  }
}"#;
    assert!(
        none(".omp/mcp.json", content, "OMP-"),
        "{:?}",
        rules(".omp/mcp.json", content)
    );
}

#[test]
fn omp_mcp_rejects_malformed_json_and_schema_errors() {
    assert!(has(".omp/mcp.json", "{ not json", "OMP-MCP-001"));
    assert!(has(
        ".omp/mcp.json",
        r#"{"mcpServers": {"bad": {"type": "stdio"}}}"#,
        "OMP-MCP-001"
    ));
    assert!(has(
        ".omp/mcp.json",
        r#"{"mcpServers": {"bad": {"type": "carrier-pigeon"}}}"#,
        "OMP-MCP-001"
    ));
}

#[test]
fn omp_mcp_flags_literal_env_and_header_secrets() {
    assert!(has(
        ".omp/mcp.json",
        r#"{"mcpServers": {"x": {"type": "stdio", "command": "node", "env": {"API_KEY": "sk-live-1234567890abcdef"}}}}"#,
        "OMP-MCP-002"
    ));
    assert!(!has(
        ".omp/mcp.json",
        r#"{"mcpServers": {"x": {"type": "stdio", "command": "node", "env": {"API_KEY": "${X_API_KEY}"}}}}"#,
        "OMP-MCP-002"
    ));
    assert!(has(
        ".omp/mcp.json",
        r#"{"mcpServers": {"x": {"type": "stdio", "command": "node", "env": {"API_KEY": "$X_API_KEY"}}}}"#,
        "OMP-MCP-002"
    ));
    assert!(has(
        ".omp/mcp.json",
        r#"{"mcpServers": {"x": {"type": "http", "url": "https://example.com", "headers": {"Authorization": "Bearer abcdefghijklmnop"}}}}"#,
        "OMP-MCP-002"
    ));
}

#[test]
fn omp_plugin_manifest_requires_name() {
    assert!(none(
        ".omp/plugins/demo/plugin.json",
        r#"{"name": "demo", "version": "1.0.0"}"#,
        "OMP-"
    ));
    assert!(has(
        ".omp/plugins/demo/plugin.json",
        r#"{"version": "1.0.0"}"#,
        "OMP-PL-001"
    ));
    assert!(has(".omp/plugins/demo/plugin.json", "{ nope", "OMP-PL-001"));
}

#[test]
fn omp_marketplace_requires_catalog_fields() {
    let valid = r#"{
  "name": "my-marketplace",
  "owner": { "name": "Your Name" },
  "plugins": [{ "name": "demo", "source": "./plugins/demo" }]
}"#;
    assert!(
        none(".omp-plugin/marketplace.json", valid, "OMP-"),
        "{:?}",
        rules(".omp-plugin/marketplace.json", valid)
    );
    assert!(has(
        ".omp-plugin/marketplace.json",
        r#"{"owner": {"name": "x"}, "plugins": []}"#,
        "OMP-PL-002"
    ));
    assert!(has(
        ".omp-plugin/marketplace.json",
        r#"{"name": "m", "plugins": []}"#,
        "OMP-PL-002"
    ));
    assert!(has(
        ".omp-plugin/marketplace.json",
        r#"{"name": "m", "owner": {"name": "x"}, "plugins": [{"name": "no-source"}]}"#,
        "OMP-PL-002"
    ));
}

#[test]
fn omp_keybindings_accept_valid_and_unbind() {
    let content =
        "app.model.cycleForward: Ctrl+P\napp.plan.toggle: [Alt+Shift+P, F2]\ntui.editor.redo: []\n";
    assert!(
        none(".omp/agent/keybindings.yml", content, "OMP-"),
        "{:?}",
        rules(".omp/agent/keybindings.yml", content)
    );
}

#[test]
fn omp_keybindings_flag_unknown_actions_and_bad_shapes() {
    assert!(has(
        ".omp/agent/keybindings.yml",
        "app.nope.action: Ctrl+X\n",
        "OMP-KB-001"
    ));
    assert!(has(
        ".omp/agent/keybindings.yml",
        "app.clear: 42\n",
        "OMP-KB-002"
    ));
    assert!(has(
        ".omp/agent/keybindings.yml",
        "app.clear: [Ctrl+X, 42]\n",
        "OMP-KB-002"
    ));
}

#[test]
fn omp_keybindings_flag_malformed_chords() {
    for chord in ["Ctrl+", "Meta+X+Y", "Ctrl+Ctrl+P", ""] {
        assert!(
            has(
                ".omp/agent/keybindings.yml",
                &format!("app.clear: \"{chord}\"\n"),
                "OMP-KB-003"
            ),
            "chord {chord:?}"
        );
    }
    assert!(!has(
        ".omp/agent/keybindings.yml",
        "app.clear: Shift+Ctrl+P\n",
        "OMP-KB-003"
    ));
    assert!(!has(
        ".omp/agent/keybindings.yml",
        "app.clear: Esc\n",
        "OMP-KB-003"
    ));
}

#[test]
fn omp_config_non_object_root_is_rejected() {
    assert!(has(".omp/config.yml", "- one\n- two\n", "OMP-CFG-001"));
}

#[test]
fn omp_config_null_root_is_an_empty_object() {
    assert!(none(".omp/config.yml", "null\n", "OMP-"));
}

#[test]
fn omp_config_exotic_yaml_scalars_do_not_crash() {
    // Integers, non-finite floats and tagged scalars bridge to JSON
    // without panicking; only the unknown key is flagged.
    assert!(has(".omp/config.yml", "notASetting: 42\n", "OMP-CFG-002"));
    assert!(has(".omp/config.yml", "notASetting: .inf\n", "OMP-CFG-002"));
    assert!(has(
        ".omp/config.yml",
        "notASetting: !!str 42\n",
        "OMP-CFG-002"
    ));
}

#[test]
fn omp_config_wrong_scalar_types_are_flagged() {
    // Nested number setting given a string.
    assert!(has(
        ".omp/config.yml",
        "advisor:\n  immuneTurns: many\n",
        "OMP-CFG-003"
    ));
    // Null given to an enum setting.
    assert!(has(".omp/config.yml", "symbolPreset: ~\n", "OMP-CFG-003"));
    // Record setting given a scalar.
    assert!(has(
        ".omp/config.yml",
        "modelRoles: scalar\n",
        "OMP-CFG-003"
    ));
    // Array setting given a scalar.
    assert!(has(
        ".omp/config.yml",
        "bash:\n  patterns: one\n",
        "OMP-CFG-003"
    ));
}

#[test]
fn omp_models_non_object_providers_are_flagged() {
    assert!(has(
        ".omp/agent/models.yml",
        "providers: 42\n",
        "OMP-MDL-001"
    ));
}

#[test]
fn omp_keybindings_non_object_root_is_flagged() {
    // `yaml_object` rejects a sequence root as a malformed keybindings
    // definition rather than letting the binding checks run.
    assert!(has(
        ".omp/agent/keybindings.yml",
        "- one\n- two\n",
        "OMP-KB-002"
    ));
}

#[test]
fn omp_config_credential_record_with_secret_is_flagged() {
    assert!(has(
        ".omp/config.yml",
        "images:\n  urls:\n    credentials:\n      token: sk-live-1234567890abcdef\n",
        "OMP-CFG-004"
    ));
}

#[test]
fn omp_mcp_flags_named_secret_keys() {
    assert!(has(
        ".omp/mcp.json",
        r#"{"mcpServers": {"x": {"type": "stdio", "command": "node", "apiKey": "sk-live-1234567890abcdef"}}}"#,
        "OMP-MCP-002"
    ));
}

fn rules_with_config(
    path: &str,
    content: &str,
    configure: impl FnOnce(&mut LintConfig),
) -> Vec<String> {
    let mut config = LintConfig::default();
    configure(&mut config);
    validate_content(
        Path::new(path),
        content,
        &config,
        &ValidatorRegistry::with_defaults(),
    )
    .into_iter()
    .map(|diagnostic| diagnostic.rule)
    .collect()
}

#[test]
fn omp_mcp_secret_check_honors_disabled_rule() {
    let found = rules_with_config(
        ".omp/mcp.json",
        r#"{"mcpServers": {"x": {"type": "stdio", "command": "node", "env": {"API_KEY": "sk-live-1234567890abcdef"}}}}"#,
        |config| {
            config
                .rules_mut()
                .disabled_rules
                .push("OMP-MCP-002".to_string())
        },
    );
    assert!(
        !found.iter().any(|id| id == "OMP-MCP-002"),
        "disabled rule still fired: {found:?}"
    );
}

#[test]
fn omp_marketplace_entry_missing_name_is_flagged() {
    assert!(has(
        ".omp-plugin/marketplace.json",
        r#"{"name": "m", "owner": {"name": "x"}, "plugins": [{}]}"#,
        "OMP-PL-002"
    ));
}

#[test]
fn omp_marketplace_missing_plugins_is_flagged() {
    assert!(has(
        ".omp-plugin/marketplace.json",
        r#"{"name": "m", "owner": {"name": "x"}}"#,
        "OMP-PL-002"
    ));
}

#[test]
fn omp_mcp_secret_keys_match_case_insensitively() {
    // Secret-key matching ignores case: `APIKey` and `PASSWORD` are
    // the same keys as `apiKey` and `password`.
    let found = rules(
        ".omp/mcp.json",
        r#"{"mcpServers": {"local": {"APIKey": "literal-secret-value", "PASSWORD": "another-literal-secret"}}}"#,
    );
    assert_eq!(
        found
            .iter()
            .filter(|id| id.as_str() == "OMP-MCP-002")
            .count(),
        2,
        "both mixed-case secret keys must flag, got {found:?}"
    );
}

#[test]
fn omp_marketplace_check_honors_disabled_rule() {
    let found = rules_with_config(".omp-plugin/marketplace.json", r#"{}"#, |config| {
        config
            .rules_mut()
            .disabled_rules
            .push("OMP-PL-002".to_string())
    });
    assert!(
        !found.iter().any(|id| id == "OMP-PL-002"),
        "disabled rule still fired: {found:?}"
    );
}

#[test]
fn omp_non_string_yaml_keys_are_preserved_and_flagged() {
    let cfg = diagnostics(
        ".omp/config.yml",
        "setupComplete: true\n123: true\ntrue: false\n~: 1\n",
    );
    let mut lines: Vec<usize> = cfg
        .iter()
        .filter(|d| d.rule == "OMP-CFG-002")
        .map(|d| d.line)
        .collect();
    lines.sort_unstable();
    assert_eq!(lines, vec![2, 3, 4], "expected 3 unknown keys: {cfg:?}");

    let kb = diagnostics(".omp/keybindings.yml", "123: Ctrl+P\n");
    let bad = kb
        .iter()
        .find(|d| d.rule == "OMP-KB-001")
        .expect("numeric keybinding action must flag OMP-KB-001");
    assert_eq!(bad.line, 1);
}

#[test]
fn omp_single_line_json_and_flow_yaml_anchor_at_offending_entry() {
    let single_line_mcp = "\u{feff}{\"mcpServers\":{\"a\":{\"command\":\"x\",\"env\":{\"API_KEY\":\"${K}\"}},\"b\":{\"command\":\"y\",\"env\":{\"API_KEY\":\"sk-live-1234567890\"}}}}";
    let mcp_diags = diagnostics(".omp/mcp.json", single_line_mcp);
    let flagged = mcp_diags
        .iter()
        .find(|d| d.rule == "OMP-MCP-002")
        .expect("OMP-MCP-002 fires on server b");
    let b_char_col = single_line_mcp[..single_line_mcp.find(r#""b""#).unwrap()]
        .chars()
        .count();
    assert!(
        flagged.column > b_char_col,
        "BOM-prefixed single-line JSON diagnostic must point inside server b, got col {}",
        flagged.column
    );

    let flow_models =
        "providers:\n  a: { apiKey: ALPHA_API_KEY }\n  b: { apiKey: sk-live-1234567890 }\n";
    let model_diags = diagnostics(".omp/models.yml", flow_models);
    let flow_flagged = model_diags
        .iter()
        .find(|d| d.rule == "OMP-MDL-002")
        .expect("OMP-MDL-002 fires on flow provider b");
    assert_eq!(flow_flagged.line, 3);
}

#[test]
fn omp_models_duplicate_id_with_non_string_id_and_reverse_providers() {
    let content = "providers:\n  zeta:\n    models:\n      - id: 123\n      - id: dup\n      - id: dup\n  alpha:\n    models:\n      - id: dup\n";
    let found = diagnostics(".omp/models.yml", content);
    let dup = found
        .iter()
        .find(|d| d.rule == "OMP-MDL-003")
        .expect("OMP-MDL-003 fires");
    assert_eq!(dup.line, 6, "duplicate must anchor on zeta's second dup");
    assert!(
        found.iter().any(|d| d.rule == "OMP-MDL-001" && d.line == 4),
        "non-string id must flag OMP-MDL-001 at line 4, got {found:?}"
    );
}

#[test]
fn omp_keybindings_accept_clear_and_plus_chords() {
    let valid = "app.clear: [clear, ctrl+clear, \"+\", ctrl++]\n";
    assert!(
        none(".omp/keybindings.yml", valid, "OMP-"),
        "{:?}",
        diagnostics(".omp/keybindings.yml", valid)
    );
    for bad in ["\" \"", "ctrl++a", "ctrl+control+p"] {
        assert!(
            has(
                ".omp/keybindings.yml",
                &format!("app.clear: {bad}\n"),
                "OMP-KB-003"
            ),
            "{bad} must flag OMP-KB-003"
        );
    }
}

#[test]
fn omp_marketplace_accepts_object_sources_and_rejects_malformed_ones() {
    let valid = r#"{
  "name": "official",
  "owner": { "name": "OMP" },
  "plugins": [
    { "name": "gh", "source": { "source": "github", "repo": "org/repo", "ref": "main" } },
    { "name": "git", "source": { "source": "url", "url": "https://example.com/p.git" } },
    { "name": "sub", "source": { "source": "git-subdir", "url": "https://example.com/m.git", "path": "plugins/sub" } },
    { "name": "pkg", "source": { "source": "npm", "package": "@scope/omp-plugin", "version": "1.0.0" } }
  ]
}"#;
    assert!(
        none(".omp-plugin/marketplace.json", valid, "OMP-"),
        "{:?}",
        diagnostics(".omp-plugin/marketplace.json", valid)
    );

    let invalid = "{\n  \"name\": \"official\",\n  \"owner\": { \"name\": \"OMP\" },\n  \"plugins\": [\n    { \"name\": \"ok\", \"source\": \"./ok\" },\n    {\n      \"name\": \"bad\",\n      \"source\": { \"source\": \"github\" }\n    }\n  ]\n}\n";
    let found = diagnostics(".omp-plugin/marketplace.json", invalid);
    let bad: Vec<_> = found.iter().filter(|d| d.rule == "OMP-PL-002").collect();
    assert_eq!(bad.len(), 1, "{found:?}");
    assert_eq!(bad[0].line, 8);
}

#[test]
fn omp_models_provider_type_and_discovery_schemas() {
    let valid = "providers:\n  local-vllm:\n    type: vllm\n    baseUrl: http://localhost:8000/v1\n    discovery:\n      type: openai-models-list\n      timeoutMs: 5000\n  local-sglang:\n    type: sglang\n    baseUrl: http://localhost:30000/v1\n";
    assert!(
        none(".omp/models.yml", valid, "OMP-"),
        "{:?}",
        diagnostics(".omp/models.yml", valid)
    );
    // `openai-models-list` is a discovery type, not a provider endpoint type.
    assert!(has(
        ".omp/models.yml",
        "providers:\n  bad:\n    type: openai-models-list\n",
        "OMP-MDL-001"
    ));
    // `vllm` is a provider endpoint type, not a discovery type.
    assert!(has(
        ".omp/models.yml",
        "providers:\n  bad:\n    discovery:\n      type: vllm\n",
        "OMP-MDL-001"
    ));
}

#[test]
fn omp_subagents_and_standalone_plugin_skills_are_not_misclassified() {
    // `.omp/agents/*.md` and `~/.omp/agent/agents/*.md` are OMP subagents, not Claude Code agents.
    for path in [
        ".omp/agents/researcher.md",
        "/home/me/.omp/agent/agents/researcher.md",
        "/home/me/.omp/profiles/work/agent/agents/researcher.md",
        ".omp/plugins/demo/agents/researcher.md",
    ] {
        let found = rules(path, "---\nname: researcher\ntools: [bash]\n---\nBody.\n");
        assert!(
            !found.iter().any(|id| id.starts_with("CC-AG-")),
            "{path} must not trigger Claude Code agent rules, got {found:?}"
        );
    }

    // Standalone OMP plugin repo with `.omp-plugin/plugin.json` resolves its `skills/` to OMP.
    let fs = std::sync::Arc::new(agnix_core::MockFileSystem::new());
    fs.add_file(
        Path::new("/work/omp-plugin/.omp-plugin/plugin.json"),
        r#"{"name":"demo"}"#,
    );
    let skill_path = Path::new("/work/omp-plugin/skills/review/SKILL.md");
    let skill_content = "---\nname: review\ndescription: Review changes before shipping.\nglobs: [\"**/*.rs\"]\nalwaysApply: false\n---\nReview the patch.\n";
    fs.add_file(skill_path, skill_content);
    let config = LintConfig::builder().fs(fs).build().unwrap();
    let diags = validate_content(
        skill_path,
        skill_content,
        &config,
        &ValidatorRegistry::with_defaults(),
    );
    assert!(
        !diags.iter().any(|d| d.rule.starts_with("CC-SK-")),
        "standalone .omp-plugin skill must be scoped to OMP, got {diags:?}"
    );
}
