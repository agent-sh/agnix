use assert_cmd::Command;
use predicates::prelude::*;

fn agnix() -> Command {
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("agnix");
    cmd.current_dir(workspace_root());
    cmd
}

fn workspace_root() -> &'static std::path::Path {
    use std::sync::OnceLock;

    static ROOT: OnceLock<std::path::PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for ancestor in manifest_dir.ancestors() {
            let cargo_toml = ancestor.join("Cargo.toml");
            if let Ok(content) = std::fs::read_to_string(&cargo_toml)
                && (content.contains("[workspace]") || content.contains("[workspace."))
            {
                return ancestor.to_path_buf();
            }
        }
        panic!(
            "Failed to locate workspace root from CARGO_MANIFEST_DIR={}",
            manifest_dir.display()
        );
    })
    .as_path()
}

fn workspace_path(relative: &str) -> std::path::PathBuf {
    workspace_root().join(relative)
}

fn fixtures_config() -> tempfile::NamedTempFile {
    use std::io::Write;

    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(
        br#"severity = "Error"
target = "Generic"
exclude = [
  "node_modules/**",
  ".git/**",
  "target/**",
]

[rules]
"#,
    )
    .unwrap();
    file.flush().unwrap();

    file
}

// Fixture scans must opt out of the repository self-lint exclusions.
// Return the config file with the command so it lives through execution.
fn fixtures_agnix() -> (Command, tempfile::NamedTempFile) {
    let config = fixtures_config();
    let mut cmd = agnix();
    cmd.arg("--config").arg(config.path());
    (cmd, config)
}

#[test]
fn test_action_fixture_config_scans_fixtures_and_preserves_exit_status() {
    for (fixture, should_fail) in [
        ("tests/fixtures/invalid/skills/invalid-name", true),
        ("tests/fixtures/valid", false),
    ] {
        let output = agnix()
            .arg(fixture)
            .args(["--config", "tests/action.agnix.toml", "--format", "json"])
            .output()
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(
            json["files_checked"].as_u64().unwrap() > 0,
            "action smoke test must scan {fixture}, not inherit self-lint exclusions"
        );
        assert_eq!(output.status.code(), Some(if should_fail { 1 } else { 0 }));
        assert_eq!(json["summary"]["errors"].as_u64().unwrap() > 0, should_fail);
        if should_fail {
            assert!(
                json["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["rule"] == "AS-004" && d["level"] == "error")
            );
        }
    }
}

fn assert_fix_flags_rejected(format: &str, flag: &str) {
    let mut cmd = agnix();
    cmd.arg("tests/fixtures/valid")
        .arg("--format")
        .arg(format)
        .arg(flag)
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Fix flags are only supported with text output",
        ));
}

// Helper function to check JSON output contains rules from a specific family
fn check_json_rule_family(fixture: &str, prefixes: &[&str], family_name: &str) {
    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg(fixture)
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let diagnostics = json["diagnostics"].as_array().unwrap();

    let has_rule = diagnostics.iter().any(|d| {
        let rule = d["rule"].as_str().unwrap_or("");
        prefixes.iter().any(|p| rule.starts_with(p))
    });

    assert!(
        has_rule,
        "Expected at least one {} rule ({}) in diagnostics, got: {}",
        family_name,
        prefixes.join(" or "),
        stdout
    );
}

// Helper function to check SARIF output contains rules from a specific family
fn check_sarif_rule_family(fixture: &str, prefixes: &[&str], family_name: &str) {
    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg(fixture)
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();

    let has_rule = results.iter().any(|r| {
        let rule_id = r["ruleId"].as_str().unwrap_or("");
        prefixes.iter().any(|p| rule_id.starts_with(p))
    });

    assert!(
        has_rule,
        "SARIF results should include {} diagnostics ({})",
        family_name,
        prefixes.join(" or ")
    );
}

#[test]
fn test_format_sarif_produces_valid_json() {
    let mut cmd = agnix();
    let assert = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("sarif")
        .assert();

    assert
        .success()
        .stdout(predicate::str::contains("\"version\": \"2.1.0\""))
        .stdout(predicate::str::contains("\"$schema\""))
        .stdout(predicate::str::contains("\"runs\""));
}

#[test]
fn test_fix_flags_rejected_for_json_and_sarif() {
    let formats = ["json", "sarif"];
    let flags = ["--fix", "--dry-run", "--fix-safe", "--fix-unsafe"];

    for format in formats {
        for flag in flags {
            assert_fix_flags_rejected(format, flag);
        }
    }
}

#[test]
fn test_format_sarif_contains_tool_info() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    assert_eq!(json["runs"][0]["tool"]["driver"]["name"], "agnix");
    assert!(json["runs"][0]["tool"]["driver"]["rules"].is_array());
}

#[test]
fn test_format_sarif_contains_security_taxonomies() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let taxonomies = json["runs"][0]["taxonomies"].as_array().unwrap();
    assert!(taxonomies.iter().any(|taxonomy| taxonomy["name"] == "CWE"));
    assert!(
        taxonomies
            .iter()
            .any(|taxonomy| taxonomy["name"] == "OWASP Top 10")
    );

    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let mcp_018 = rules.iter().find(|rule| rule["id"] == "MCP-018").unwrap();
    assert_eq!(mcp_018["properties"]["cwe"][0], "CWE-798");
    assert_eq!(
        mcp_018["properties"]["vulnerabilityClass"],
        "hardcoded-secret"
    );
}

#[test]
fn test_format_sarif_has_all_rules() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();

    // Use threshold range to avoid brittleness when rules are added/removed,
    // while still catching major regressions (missing rules) or explosions.
    // The upper bound only guards against an accidental explosion (for
    // example rules registered twice); raise it when the rule set grows.
    assert!(
        rules.len() >= 70,
        "Expected at least 70 validation rules, found {} (possible rule registration bug)",
        rules.len()
    );
    assert!(
        rules.len() <= 1000,
        "Expected at most 1000 validation rules, found {} (unexpected rule explosion)",
        rules.len()
    );

    // Verify rule structure: each rule should have id and shortDescription
    for (i, rule) in rules.iter().enumerate() {
        assert!(
            rule["id"].is_string(),
            "Rule at index {} should have an 'id' field. Rule: {}",
            i,
            rule
        );
        assert!(
            rule["shortDescription"]["text"].is_string(),
            "Rule at index {} should have a 'shortDescription.text' field. Rule: {}",
            i,
            rule
        );
    }
}

#[test]
fn test_format_sarif_exit_code_on_success() {
    let mut cmd = agnix();
    cmd.arg("tests/fixtures/valid")
        .arg("--format")
        .arg("sarif")
        .assert()
        .success();
}

#[test]
fn test_format_text_is_default() {
    let mut cmd = agnix();
    cmd.arg("tests/fixtures/valid")
        .assert()
        .success()
        .stdout(predicate::str::contains("\"version\"").not());
}

#[test]
fn test_format_github_outputs_actions_annotations() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let skill_dir = temp_dir.path().join("skills").join("bad-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(skill_dir.join("SKILL.md"), "# Missing frontmatter\n").unwrap();

    let mut cmd = agnix();
    cmd.arg(temp_dir.path())
        .arg("--format")
        .arg("github")
        .assert()
        .failure()
        .stdout(predicate::str::contains("::error file="))
        .stdout(predicate::str::contains("title=AS-001"));
}

#[test]
fn test_explain_rule_text_and_json() {
    let mut cmd = agnix();
    cmd.arg("explain")
        .arg("MCP-018")
        .assert()
        .success()
        .stdout(predicate::str::contains("MCP-018"))
        .stdout(predicate::str::contains("Sources:"));

    let mut cmd = agnix();
    let output = cmd
        .arg("explain")
        .arg("MCP-018")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();
    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], "MCP-018");
}

#[test]
fn test_format_sarif_results_array_exists() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    assert!(
        json["runs"][0]["results"].is_array(),
        "SARIF output should have results array"
    );
}

#[test]
fn test_format_sarif_schema_url() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    assert!(
        json["$schema"]
            .as_str()
            .unwrap()
            .contains("sarif-schema-2.1.0"),
        "Schema URL should reference SARIF 2.1.0"
    );
}

#[test]
fn test_help_shows_format_option() {
    let mut cmd = agnix();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("--format"));
}

// JSON format tests

#[test]
fn test_format_json_produces_valid_json() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "JSON output should be valid JSON");

    let json = json.unwrap();
    assert!(json["version"].is_string());
    assert!(json["files_checked"].is_number());
    assert!(json["diagnostics"].is_array());
    assert!(json["summary"].is_object());
}

#[test]
fn test_format_json_version_matches_cargo() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    // Version must exactly match CARGO_PKG_VERSION (works for 0.x and 1.x+)
    let version = json["version"].as_str().unwrap();
    assert_eq!(
        version,
        env!("CARGO_PKG_VERSION"),
        "JSON version should match Cargo.toml version"
    );
}

#[test]
fn test_format_json_summary_counts() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let summary = &json["summary"];
    assert!(summary["errors"].is_number());
    assert!(summary["warnings"].is_number());
    assert!(summary["info"].is_number());

    // Valid fixtures should have no errors
    assert_eq!(summary["errors"].as_u64().unwrap(), 0);
}

#[test]
fn test_format_json_diagnostic_fields() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let diagnostics = json["diagnostics"].as_array().unwrap();
    if !diagnostics.is_empty() {
        let diag = &diagnostics[0];
        assert!(diag["level"].is_string());
        assert!(diag["rule"].is_string());
        assert!(diag["file"].is_string());
        assert!(diag["line"].is_number());
        assert!(diag["column"].is_number());
        assert!(diag["message"].is_string());
        // suggestion is optional, so just verify it's either null or string
        assert!(diag["suggestion"].is_null() || diag["suggestion"].is_string());
    }
}

#[test]
fn test_format_json_exit_code_on_error() {
    use std::fs;
    use std::io::Write;

    // Use tempfile for automatic cleanup even on panic
    let temp_dir = tempfile::tempdir().unwrap();

    let skills_dir = temp_dir.path().join("skills").join("bad-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    // Create a skill with invalid name (uppercase) to trigger error
    writeln!(
        file,
        "---\nname: Bad-Skill\ndescription: test\n---\nContent"
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let errors = json["summary"]["errors"].as_u64().unwrap();
    // Invalid skill name should produce an error
    assert!(
        errors > 0,
        "Invalid skill name should produce at least one error, got: {}",
        stdout
    );
    assert!(
        !output.status.success(),
        "Should exit with error code when errors present"
    );
}

#[test]
fn test_reference_chain_accepts_direct_markdown_section_links() {
    let temp = tempfile::tempdir().unwrap();
    let skill = temp.path().join("skills/direct-link");
    let refs = skill.join("references");
    std::fs::create_dir_all(&refs).unwrap();
    std::fs::write(refs.join("one.md"), "[Two](two.md#anchor)\n").unwrap();
    std::fs::write(refs.join("two.md"), "# Anchor\n[Three](three.md)\n").unwrap();
    std::fs::write(refs.join("three.md"), "# Three\n").unwrap();

    for (direct, missing) in [
        (
            "[Two](references/two.md#anchor)\n[Three](references/three.md)",
            None,
        ),
        (
            "[Two](references/two.md)\n[Three](references/three.md)",
            None,
        ),
        ("", Some((5, "references/two.md"))),
        (
            "[Two](references/two.md#anchor)\n[Two again](references/two.md#other)",
            Some((6, "references/three.md")),
        ),
    ] {
        std::fs::write(
            skill.join("SKILL.md"),
            format!("---\nname: direct-link\ndescription: Validate direct references.\n---\n[One](references/one.md)\n{direct}\n"),
        ).unwrap();
        let output = agnix()
            .arg(temp.path())
            .args(["--format", "json"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let warnings: Vec<_> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|diagnostic| diagnostic["rule"] == "AS-013")
            .collect();
        assert_eq!(
            warnings.len(),
            usize::from(missing.is_some()),
            "{direct}: {report}"
        );
        if let Some((line, document)) = missing {
            assert_eq!(warnings[0]["line"], line);
            assert!(warnings[0]["message"].as_str().unwrap().contains(document));
        }
    }
}

#[test]
fn test_format_json_strict_mode_with_warnings() {
    use std::fs;
    use std::io::Write;

    // Create a dedicated fixture that guarantees warnings but no errors
    let temp_dir = tempfile::tempdir().unwrap();

    let skills_dir = temp_dir.path().join("skills").join("test-skill-name");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    // Valid skill, but a reference chain (SKILL.md -> references/guide.md ->
    // references/deep.md) triggers AS-013 (warning). AS-013 used to count
    // directory levels; it now follows chains.
    writeln!(
        file,
        "---\nname: test-skill-name\ndescription: A test skill for validation\n---\nSee references/guide.md for details."
    )
    .unwrap();
    let references = skill_path.parent().unwrap().join("references");
    fs::create_dir_all(&references).unwrap();
    fs::write(references.join("guide.md"), "See references/deep.md.\n").unwrap();
    fs::write(references.join("deep.md"), "# Deep\n").unwrap();

    // Without --strict, warnings should not cause failure
    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let warnings = json["summary"]["warnings"].as_u64().unwrap();
    let errors = json["summary"]["errors"].as_u64().unwrap();

    assert_eq!(errors, 0, "Should have no errors");
    assert!(warnings > 0, "Should have at least one warning (AS-013)");
    assert!(
        output.status.success(),
        "Without --strict, warnings should not cause failure"
    );

    // With --strict, warnings should cause exit code 1
    let mut cmd_strict = agnix();
    let output_strict = cmd_strict
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .arg("--strict")
        .output()
        .unwrap();

    assert!(
        !output_strict.status.success(),
        "With --strict, warnings should cause exit code 1"
    );
}

#[test]
fn test_format_json_strict_mode_no_warnings() {
    // With --strict but no warnings or errors, should succeed
    // Use a path that produces clean output
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid/skills")
        .arg("--format")
        .arg("json")
        .arg("--strict")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let errors = json["summary"]["errors"].as_u64().unwrap();
    let warnings = json["summary"]["warnings"].as_u64().unwrap();

    // Unconditionally assert: valid/skills fixture must be clean
    assert_eq!(errors, 0, "valid/skills fixture should have no errors");
    assert_eq!(warnings, 0, "valid/skills fixture should have no warnings");
    assert!(
        output.status.success(),
        "With --strict and no issues, should succeed"
    );
}

#[test]
fn test_format_json_exit_code_on_success() {
    let mut cmd = agnix();
    cmd.arg("tests/fixtures/valid")
        .arg("--format")
        .arg("json")
        .assert()
        .success();
}

#[test]
fn test_help_shows_json_format() {
    let mut cmd = agnix();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("json"));
}

#[test]
fn test_format_json_files_checked_count() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    // files_checked should be a valid number
    let files_checked = json["files_checked"].as_u64();
    assert!(
        files_checked.is_some(),
        "files_checked should be a valid number"
    );
}

#[test]
fn test_format_json_forward_slashes_in_paths() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let diagnostics = json["diagnostics"].as_array().unwrap();
    for diag in diagnostics {
        let file = diag["file"].as_str().unwrap();
        assert!(
            !file.contains('\\'),
            "File paths should use forward slashes, got: {}",
            file
        );
    }
}

#[test]
fn test_cli_covers_hook_fixtures_via_cli_validation() {
    let config = fixtures_config();

    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/invalid/hooks/missing-command-field")
        .arg("--format")
        .arg("json")
        .arg("--config")
        .arg(config.path())
        .output()
        .unwrap();

    assert!(
        !output.status.success(),
        "Invalid hooks fixture should exit non-zero"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let diagnostics = json["diagnostics"].as_array().unwrap();
    let has_cchk006 = diagnostics.iter().any(|d| {
        d["rule"].as_str() == Some("CC-HK-006")
            && d["file"]
                .as_str()
                .map(|file| file.ends_with("missing-command-field/settings.json"))
                .unwrap_or(false)
    });
    assert!(
        has_cchk006,
        "Expected CC-HK-006 for missing-command-field settings.json, got: {}",
        stdout
    );
}

// ============================================================================
// JSON Output Rule Family Coverage Tests
// ============================================================================

#[test]
fn test_format_json_contains_skill_rules() {
    check_json_rule_family("tests/fixtures/invalid/skills", &["AS-", "CC-SK-"], "skill");
}

#[test]
fn test_format_json_contains_hook_rules() {
    check_json_rule_family("tests/fixtures/invalid/hooks", &["CC-HK-"], "hook");
}

#[test]
fn test_format_json_contains_agent_rules() {
    check_json_rule_family("tests/fixtures/invalid/agents", &["CC-AG-"], "agent");
}

#[test]
fn test_format_json_contains_mcp_rules() {
    check_json_rule_family("tests/fixtures/mcp", &["MCP-"], "MCP");
}

#[test]
fn test_format_json_contains_xml_rules() {
    check_json_rule_family("tests/fixtures/xml", &["XML-"], "XML");
}

#[test]
fn test_format_json_contains_plugin_rules() {
    check_json_rule_family("tests/fixtures/invalid/plugins", &["CC-PL-"], "plugin");
}

#[test]
fn test_format_json_contains_copilot_rules() {
    check_json_rule_family("tests/fixtures/copilot-invalid", &["COP-"], "Copilot");
}

#[test]
fn test_format_json_contains_agents_md_rules() {
    check_json_rule_family("tests/fixtures/agents_md", &["AGM-"], "AGENTS.md");
}

#[test]
fn test_format_json_contains_memory_rules() {
    use std::fs;
    use std::io::Write;

    // CC-MEM rules require specific content patterns to trigger
    // Create a fixture with emphasis on many lines (CC-MEM-017; the weak
    // wording rule CC-MEM-007 is retired)
    let temp_dir = tempfile::tempdir().unwrap();
    let claude_md = temp_dir.path().join("CLAUDE.md");
    let mut file = fs::File::create(&claude_md).unwrap();
    writeln!(
        file,
        "# Rules\n- IMPORTANT: a\n- MUST b\n- NEVER c\n- ALWAYS d\n- CRITICAL: e\n- IMPORTANT: f"
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let diagnostics = json["diagnostics"].as_array().unwrap();

    let has_memory_rule = diagnostics
        .iter()
        .any(|d| d["rule"].as_str().unwrap_or("").starts_with("CC-MEM-"));

    assert!(
        has_memory_rule,
        "Expected at least one memory rule (CC-MEM-*) in diagnostics, got: {}",
        stdout
    );
}

#[test]
fn test_format_json_contains_ref_rules() {
    check_json_rule_family("tests/fixtures/refs", &["REF-"], "reference");
}

#[test]
fn test_format_json_contains_cross_platform_rules() {
    check_json_rule_family("tests/fixtures/cross_platform", &["XP-"], "cross-platform");
}

#[test]
fn test_format_json_contains_amp_rules() {
    check_json_rule_family("tests/fixtures/amp-checks", &["AMP-"], "Amp");
}

#[test]
fn test_format_json_contains_amp_002_diagnostic() {
    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg("tests/fixtures/amp-checks")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let diagnostics = json["diagnostics"].as_array().unwrap();
    assert!(
        diagnostics
            .iter()
            .any(|d| d["rule"].as_str() == Some("AMP-002")),
        "Expected AMP-002 in JSON diagnostics, got: {}",
        stdout
    );
}

// ============================================================================
// SARIF Output Completeness Tests
// ============================================================================

#[test]
fn test_format_sarif_results_include_skill_diagnostics() {
    check_sarif_rule_family("tests/fixtures/invalid/skills", &["AS-", "CC-SK-"], "skill");
}

#[test]
fn test_format_sarif_results_include_hook_diagnostics() {
    check_sarif_rule_family("tests/fixtures/invalid/hooks", &["CC-HK-"], "hook");
}

#[test]
fn test_format_sarif_results_include_mcp_diagnostics() {
    check_sarif_rule_family("tests/fixtures/mcp", &["MCP-"], "MCP");
}

#[test]
fn test_format_sarif_results_include_amp_diagnostics() {
    check_sarif_rule_family("tests/fixtures/amp-checks", &["AMP-"], "Amp");
}

#[test]
fn test_format_sarif_results_include_amp_002_diagnostic() {
    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg("tests/fixtures/amp-checks")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();
    assert!(
        results
            .iter()
            .any(|r| r["ruleId"].as_str() == Some("AMP-002")),
        "Expected AMP-002 in SARIF results, got: {}",
        stdout
    );
}

#[test]
fn test_format_sarif_results_include_memory_diagnostics() {
    use std::fs;
    use std::io::Write;

    // CC-MEM rules require specific content patterns to trigger
    // Create a fixture with emphasis on many lines (CC-MEM-017; the weak
    // wording rule CC-MEM-007 is retired)
    let temp_dir = tempfile::tempdir().unwrap();
    let claude_md = temp_dir.path().join("CLAUDE.md");
    let mut file = fs::File::create(&claude_md).unwrap();
    writeln!(
        file,
        "# Rules\n- IMPORTANT: a\n- MUST b\n- NEVER c\n- ALWAYS d\n- CRITICAL: e\n- IMPORTANT: f"
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();

    let has_memory_result = results
        .iter()
        .any(|r| r["ruleId"].as_str().unwrap_or("").starts_with("CC-MEM-"));

    assert!(
        has_memory_result,
        "SARIF results should include memory diagnostics (CC-MEM-*)"
    );
}

#[test]
fn test_format_sarif_location_fields() {
    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg("tests/fixtures/invalid/skills")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();

    assert!(!results.is_empty(), "Should have at least one result");

    for result in results {
        let locations = result["locations"].as_array();
        assert!(
            locations.is_some(),
            "Each result should have locations array"
        );

        if let Some(locs) = locations {
            assert!(!locs.is_empty(), "Result should have at least one location");
            let physical = &locs[0]["physicalLocation"];
            assert!(
                physical["artifactLocation"]["uri"].is_string(),
                "Should have artifactLocation.uri"
            );
            assert!(
                physical["region"]["startLine"].is_number(),
                "Should have region.startLine"
            );
            assert!(
                physical["region"]["startColumn"].is_number(),
                "Should have region.startColumn"
            );
        }
    }
}

#[test]
fn test_format_sarif_rules_have_help_uri() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();

    for rule in rules {
        let help_uri = rule["helpUri"].as_str();
        assert!(
            help_uri.is_some(),
            "Rule {} should have helpUri",
            rule["id"]
        );
        assert!(
            help_uri
                .unwrap()
                .contains("agent-sh.github.io/agnix/docs/rules/generated/"),
            "helpUri should reference website rule docs"
        );
    }
}

#[test]
fn test_project_config_found_from_parent_directory() {
    // A target below a project's `.agnix.toml` uses that config even when agnix
    // runs from somewhere else.
    let tmp = tempfile::tempdir().unwrap();
    let project = tmp.path().join("project");
    let elsewhere = tmp.path().join("elsewhere");
    std::fs::create_dir_all(project.join(".git")).unwrap();
    std::fs::create_dir_all(project.join("docs/agents")).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(
        project.join(".agnix.toml"),
        "[rules]\ndisabled_rules = [\"XML-001\"]\n",
    )
    .unwrap();
    std::fs::write(project.join("docs/agents/CLAUDE.md"), "<unclosed>body\n").unwrap();

    let output = assert_cmd::Command::cargo_bin("agnix")
        .unwrap()
        .current_dir(&elsewhere)
        .arg(project.join("docs/agents"))
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let xml_001 = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["rule"] == "XML-001")
        .count();
    assert_eq!(xml_001, 0, "the project config disables XML-001: {json}");
}

#[test]
fn test_cwd_config_does_not_apply_to_unrelated_target() {
    // A project config in the working directory must not leak onto a target
    // outside it: its excludes used to hide every file of the other tree.
    let tmp = tempfile::tempdir().unwrap();
    let here = tmp.path().join("here");
    let elsewhere = tmp.path().join("elsewhere");
    std::fs::create_dir_all(here.join("sub")).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(here.join(".agnix.toml"), "exclude = [\"**\"]\n").unwrap();
    for dir in [&here.join("sub"), &elsewhere] {
        std::fs::write(dir.join("CLAUDE.md"), "<unclosed>body\n").unwrap();
    }

    let count = |target: &std::path::Path| {
        let output = assert_cmd::Command::cargo_bin("agnix")
            .unwrap()
            .current_dir(&here)
            .arg(target)
            .arg("--format")
            .arg("json")
            .output()
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["rule"] == "XML-001")
            .count()
    };

    assert_eq!(
        count(&elsewhere),
        1,
        "cwd config must not exclude another tree"
    );
    assert_eq!(
        count(std::path::Path::new("sub")),
        0,
        "cwd config still covers targets inside it"
    );
}

#[test]
fn test_sarif_artifact_uris_relative_to_git_root() {
    // Create a temp directory simulating a git repo with a subdirectory
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join(".git")).unwrap();

    // Create a nested project structure: repo_root/sub/CLAUDE.md
    let sub = tmp.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    // Write a file that triggers diagnostics (unclosed XML tag)
    std::fs::write(sub.join("CLAUDE.md"), "<unclosed>\nSome content\n").unwrap();

    // Run agnix from the subdirectory with SARIF output
    let mut cmd = assert_cmd::Command::cargo_bin("agnix").unwrap();
    let output = cmd
        .current_dir(&sub)
        .arg(".")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value =
        serde_json::from_str(&stdout).expect("SARIF should be valid JSON");
    let results = json["runs"][0]["results"].as_array().unwrap();

    assert!(
        !results.is_empty(),
        "Test requires diagnostics to verify URI format"
    );

    let uri = results[0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
        .as_str()
        .unwrap();
    // URI should include "sub/" prefix because it's relative to the git root,
    // not just "CLAUDE.md" which would be relative to CWD
    assert!(
        uri.starts_with("sub/"),
        "SARIF artifact URI should be relative to git root (expected 'sub/...'), got: {}",
        uri
    );
}

#[test]
fn test_json_format_uses_cwd_not_git_root() {
    // Verify JSON format still uses CWD for backwards compatibility
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join(".git")).unwrap();

    let sub = tmp.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    std::fs::write(sub.join("CLAUDE.md"), "<unclosed>\nSome content\n").unwrap();

    // Run from subdirectory with JSON format
    let mut cmd = assert_cmd::Command::cargo_bin("agnix").unwrap();
    let output = cmd
        .current_dir(&sub)
        .arg(".")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("JSON should be valid");
    let diagnostics = json["diagnostics"].as_array().unwrap();

    assert!(
        !diagnostics.is_empty(),
        "Test requires diagnostics to verify path format"
    );

    let file = diagnostics[0]["file"].as_str().unwrap();
    // JSON should NOT have "sub/" prefix - it uses CWD-relative paths
    assert!(
        !file.starts_with("sub/"),
        "JSON file path should be relative to CWD, not git root, got: {}",
        file
    );
}

// ============================================================================
// Text Output Formatting Tests
// ============================================================================

#[test]
fn test_format_text_shows_file_location() {
    let (mut cmd, _config) = fixtures_agnix();
    cmd.arg("tests/fixtures/invalid/skills/unknown-tool")
        .assert()
        .failure()
        .stdout(predicate::str::is_match(r"[^:]+:\d+:\d+").unwrap());
}

#[test]
fn test_format_text_shows_error_level() {
    let (mut cmd, _config) = fixtures_agnix();
    // Match diagnostic line format: file:line:col error: message
    cmd.arg("tests/fixtures/invalid/skills/unknown-tool")
        .assert()
        .failure()
        .stdout(predicate::str::is_match(r":\d+:\d+.*error").unwrap());
}

#[test]
fn test_format_text_shows_warning_level() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill-name");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    // Valid skill, but a reference chain (SKILL.md -> references/guide.md ->
    // references/deep.md) triggers AS-013 (warning). AS-013 used to count
    // directory levels; it now follows chains.
    writeln!(
        file,
        "---\nname: test-skill-name\ndescription: A test skill\n---\nSee references/guide.md for details."
    )
    .unwrap();
    let references = skill_path.parent().unwrap().join("references");
    fs::create_dir_all(&references).unwrap();
    fs::write(references.join("guide.md"), "See references/deep.md.\n").unwrap();
    fs::write(references.join("deep.md"), "# Deep\n").unwrap();

    let mut cmd = agnix();
    // Match diagnostic line format: file:line:col warning: message
    cmd.arg(temp_dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::is_match(r":\d+:\d+.*warning").unwrap());
}

#[test]
fn test_format_text_shows_summary() {
    let (mut cmd, _config) = fixtures_agnix();
    cmd.arg("tests/fixtures/invalid/skills")
        .assert()
        .failure()
        .stdout(predicate::str::contains("Found"));
}

#[test]
fn test_format_text_verbose_shows_rule() {
    // Use the broader invalid-skills fixture dir so a multi-segment rule code
    // (e.g. CC-SK-001) appears - the unknown-tool fixture's CC-SK-008 is now
    // scoped to Claude Code skills and no longer fires on a bare fixture path.
    let (mut cmd, _config) = fixtures_agnix();
    cmd.arg("tests/fixtures/invalid/skills")
        .arg("--verbose")
        .assert()
        .failure()
        .stdout(predicate::str::is_match(r"(AS|CC)-\w+-\d+").unwrap());
}

#[test]
fn test_format_text_verbose_shows_suggestion() {
    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg("tests/fixtures/invalid/skills/unknown-tool")
        .arg("--verbose")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Verbose mode should show additional help/suggestion info
    assert!(
        stdout.contains("help") || stdout.contains("suggestion") || stdout.contains("-->"),
        "Verbose output should contain help or suggestion info, got: {}",
        stdout
    );
}

// ============================================================================
// Fix and Dry-Run Tests
// ============================================================================

#[test]
fn test_dry_run_no_file_modification() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("bad-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let original_content = "---\nname: Bad-Skill\ndescription: test\n---\nContent";
    {
        let mut file = fs::File::create(&skill_path).unwrap();
        write!(file, "{}", original_content).unwrap();
    }

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--dry-run")
        .output()
        .unwrap();

    // Verify file was not modified
    let content_after = fs::read_to_string(&skill_path).unwrap();
    assert_eq!(
        content_after, original_content,
        "File should not be modified with --dry-run"
    );

    // Verify the flag was recognized (not just silently ignored)
    // CLI should still produce diagnostic output
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.is_empty() || !output.status.success(),
        "--dry-run flag should be recognized and produce output or error"
    );
}

#[test]
fn test_fix_exit_code_on_remaining_errors() {
    let (mut cmd, _config) = fixtures_agnix();
    // Invalid fixtures have errors that cannot be auto-fixed
    let output = cmd
        .arg("tests/fixtures/invalid/skills/unknown-tool")
        .arg("--fix-unsafe")
        .output()
        .unwrap();

    // Should still exit with error since errors remain
    assert!(
        !output.status.success(),
        "Should exit with error code when non-fixable errors remain"
    );

    // Verify the flag was recognized (produces diagnostic output, not clap error)
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stdout.is_empty() || stderr.is_empty(),
        "--fix flag should be recognized and run fix mode, got stderr: {}",
        stderr
    );
}

#[test]
fn test_fix_exit_code_when_all_issues_are_fixed() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir for test");
    let skills_dir = temp_dir.path().join("skills").join("test-skill-name");
    fs::create_dir_all(&skills_dir).expect("Failed to create skill dir for test");

    let skill_path = skills_dir.join("SKILL.md");
    {
        let mut file = fs::File::create(&skill_path).expect("Failed to create skill file for test");
        // Only AS-004 should fail here, and it is auto-fixable.
        write!(
            file,
            "---\nname: Test_Skill_Name\ndescription: Use when testing\n---\nContent"
        )
        .expect("Failed to write to skill file for test");
    }

    let mut cmd = agnix();
    let output = cmd
        .arg(
            temp_dir
                .path()
                .to_str()
                .expect("Temp path is not valid UTF-8"),
        )
        .arg("--fix-unsafe")
        .output()
        .expect("Failed to execute agnix command");

    assert!(
        output.status.success(),
        "Expected --fix-unsafe to exit 0 when all issues are fixed, stdout: {}, stderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let fixed_content = fs::read_to_string(&skill_path).expect("Failed to read fixed skill file");
    assert!(
        fixed_content.contains("name: test-skill-name"),
        "Expected AS-004 fix to be applied, got: {}",
        fixed_content
    );
}

#[test]
fn test_fix_safe_exit_code() {
    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg("tests/fixtures/invalid/skills/unknown-tool")
        .arg("--fix-safe")
        .output()
        .unwrap();

    // Should still exit with error since errors remain
    assert!(
        !output.status.success(),
        "Should exit with error code when errors remain after --fix-safe"
    );

    // Verify the flag was recognized (produces diagnostic output, not clap error)
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stdout.is_empty() || stderr.is_empty(),
        "--fix-safe flag should be recognized and run fix mode, got stderr: {}",
        stderr
    );
}

#[test]
fn test_fix_unsafe_flag_recognized() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/invalid/skills/unknown-tool")
        .arg("--fix-unsafe")
        .output()
        .unwrap();

    // This fixture still has remaining diagnostics, so non-zero is expected.
    // The key assertion is that clap does not reject the flag as unknown.
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("unexpected argument '--fix-unsafe'"),
        "--fix-unsafe should be accepted by the CLI, got stderr: {}",
        stderr
    );
}

#[test]
fn test_dry_run_combines_with_fix_safe() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/invalid/skills/unknown-tool")
        .arg("--dry-run")
        .arg("--fix-safe")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("cannot be used with"),
        "--dry-run should combine with --fix-safe, got stderr: {}",
        stderr
    );
}

#[test]
fn test_dry_run_combines_with_fix_unsafe() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/invalid/skills/unknown-tool")
        .arg("--dry-run")
        .arg("--fix-unsafe")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("cannot be used with"),
        "--dry-run should combine with --fix-unsafe, got stderr: {}",
        stderr
    );
}

#[test]
fn test_show_fixes_displays_fixes_without_verbose() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("show-fixes");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    writeln!(
        file,
        "---\nname: Invalid_Name\ndescription: use when testing\n---\nSome content"
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path())
        .arg("--show-fixes")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.to_lowercase().contains("fix:"),
        "--show-fixes should print inline fix descriptions, got:\n{}",
        stdout
    );
}

// ============================================================================
// Flag Combination Tests
// ============================================================================

#[test]
fn test_strict_with_sarif_format() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    // Valid skill, but a reference chain (SKILL.md -> references/guide.md ->
    // references/deep.md) triggers AS-013 (warning). AS-013 used to count
    // directory levels; it now follows chains.
    writeln!(
        file,
        "---\nname: test-skill\ndescription: A test skill\n---\nSee references/guide.md for details."
    )
    .unwrap();
    let references = skill_path.parent().unwrap().join("references");
    fs::create_dir_all(&references).unwrap();
    fs::write(references.join("guide.md"), "See references/deep.md.\n").unwrap();
    fs::write(references.join("deep.md"), "# Deep\n").unwrap();

    // With --strict, warnings should cause exit code 1
    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("sarif")
        .arg("--strict")
        .output()
        .unwrap();

    // Verify it's valid SARIF
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert!(json["runs"].is_array(), "Should produce valid SARIF");

    // Should fail due to warnings in strict mode
    assert!(
        !output.status.success(),
        "With --strict and warnings, should exit with error code"
    );
}

#[test]
fn test_verbose_with_json_ignored() {
    let mut cmd = agnix();
    let output = cmd
        .arg("tests/fixtures/valid")
        .arg("--verbose")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should still be valid JSON (verbose doesn't corrupt JSON output)
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(
        json.is_ok(),
        "--verbose should not corrupt JSON output, got: {}",
        stdout
    );
}

#[test]
fn test_target_cursor_disables_cc_rules() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("deploy-prod");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    // Over the 1024 baseline so AS-008 (a generic agentskills.io rule) fires as
    // the non-CC control - confirming generic AS-* rules still run for a
    // non-Claude target while CC-SK-* are suppressed.
    let long_desc = "a".repeat(1100);
    writeln!(
        file,
        "---\nname: deploy-prod\ndescription: {long_desc}\n---\nDeploy the application"
    )
    .unwrap();

    // With --target cursor, CC-* rules should be disabled
    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .arg("--target")
        .arg("cursor")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let diagnostics = json["diagnostics"].as_array().unwrap();

    // Should not have any CC-* rules for cursor target
    let has_cc_rule = diagnostics
        .iter()
        .any(|d| d["rule"].as_str().unwrap_or("").starts_with("CC-"));

    assert!(
        !has_cc_rule,
        "With --target cursor, CC-* rules should be disabled"
    );
}

#[test]
fn test_target_kiro_disables_cc_rules() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("deploy-prod");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    // Over the 1024 baseline so AS-008 (a generic agentskills.io rule) fires as
    // the non-CC control - confirming generic AS-* rules still run for a
    // non-Claude target while CC-SK-* are suppressed.
    let long_desc = "a".repeat(1100);
    writeln!(
        file,
        "---\nname: deploy-prod\ndescription: {long_desc}\n---\nDeploy the application"
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .arg("--target")
        .arg("kiro")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let diagnostics = json["diagnostics"].as_array().unwrap();

    let has_cc_rule = diagnostics
        .iter()
        .any(|d| d["rule"].as_str().unwrap_or("").starts_with("CC-"));
    let has_non_cc_rule = diagnostics
        .iter()
        .any(|d| !d["rule"].as_str().unwrap_or("").starts_with("CC-"));

    assert!(
        !has_cc_rule,
        "With --target kiro, CC-* rules should be disabled"
    );
    assert!(
        has_non_cc_rule,
        "With --target kiro, non-CC rules should still run"
    );
}

#[test]
fn test_validate_subcommand() {
    let mut cmd = agnix();
    cmd.arg("validate")
        .arg("tests/fixtures/valid")
        .assert()
        .success();
}

#[test]
fn test_dry_run_with_format_json_rejected() {
    assert_fix_flags_rejected("json", "--dry-run");
}

#[test]
fn test_fixtures_have_no_empty_placeholder_dirs() {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn check_dir(dir: &Path, empty_dirs: &mut Vec<PathBuf>) -> bool {
        let mut has_file = false;
        let entries = fs::read_dir(dir).unwrap_or_else(|e| {
            panic!("Failed to read fixture directory {}: {}", dir.display(), e)
        });

        for entry in entries {
            let entry = entry
                .unwrap_or_else(|e| panic!("Failed to read entry under {}: {}", dir.display(), e));
            let path = entry.path();
            if path.is_file() {
                has_file = true;
                continue;
            }
            if path.is_dir() && check_dir(&path, empty_dirs) {
                has_file = true;
            }
        }

        if !has_file {
            empty_dirs.push(dir.to_path_buf());
        }

        has_file
    }

    let root = workspace_path("tests/fixtures");
    assert!(
        root.is_dir(),
        "Expected fixtures directory at {}",
        root.display()
    );

    let mut empty_dirs = Vec::new();
    check_dir(&root, &mut empty_dirs);

    assert!(
        empty_dirs.is_empty(),
        "Empty fixture directories found:\n{}",
        empty_dirs
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// ===== Config Parse Error Tests =====

#[test]
fn test_invalid_config_fails_to_stderr() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join(".agnix.toml");

    // Create invalid TOML
    std::fs::write(&config_path, "this is [ invalid toml").unwrap();

    // Create a minimal valid directory to scan
    let skill_dir = temp_dir.path().join(".claude").join("skills");
    std::fs::create_dir_all(&skill_dir).unwrap();
    let skill_file = skill_dir.join("test.md");
    std::fs::write(&skill_file, "# Test\nSimple content").unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path())
        .arg("--config")
        .arg(&config_path)
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "Invalid config should fail instead of validating with defaults"
    );
    assert!(
        stderr.contains("Error:") && stderr.contains("Failed to parse config"),
        "Expected config parse error in stderr, got: {}",
        stderr
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("Validating:"),
        "Should not run validation with default config after parse failure"
    );
}

#[test]
fn test_valid_config_no_warning_in_stderr() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join(".agnix.toml");

    // Create valid config
    std::fs::write(
        &config_path,
        r#"
severity = "Warning"
target = "Generic"
exclude = []

[rules]
"#,
    )
    .unwrap();

    // Create a minimal valid directory to scan
    let skill_dir = temp_dir.path().join(".claude").join("skills");
    std::fs::create_dir_all(&skill_dir).unwrap();
    let skill_file = skill_dir.join("test.md");
    std::fs::write(&skill_file, "# Test\nSimple content").unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path())
        .arg("--config")
        .arg(&config_path)
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should NOT contain any config warning
    assert!(
        !stderr.contains("Failed to parse config"),
        "Valid config should not produce warning, stderr: {}",
        stderr
    );
}

#[test]
fn test_unknown_config_key_fails_without_defaults() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join(".agnix.toml");

    std::fs::write(
        &config_path,
        r#"
severity = "Warning"
experimental_feature = true
"#,
    )
    .unwrap();

    let skill_dir = temp_dir.path().join(".claude").join("skills");
    std::fs::create_dir_all(&skill_dir).unwrap();
    let skill_file = skill_dir.join("test.md");
    std::fs::write(&skill_file, "# Test\nSimple content").unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path())
        .arg("--config")
        .arg(&config_path)
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "Unknown config keys should fail instead of falling back to defaults"
    );
    assert!(
        stderr.contains("unknown field") && stderr.contains("experimental_feature"),
        "Expected unknown-field error in stderr, got: {}",
        stderr
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("Validating:"),
        "Should not validate with defaults after unknown config key"
    );
}

#[test]
fn test_config_error_with_json_output_goes_to_stderr() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join(".agnix.toml");

    std::fs::write(&config_path, "invalid [[ toml").unwrap();

    let skill_dir = temp_dir.path().join(".claude").join("skills");
    std::fs::create_dir_all(&skill_dir).unwrap();
    let skill_file = skill_dir.join("test.md");
    std::fs::write(&skill_file, "# Test\nSimple content").unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path())
        .arg("--config")
        .arg(&config_path)
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "Invalid config should fail for JSON output too"
    );
    assert!(
        stderr.contains("Error:") && stderr.contains("Failed to parse config"),
        "Config parse error should be in stderr for JSON output, got: {}",
        stderr
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.trim().is_empty(),
        "JSON stdout should stay empty on config parse failure, got: {}",
        stdout
    );
}

// ============================================================================
// Target Argument Validation Tests (Issue #129)
// ============================================================================

#[test]
fn test_target_selects_one_tool_like_tools_list() {
    // `--target cursor` used to disable only CC-* rules and still ran Codex
    // rules. It now selects Cursor alone, like `tools = ["cursor"]`, and does
    // not warn about the deprecated `target` config field.
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(
        tmp.path().join("AGENTS.md"),
        "# Project\n\nSee `docs/missing-guide.md` for setup.\n",
    )
    .unwrap();

    let run = |target: &str, format: &str| {
        assert_cmd::Command::cargo_bin("agnix")
            .unwrap()
            .current_dir(tmp.path())
            .args([".", "--target", target, "--format", format])
            .output()
            .unwrap()
    };
    let rules = |target: &str| {
        let json: serde_json::Value = serde_json::from_slice(&run(target, "json").stdout).unwrap();
        json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["rule"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };

    assert!(rules("codex").iter().any(|r| r == "CDX-AG-005"));
    assert!(
        !rules("cursor").iter().any(|r| r.starts_with("CDX-")),
        "Codex rules must not run for --target cursor"
    );
    let stderr = String::from_utf8_lossy(&run("cursor", "text").stderr).to_string();
    assert!(
        !stderr.contains("deprecated"),
        "--target is a CLI flag, not the deprecated config field: {stderr}"
    );
}

#[test]
fn test_invalid_target_rejected() {
    let mut cmd = agnix();
    cmd.arg("tests/fixtures/valid")
        .arg("--target")
        .arg("invalid-target")
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid value"));
}

#[test]
fn test_typo_target_rejected() {
    let mut cmd = agnix();
    // Underscore instead of hyphen should be rejected
    cmd.arg("tests/fixtures/valid")
        .arg("--target")
        .arg("claude_code")
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid value"));
}

#[test]
fn test_case_sensitive_target_rejected() {
    let mut cmd = agnix();
    // PascalCase should be rejected (CLI uses kebab-case)
    cmd.arg("tests/fixtures/valid")
        .arg("--target")
        .arg("ClaudeCode")
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid value"));
}

#[test]
fn test_valid_targets_accepted() {
    for target in ["generic", "claude-code", "cursor", "codex", "kiro"] {
        let mut cmd = agnix();
        cmd.arg("tests/fixtures/valid")
            .arg("--target")
            .arg(target)
            .assert()
            .success();
    }
}

#[test]
fn test_help_shows_target_possible_values() {
    let mut cmd = agnix();
    let output = cmd.arg("--help").output().unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Help should list exact possible values for --target
    assert!(
        stdout.contains("[possible values: pi, antigravity, grok-code, omp, generic, claude-code, cursor, codex, kiro]"),
        "Help should show exact possible target values, got: {}",
        stdout
    );
}

// ============================================================================
// JSON Output files_checked Accuracy Tests (Issue #127)
// ============================================================================

#[test]
fn test_target_omp_enables_omp_rules() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let omp_dir = temp_dir.path().join(".omp");
    fs::create_dir_all(&omp_dir).unwrap();
    fs::write(omp_dir.join("config.yml"), "notASetting: 1\n").unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .arg("--target")
        .arg("omp")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let diagnostics = json["diagnostics"].as_array().unwrap();
    assert!(
        diagnostics
            .iter()
            .any(|d| d["rule"].as_str() == Some("OMP-CFG-002")),
        "--target omp should run OMP rules, got: {stdout}"
    );
}

#[test]
fn test_format_json_files_checked_counts_all_validated_files() {
    use std::fs;

    // Create a directory with valid files that produce no diagnostics
    let temp_dir = tempfile::tempdir().unwrap();

    // Create valid SKILL.md files (no diagnostics expected)
    let skill_dir1 = temp_dir.path().join("skills").join("code-review");
    fs::create_dir_all(&skill_dir1).unwrap();
    fs::write(
        skill_dir1.join("SKILL.md"),
        "---\nname: code-review\ndescription: Use when reviewing code\n---\nBody",
    )
    .unwrap();

    let skill_dir2 = temp_dir.path().join("skills").join("test-runner");
    fs::create_dir_all(&skill_dir2).unwrap();
    fs::write(
        skill_dir2.join("SKILL.md"),
        "---\nname: test-runner\ndescription: Use when running tests\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "agnix exited with non-zero status: {:?}",
        output.status
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let files_checked = json["files_checked"].as_u64().unwrap();

    // files_checked should be exactly 2 (the two SKILL.md files we created)
    assert_eq!(
        files_checked, 2,
        "Expected 2 files checked, found {}",
        files_checked
    );
}

#[test]
fn test_format_json_files_checked_excludes_unknown_types() {
    use std::fs;

    // Create a directory with mixed file types
    let temp_dir = tempfile::tempdir().unwrap();

    // Create files of unknown type (should NOT be counted)
    fs::write(temp_dir.path().join("main.rs"), "fn main() {}").unwrap();
    fs::write(temp_dir.path().join("index.ts"), "console.log('hello')").unwrap();

    // Create one recognized file (should be counted)
    let skill_dir = temp_dir.path().join("code-review");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: code-review\ndescription: Use when reviewing code\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "agnix exited with non-zero status: {:?}",
        output.status
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    let files_checked = json["files_checked"].as_u64().unwrap();

    // Only the SKILL.md file should be counted
    assert_eq!(
        files_checked, 1,
        "files_checked should only count recognized file types (SKILL.md), got {}",
        files_checked
    );
}

#[test]
fn test_init_creates_config_file_with_plain_text_output() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join(".agnix.toml");

    let mut cmd = agnix();
    let output = cmd
        .arg("init")
        .arg(config_path.to_str().unwrap())
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify output contains "Created:" (plain text, no emoji)
    assert!(
        stdout.contains("Created:"),
        "Init output should contain 'Created:', got: {}",
        stdout
    );

    // Verify output does NOT contain checkmark emoji
    assert!(
        !stdout.contains('\u{2713}') && !stdout.contains('\u{2714}'),
        "Init output should not contain checkmark emoji, got: {}",
        stdout
    );

    // Verify the config file was created
    assert!(
        config_path.exists(),
        "Config file should be created at {}",
        config_path.display()
    );

    // Verify the config file contains valid TOML
    let content = std::fs::read_to_string(&config_path).unwrap();
    let parsed: Result<toml::Value, _> = toml::from_str(&content);
    assert!(
        parsed.is_ok(),
        "Created config should be valid TOML, got: {}",
        content
    );

    // Verify exit code is success
    assert!(output.status.success(), "Init command should succeed");
}

/// `agnix init` in a project that already has a config must not replace it:
/// the user's excludes, disabled rules and comments exist nowhere else.
#[test]
fn test_init_keeps_an_existing_config_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config_path = temp_dir.path().join(".agnix.toml");
    let existing = "\
# Vendored agents are not ours to lint
exclude = [\"vendor/**\"]

[rules]
disabled_rules = [\"PE-003\"] # quoted examples
";
    std::fs::write(&config_path, existing).unwrap();

    let output = agnix()
        .current_dir(temp_dir.path())
        .arg("init")
        .output()
        .unwrap();

    assert_eq!(
        std::fs::read_to_string(&config_path).unwrap(),
        existing,
        "init must leave an existing config as it was, stdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains("Created:"),
        "nothing was created"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(".agnix.toml already exists") && stderr.contains("--force"),
        "init must say why it stopped and how to go on, got: {stderr}"
    );

    agnix()
        .current_dir(temp_dir.path())
        .args(["init", "--force"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Created: .agnix.toml"));
    let replaced = std::fs::read_to_string(&config_path).unwrap();
    assert!(!replaced.contains("vendor/**"), "got: {replaced}");
}

// ============================================================================
// Auto-Fix Tests for AS-004 (Issue #15)
// ============================================================================

#[test]
fn test_fix_unsafe_as_004_converts_name_to_kebab_case() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    {
        let mut file = fs::File::create(&skill_path).unwrap();
        // Invalid name with underscores
        write!(
            file,
            "---\nname: Test_Skill_Name\ndescription: Use when testing\n---\nBody"
        )
        .unwrap();
    }

    // Run with --fix-unsafe because this structural AS-004 rewrite is not safe-only.
    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--fix-unsafe")
        .output()
        .unwrap();

    // Read the fixed file
    let fixed_content = fs::read_to_string(&skill_path).unwrap();

    // Should convert Test_Skill_Name to test-skill-name
    assert!(
        fixed_content.contains("name: test-skill-name"),
        "AS-004 fix should convert name to kebab-case, got: {}",
        fixed_content
    );

    // Output should indicate fixes applied
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Fixed") || stdout.contains("fix"),
        "Output should mention fix applied"
    );
}

#[test]
fn test_fix_skips_unsafe_as_004_by_default() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    {
        let mut file = fs::File::create(&skill_path).unwrap();
        write!(
            file,
            "---\nname: Test_Skill_Name\ndescription: Use when testing\n---\nBody"
        )
        .unwrap();
    }

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--fix")
        .output()
        .unwrap();

    assert!(
        !output.status.success(),
        "bare --fix should leave unsafe AS-004 diagnostics as errors"
    );
    let fixed_content = fs::read_to_string(&skill_path).unwrap();
    assert!(
        fixed_content.contains("name: Test_Skill_Name"),
        "bare --fix should not apply unsafe AS-004 rewrite, got: {}",
        fixed_content
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Applying fixes (safe only)"),
        "bare --fix should report safe-only mode, got: {}",
        stdout
    );
}

#[test]
fn test_fix_safe_applies_case_only_as_004() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    {
        let mut file = fs::File::create(&skill_path).unwrap();
        // Name only needs lowercase (case-only change = safe)
        write!(
            file,
            "---\nname: TestSkill\ndescription: Use when testing\n---\nBody"
        )
        .unwrap();
    }

    // Run with --fix-safe
    let mut cmd = agnix();
    cmd.arg(temp_dir.path().to_str().unwrap())
        .arg("--fix-safe")
        .output()
        .unwrap();

    // Read the fixed file
    let fixed_content = fs::read_to_string(&skill_path).unwrap();

    // Case-only fix IS safe, so it should be applied
    assert!(
        fixed_content.contains("name: testskill"),
        "--fix-safe should apply case-only AS-004 fix, got: {}",
        fixed_content
    );
}

#[test]
fn test_dry_run_shows_as_004_fix_without_applying() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let original_content = "---\nname: Test_Skill\ndescription: Use when testing\n---\nBody";
    {
        let mut file = fs::File::create(&skill_path).unwrap();
        write!(file, "{}", original_content).unwrap();
    }

    // Run with --dry-run
    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--dry-run")
        .output()
        .unwrap();

    // File should NOT be modified
    let content_after = fs::read_to_string(&skill_path).unwrap();
    assert_eq!(
        content_after, original_content,
        "--dry-run should not modify files"
    );

    // Output should show what would be fixed
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Would fix") || stdout.contains("dry-run") || stdout.contains("test-skill"),
        "--dry-run should show what would be fixed"
    );
}

#[test]
fn test_fix_safe_skips_structural_as_004() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let original_content = "---\nname: test_skill_name\ndescription: Use when testing\n---\nBody";
    {
        let mut file = fs::File::create(&skill_path).unwrap();
        // Name with underscores = structural change (not just case)
        write!(file, "{}", original_content).unwrap();
    }

    // Run with --fix-safe
    let mut cmd = agnix();
    cmd.arg(temp_dir.path().to_str().unwrap())
        .arg("--fix-safe")
        .output()
        .unwrap();

    // Read the file
    let content_after = fs::read_to_string(&skill_path).unwrap();

    // Structural AS-004 fix is NOT safe, should NOT be applied
    assert_eq!(
        content_after,
        format!("{original_content}\n"),
        "--fix-safe should append the missing newline without applying structural AS-004"
    );
}

// ============================================================================
// Telemetry Command Tests (Issue #209)
// ============================================================================

#[test]
fn test_telemetry_status_shows_disabled_by_default() {
    let mut cmd = agnix();
    let output = cmd.arg("telemetry").arg("status").output().unwrap();

    assert!(output.status.success(), "telemetry status should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should show telemetry is disabled
    assert!(
        stdout.contains("disabled"),
        "Telemetry should be disabled by default, got: {}",
        stdout
    );

    // Should show privacy guarantees
    assert!(
        stdout.contains("Privacy Guarantees"),
        "Should display privacy guarantees, got: {}",
        stdout
    );
}

#[test]
fn test_telemetry_status_default_action() {
    // "agnix telemetry" without action should default to status
    let mut cmd = agnix();
    let output = cmd.arg("telemetry").output().unwrap();

    assert!(
        output.status.success(),
        "telemetry without action should succeed"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Telemetry Status"),
        "Should show status by default, got: {}",
        stdout
    );
}

#[test]
fn test_telemetry_help_shows_actions() {
    let mut cmd = agnix();
    let output = cmd.arg("telemetry").arg("--help").output().unwrap();

    assert!(output.status.success(), "telemetry --help should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should list the available actions
    assert!(
        stdout.contains("status") && stdout.contains("enable") && stdout.contains("disable"),
        "Help should show status/enable/disable actions, got: {}",
        stdout
    );
}

#[test]
fn test_telemetry_enable_disable_roundtrip() {
    use std::env;

    // Use a temp config directory to avoid affecting real config
    let temp_dir = tempfile::tempdir().unwrap();
    let config_dir = temp_dir.path().join("agnix");
    std::fs::create_dir_all(&config_dir).unwrap();

    // Skip this test in CI - it would try to write to the real config dir
    // and we can't easily override dirs::config_dir()
    if env::var("CI").is_ok() || env::var("GITHUB_ACTIONS").is_ok() {
        eprintln!("Skipping telemetry roundtrip test in CI");
        return;
    }

    // Test enable
    let mut cmd = agnix();
    let output = cmd.arg("telemetry").arg("enable").output().unwrap();

    assert!(output.status.success(), "telemetry enable should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should indicate success or already enabled
    assert!(
        stdout.contains("enabled") || stdout.contains("already"),
        "Should confirm enable, got: {}",
        stdout
    );

    // Test disable
    let mut cmd = agnix();
    let output = cmd.arg("telemetry").arg("disable").output().unwrap();

    assert!(output.status.success(), "telemetry disable should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("disabled") || stdout.contains("already"),
        "Should confirm disable, got: {}",
        stdout
    );
}

#[test]
fn test_telemetry_invalid_action_rejected() {
    let mut cmd = agnix();
    cmd.arg("telemetry")
        .arg("invalid-action")
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid value"));
}

// ============================================================================
// Schema Command Integration Tests (Issue #206)
// ============================================================================

#[test]
fn test_schema_command_stdout() {
    // agnix schema outputs valid JSON to stdout
    let mut cmd = agnix();
    cmd.arg("schema")
        .assert()
        .success()
        .stdout(predicate::str::contains("\"$schema\""))
        .stdout(predicate::str::contains("LintConfig"));
}

#[test]
fn test_schema_command_output_file() {
    // agnix schema --output file.json writes to file
    let temp_dir = tempfile::tempdir().unwrap();
    let output_path = temp_dir.path().join("schema.json");

    let mut cmd = agnix();
    cmd.arg("schema")
        .arg("--output")
        .arg(&output_path)
        .assert()
        .success();

    // Verify file was created and contains valid JSON
    let content = std::fs::read_to_string(&output_path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();

    // Verify it's a valid JSON Schema
    assert!(
        json["$schema"].is_string(),
        "Schema output should have $schema field"
    );
    assert!(
        json["title"].is_string() || json["definitions"].is_object(),
        "Schema output should have title or definitions"
    );
}

#[test]
fn test_schema_command_help_shows_output_option() {
    let mut cmd = agnix();
    cmd.arg("schema")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("--output"));
}

// ---- --fix mode tests (Issue #716) ----
//
// Pete wanted a pre-commit-friendly regeneration flow where the schema file
// is only overwritten when it's actually stale. These tests lock in the
// three behaviors: create-missing, update-on-drift, silent-on-clean, plus
// the default-path + nested-path coverage.

#[test]
fn test_schema_fix_creates_default_path_when_missing() {
    let temp_dir = tempfile::tempdir().unwrap();

    let mut cmd = agnix();
    cmd.current_dir(temp_dir.path())
        .arg("schema")
        .arg("--fix")
        .assert()
        .success();

    let default = temp_dir.path().join("schemas/agnix.json");
    assert!(
        default.exists(),
        "--fix should create default schemas/agnix.json"
    );
    let content = std::fs::read_to_string(&default).unwrap();
    assert!(
        content.ends_with('\n'),
        "file should end with trailing newline"
    );
    let _: serde_json::Value = serde_json::from_str(&content).unwrap();
}

#[test]
fn test_schema_fix_silent_when_already_in_sync() {
    let temp_dir = tempfile::tempdir().unwrap();

    // First run creates the file.
    agnix()
        .current_dir(temp_dir.path())
        .arg("schema")
        .arg("--fix")
        .assert()
        .success();

    // Second run should be silent on stdout (pre-commit contract: quiet on
    // clean, loud on writes).
    let output = agnix()
        .current_dir(temp_dir.path())
        .arg("schema")
        .arg("--fix")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        output.stdout.is_empty(),
        "no-op --fix must be silent on stdout, got: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn test_schema_fix_updates_when_content_differs() {
    let temp_dir = tempfile::tempdir().unwrap();
    let target = temp_dir.path().join("schemas/agnix.json");

    // Pre-seed with wrong content so --fix sees drift.
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, "this is stale\n").unwrap();

    agnix()
        .current_dir(temp_dir.path())
        .arg("schema")
        .arg("--fix")
        .assert()
        .success()
        .stdout(predicate::str::contains("schemas/agnix.json"));

    // Verify the post-fix file parses as JSON and shape-checks as a JSON
    // Schema (not the stale `this is stale` text). Substring-only checks
    // could false-positive on partially-valid output; parse first.
    let content = std::fs::read_to_string(&target).unwrap();
    let parsed: serde_json::Value =
        serde_json::from_str(&content).expect("post-fix file must be valid JSON, not stale text");
    assert!(
        parsed["$schema"].is_string(),
        "post-fix file should have a $schema string, got: {}",
        &content[..content.len().min(200)]
    );
}

#[test]
fn test_schema_fix_custom_output_path_creates_parent_dirs() {
    let temp_dir = tempfile::tempdir().unwrap();
    let target = temp_dir.path().join("nested/deep/schema.json");

    agnix()
        .current_dir(temp_dir.path())
        .arg("schema")
        .arg("--output")
        .arg(&target)
        .arg("--fix")
        .assert()
        .success();

    assert!(target.exists());
}

#[test]
fn test_schema_fix_help_shows_fix_flag() {
    agnix()
        .arg("schema")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("--fix"));
}

// ============================================================================
// Config Validation Warning Display Integration Tests (Issue #206)
// ============================================================================

#[test]
fn test_invalid_rule_displays_semantic_warning() {
    // Use tests/fixtures/config_validation/invalid_rules.toml
    let mut cmd = agnix();
    cmd.arg("--config")
        .arg("tests/fixtures/config_validation/invalid_rules.toml")
        .arg("tests/fixtures/valid")
        .assert()
        .success()
        .stderr(predicate::str::contains("Config warning"))
        .stderr(predicate::str::contains("INVALID-001"));
}

#[test]
fn test_deprecated_field_displays_warning() {
    // Use tests/fixtures/config_validation/deprecated_fields.toml
    let mut cmd = agnix();
    cmd.arg("--config")
        .arg("tests/fixtures/config_validation/deprecated_fields.toml")
        .arg("tests/fixtures/valid")
        .assert()
        .success()
        .stderr(predicate::str::contains("mcp_protocol_version"))
        .stderr(predicate::str::contains("deprecated"));
}

#[test]
fn test_invalid_tools_displays_warning() {
    // Use tests/fixtures/config_validation/invalid_tools.toml
    let mut cmd = agnix();
    cmd.arg("--config")
        .arg("tests/fixtures/config_validation/invalid_tools.toml")
        .arg("tests/fixtures/valid")
        .assert()
        .success()
        .stderr(predicate::str::contains("Config warning"))
        .stderr(predicate::str::contains("unknown-tool"));
}

#[test]
fn test_valid_config_no_semantic_warnings() {
    // Use tests/fixtures/config_validation/valid_config.toml
    let mut cmd = agnix();
    let output = cmd
        .arg("--config")
        .arg("tests/fixtures/config_validation/valid_config.toml")
        .arg("tests/fixtures/valid")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Valid config should NOT produce "Config warning:" messages
    assert!(
        !stderr.contains("Config warning:"),
        "Valid config should not produce semantic warnings, stderr: {}",
        stderr
    );
}

// A misspelled tool or rule switches checks off, so a CI job that reads one of
// the machine formats must hear about it too.
#[test]
fn test_config_semantic_warnings_are_in_the_json_report() {
    let output = agnix()
        .arg("--locale")
        .arg("es")
        .arg("--config")
        .arg("tests/fixtures/config_validation/invalid_rules.toml")
        .arg("tests/fixtures/valid")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(
        json.is_ok(),
        "JSON output should be valid even with config that has semantic issues, got: {stdout}"
    );
    let warnings = json.unwrap()["config_warnings"].clone();
    assert_eq!(warnings[0]["field"], "rules.disabled_rules", "{warnings}");
    let message = warnings[0]["message"].as_str().unwrap();
    // The report is in English in every locale.
    assert!(
        message.starts_with("Unknown rule ID pattern 'INVALID-001'"),
        "{message}"
    );

    // Released versions of the GitHub Action read the report from stdout and
    // stderr together, with whatever agnix version is the latest. One line on
    // stderr makes them count 0 errors.
    assert_eq!(stderr, "", "a JSON run must keep stderr quiet");
}

#[test]
fn test_config_semantic_warnings_go_to_stderr_with_sarif_and_github_output() {
    for format in ["sarif", "github"] {
        let output = agnix()
            .arg("--config")
            .arg("tests/fixtures/config_validation/invalid_rules.toml")
            .arg("tests/fixtures/valid")
            .arg("--format")
            .arg(format)
            .output()
            .unwrap();

        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);

        assert!(
            stderr.contains("Config warning") && stderr.contains("INVALID-001"),
            "{format} output must warn on stderr, got: {stderr}"
        );
        assert!(
            !stdout.contains("Config warning") && !stdout.contains("INVALID-001"),
            "{format} output must keep the warning out of stdout, got: {stdout}"
        );
    }
}

// ============================================================================
// i18n / Locale CLI Integration Tests (Issue #207)
// ============================================================================

#[test]
fn test_locale_flag_switches_output_to_spanish() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--locale")
        .arg("es")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Spanish locale should produce "Validando:" instead of "Validating:"
    assert!(
        stdout.contains("Validando:"),
        "--locale es should produce Spanish output ('Validando:'), got: {}",
        stdout
    );
    assert!(
        !stdout.contains("Validating:"),
        "--locale es should NOT produce English 'Validating:', got: {}",
        stdout
    );
}

#[test]
fn native_diagnostics_follow_the_selected_locale_including_shared_helpers() {
    let temp = tempfile::tempdir().unwrap();
    let cases = [
        (
            ".pi/settings.json",
            r#"{"defaultThinkingLevel":"invalid"}"#,
            "pi",
            "PI-CFG-002",
            [
                "Configuration field",
                "El campo de configuración",
                "配置字段",
            ],
        ),
        (
            ".pi/models.json",
            "{",
            "pi",
            "PI-CFG-001",
            [
                "Invalid configuration JSON",
                "JSON de configuración no válido",
                "配置 JSON 无效",
            ],
        ),
        (
            ".agents/hooks.json",
            r#"{"review":{"UnknownEvent":[]}}"#,
            "antigravity",
            "AGY-HK-002",
            [
                "Unrecognized Antigravity",
                "Evento de ciclo de vida de Antigravity",
                "无法识别 Antigravity",
            ],
        ),
        (
            ".agents/agents/review.md",
            "Missing frontmatter.",
            "antigravity",
            "AGY-AG-001",
            [
                "Antigravity customization",
                "La personalización de Antigravity",
                "Antigravity 自定义配置",
            ],
        ),
        (
            ".agents/rules/review.md",
            "Missing frontmatter.",
            "antigravity",
            "AGY-RL-001",
            [
                "Antigravity customization",
                "La personalización de Antigravity",
                "Antigravity 自定义配置",
            ],
        ),
        (
            ".gemini/antigravity-cli/settings.json",
            r#"{"agentMode":"invalid"}"#,
            "antigravity",
            "AGY-CFG-002",
            [
                "Antigravity setting violates",
                "La opción de Antigravity",
                "Antigravity 设置不符合",
            ],
        ),
        (
            ".grok/config.toml",
            "[mcp_servers.bad]\ncommand=''\n",
            "grok-code",
            "GRK-MCP-001",
            [
                "Grok MCP server needs",
                "El servidor MCP de Grok requiere",
                "Grok MCP 服务器需要",
            ],
        ),
        (
            ".grok/plugins/review/plugin.json",
            r#"{"name":42}"#,
            "grok-code",
            "GRK-PL-001",
            ["Grok field violates", "El campo de Grok", "Grok 字段不符合"],
        ),
    ];
    for (name, content, tool, rule, messages) in cases {
        let path = temp.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
        for (locale, expected) in ["en", "es", "zh-CN"].into_iter().zip(messages) {
            let output = agnix()
                .arg(&path)
                .args(["--target", tool, "--locale", locale, "--format", "text"])
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                stdout.contains(expected),
                "{tool} {locale} {rule} {name}: {stdout}"
            );
            assert!(
                !stdout.contains("%{") && !stdout.contains("rules."),
                "{stdout}"
            );
        }
    }
}

fn check_release_locales(path: &str, input: &str, pins: &str, expected: [&str; 3]) {
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join(".agnix.toml");
    std::fs::write(&config, format!("[tool_versions]\n{pins}\n")).unwrap();
    let path = temp.path().join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, input).unwrap();
    for (locale, message) in ["en", "es", "zh-CN"].into_iter().zip(expected) {
        let output = agnix()
            .arg(&path)
            .arg("--config")
            .arg(&config)
            .args(["--locale", locale, "--format", "text", "--verbose"])
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        for fragment in message.split('|') {
            assert!(
                stdout.contains(fragment),
                "{locale}: expected {fragment}: {stdout}"
            );
        }
    }
}

#[test]
fn release_locale_grok_minimal() {
    check_release_locales(
        ".grok/sandbox.toml",
        "[profiles.tiny]\nextends = 'minimal'\n",
        "grok_code = '1.0.81'",
        [
            "requires Grok 1.0.82",
            "requiere Grok 1.0.82",
            "需要 Grok 1.0.82",
        ],
    );
}

#[test]
fn release_locale_opencode_automations() {
    let input = r#"{"automations":"yes"}"#;
    check_release_locales(
        "opencode.json",
        input,
        "opencode = '2.3'",
        [
            "requires OpenCode|Remove 'automations'",
            "requiere OpenCode|Elimina 'automations'",
            "需要 OpenCode|移除 'automations'",
        ],
    );
    check_release_locales(
        "opencode.json",
        input,
        "opencode = '2.4'",
        [
            "must be a boolean|Set 'automations'",
            "debe ser un booleano|Establece 'automations'",
            "必须是布尔值|将 'automations' 设置为",
        ],
    );
}

#[test]
fn release_locale_cursor_clone() {
    for (clone, messages) in [
        (
            r#"{"depth":0}"#,
            [
                "clone/depth violates|minimum",
                "clone/depth no cumple|minimum",
                "clone/depth 不符合|minimum",
            ],
        ),
        (
            r#"{"tags":true,"extraArgs":["--no-tags"]}"#,
            [
                "'tags' is specified",
                "'tags' se ha especificado",
                "重复指定了 clone 设置 'tags'",
            ],
        ),
        (
            r#"{"depth":1,"bundleUri":true}"#,
            [
                "'depth' and 'bundleUri' cannot",
                "'depth' y 'bundleUri' no se pueden",
                "'depth' 和 'bundleUri' 不能",
            ],
        ),
        (
            r#"{"shallowSince":"1.days.ago","singleBranch":false}"#,
            [
                "'shallowSince' and 'singleBranch: false' cannot",
                "'shallowSince' y 'singleBranch: false' no se pueden",
                "'shallowSince' 和 'singleBranch: false' 不能",
            ],
        ),
    ] {
        check_release_locales(
            ".cursor/environment.json",
            &format!(r#"{{"clone":{clone}}}"#),
            "",
            messages,
        );
    }
}

#[test]
fn test_locale_flag_switches_output_to_chinese() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--locale")
        .arg("zh-CN")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Chinese locale should produce the zh-CN translated header
    assert!(
        stdout.contains("\u{6b63}\u{5728}\u{9a8c}\u{8bc1}:"),
        "--locale zh-CN should produce Chinese output, got: {}",
        stdout
    );
}

#[test]
fn test_list_locales_flag_outputs_supported_locales() {
    let mut cmd = agnix();
    let output = cmd.arg("--list-locales").output().unwrap();

    assert!(
        output.status.success(),
        "--list-locales should exit successfully"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should contain the header
    assert!(
        stdout.contains("Supported locales:"),
        "--list-locales should show 'Supported locales:' header, got: {}",
        stdout
    );

    // Should list all three supported locales
    assert!(
        stdout.contains("en"),
        "--list-locales should list 'en', got: {}",
        stdout
    );
    assert!(
        stdout.contains("es"),
        "--list-locales should list 'es', got: {}",
        stdout
    );
    assert!(
        stdout.contains("zh-CN"),
        "--list-locales should list 'zh-CN', got: {}",
        stdout
    );

    // Should include display names
    assert!(
        stdout.contains("English"),
        "--list-locales should show 'English' display name, got: {}",
        stdout
    );
    assert!(
        stdout.contains("Spanish"),
        "--list-locales should show 'Spanish' display name, got: {}",
        stdout
    );
    assert!(
        stdout.contains("Chinese"),
        "--list-locales should show 'Chinese' display name, got: {}",
        stdout
    );
}

#[test]
fn test_list_locales_exits_without_validation() {
    // --list-locales should print locales and exit, even without a valid path
    let mut cmd = agnix();
    let output = cmd
        .arg("--list-locales")
        .arg("/nonexistent/path/that/does/not/exist")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "--list-locales should succeed even with nonexistent path"
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Supported locales:"),
        "--list-locales should print locale list regardless of path, got: {}",
        stdout
    );
}

#[test]
fn test_agnix_locale_env_var_switches_output() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .env("AGNIX_LOCALE", "es")
        // Clear LANG/LC_ALL to avoid interference
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .arg(temp_dir.path().to_str().unwrap())
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // AGNIX_LOCALE=es should produce Spanish output
    assert!(
        stdout.contains("Validando:"),
        "AGNIX_LOCALE=es should produce Spanish output, got: {}",
        stdout
    );
}

#[test]
fn test_config_file_locale_field() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();

    // Create a config file with locale = "es"
    let config_path = temp_dir.path().join(".agnix.toml");
    fs::write(
        &config_path,
        "severity = \"Warning\"\ntarget = \"Generic\"\nlocale = \"es\"\nexclude = []\n\n[rules]\n",
    )
    .unwrap();

    // Create a minimal valid fixture
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--config")
        .arg(&config_path)
        // Clear env vars so config locale takes effect
        .env_remove("AGNIX_LOCALE")
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Config locale = "es" should produce Spanish output
    assert!(
        stdout.contains("Validando:"),
        "Config locale = 'es' should produce Spanish output, got: {}",
        stdout
    );
}

#[test]
fn test_locale_priority_cli_flag_overrides_env_var() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    // Set env to Spanish, but CLI flag to English
    let mut cmd = agnix();
    let output = cmd
        .env("AGNIX_LOCALE", "es")
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--locale")
        .arg("en")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // --locale en should override AGNIX_LOCALE=es
    assert!(
        stdout.contains("Validating:"),
        "--locale en should override AGNIX_LOCALE=es, got: {}",
        stdout
    );
    assert!(
        !stdout.contains("Validando:"),
        "--locale en should NOT show Spanish output, got: {}",
        stdout
    );
}

#[test]
fn test_locale_priority_cli_flag_overrides_config() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();

    // Config file with locale = "es"
    let config_path = temp_dir.path().join(".agnix.toml");
    fs::write(
        &config_path,
        "severity = \"Warning\"\ntarget = \"Generic\"\nlocale = \"es\"\nexclude = []\n\n[rules]\n",
    )
    .unwrap();

    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    // CLI flag should override config
    let mut cmd = agnix();
    let output = cmd
        .env_remove("AGNIX_LOCALE")
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--config")
        .arg(&config_path)
        .arg("--locale")
        .arg("en")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // --locale en should override config locale = "es"
    assert!(
        stdout.contains("Validating:"),
        "--locale en should override config locale=es, got: {}",
        stdout
    );
    assert!(
        !stdout.contains("Validando:"),
        "--locale en should NOT show Spanish output when overriding config, got: {}",
        stdout
    );
}

#[test]
fn test_locale_priority_env_var_overrides_config() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();

    // Config file with locale = "en"
    let config_path = temp_dir.path().join(".agnix.toml");
    fs::write(
        &config_path,
        "severity = \"Warning\"\ntarget = \"Generic\"\nlocale = \"en\"\nexclude = []\n\n[rules]\n",
    )
    .unwrap();

    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    // AGNIX_LOCALE=es should be picked up by detect_locale() which runs before
    // config is loaded, so env var takes effect for initial output.
    // However, locale re-initialization happens after config load only when no --locale flag.
    // The priority is: --locale > config > env var (inside detect_locale).
    // Actually per the code: locale::init(cli_locale, None) first, then
    // if cli.locale.is_none() && config.locale.is_some(), re-init with config locale.
    // So config locale overrides env var when no --locale flag is set.
    // This test documents that behavior.
    let mut cmd = agnix();
    let output = cmd
        .env("AGNIX_LOCALE", "es")
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--config")
        .arg(&config_path)
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // When no --locale flag: config locale takes precedence over AGNIX_LOCALE
    // because the code re-initializes locale from config after loading it.
    // The initial locale::init picks up AGNIX_LOCALE but then config overrides it.
    // This verifies the re-initialization logic works.
    assert!(
        stdout.contains("Validating:"),
        "Config locale='en' should override AGNIX_LOCALE=es (no --locale flag), got: {}",
        stdout
    );
}

#[test]
fn test_invalid_locale_warns_and_falls_back_to_english() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--locale")
        .arg("xx-INVALID")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should warn about unsupported locale on stderr
    assert!(
        stderr.contains("unsupported locale") || stderr.contains("Warning"),
        "Invalid locale should produce warning on stderr, got stderr: {}",
        stderr
    );

    // Should fall back to English output
    assert!(
        stdout.contains("Validating:"),
        "Invalid locale should fall back to English output, got: {}",
        stdout
    );
}

#[test]
fn test_invalid_locale_in_config_warns_and_falls_back() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();

    // Config with invalid locale
    let config_path = temp_dir.path().join(".agnix.toml");
    fs::write(
        &config_path,
        "severity = \"Warning\"\ntarget = \"Generic\"\nlocale = \"xx-INVALID\"\nexclude = []\n\n[rules]\n",
    )
    .unwrap();

    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .env_remove("AGNIX_LOCALE")
        .env_remove("LANG")
        .env_remove("LC_ALL")
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--config")
        .arg(&config_path)
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should warn about unsupported locale
    assert!(
        stderr.contains("unsupported locale") || stderr.contains("Warning"),
        "Invalid config locale should produce warning, got stderr: {}",
        stderr
    );

    // Should fall back to English
    assert!(
        stdout.contains("Validating:"),
        "Invalid config locale should fall back to English, got stdout: {}",
        stdout
    );
}

#[test]
fn test_locale_flag_with_json_output_still_works() {
    use std::fs;

    // Locale flag should not affect JSON structure (JSON always uses keys not messages)
    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    fs::write(
        skills_dir.join("SKILL.md"),
        "---\nname: test-skill\ndescription: Use when testing\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--locale")
        .arg("es")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(
        json.is_ok(),
        "--locale es with --format json should produce valid JSON, got: {}",
        stdout
    );

    let json = json.unwrap();
    assert!(
        json["version"].is_string(),
        "JSON should have version field"
    );
    assert!(
        json["diagnostics"].is_array(),
        "JSON should have diagnostics array"
    );
}

#[test]
fn test_help_shows_locale_flags() {
    let mut cmd = agnix();
    let output = cmd.arg("--help").output().unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("--locale"),
        "Help should show --locale flag, got: {}",
        stdout
    );
    assert!(
        stdout.contains("--list-locales"),
        "Help should show --list-locales flag, got: {}",
        stdout
    );
}

// ============================================================================
// Cross-Crate Autofix Consistency Tests (Issue #285)
// ============================================================================

/// "No issues found" must not be the answer when nothing was checked.
#[test]
fn test_text_output_says_how_many_files_were_checked() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path();
    fs::write(
        root.join(".agnix.toml"),
        "[rules]\ndisabled_rules = [\"VER-001\"]\n",
    )
    .unwrap();
    fs::write(root.join("main.rs"), "fn main() {}\n").unwrap();
    let run = |args: &[&str]| {
        let output = agnix().current_dir(root).args(args).output().unwrap();
        (
            String::from_utf8(output.stdout).unwrap(),
            output.status.code(),
        )
    };

    // Exit 0 stays: pre-commit passes whatever file was changed.
    for target in ["main.rs", "."] {
        let (stdout, code) = run(&[target]);
        assert!(
            stdout.contains("No files were checked") && !stdout.contains("No issues found"),
            "{target}: {stdout}"
        );
        assert_eq!(code, Some(0));
    }

    fs::write(root.join("CLAUDE.md"), "# Project\n\nRun `make test`.\n").unwrap();
    assert!(run(&["."]).0.contains("No issues found (1 file checked)"));

    fs::write(root.join("AGENTS.md"), "# Project\n\n<example>\nfoo\n").unwrap();
    let (stdout, _) = run(&["."]);
    assert!(
        stdout.contains("Found 0 errors, 1 warning\n") && stdout.contains("\n  2 files checked\n"),
        "{stdout}"
    );

    // Findings about the project as a whole do not hide that no file was read.
    fs::write(root.join(".agnix.toml"), "exclude = [\"*.md\"]\n").unwrap();
    let (stdout, _) = run(&["."]);
    assert!(
        stdout.contains("info messages") && stdout.contains("\n  No files were checked"),
        "{stdout}"
    );
}

/// The numbers in the summary are the numbers of fixes the flags then apply.
#[test]
fn test_fixable_count_is_what_each_flag_fixes() {
    use std::fs;

    const SAFE: [(&str, &str); 2] = [
        (
            ".claude/skills/review/SKILL.md",
            "---\nname: Review-Code\ndescription: Use when reviewing code\n---\n# Review\n",
        ),
        (
            ".github/instructions/api.instructions.md",
            "---\napplyTo: \"**/*.ts\"\nsomeUnknownKey: x\n---\nUse strict TypeScript.\n",
        ),
    ];
    const UNSAFE: [(&str, &str); 1] = [("CLAUDE.md", "# Project\n\n<example>\nfoo\n")];

    let run = |files: &[(&str, &str)], flag: Option<&str>| {
        let temp_dir = tempfile::tempdir().unwrap();
        let root = temp_dir.path();
        for (path, content) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        let output = agnix()
            .current_dir(root)
            .args(flag)
            .arg(".")
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    let fixed_with = |files: &[(&str, &str)], flag| {
        run(files, Some(flag))
            .lines()
            .filter(|line| line.starts_with("    - "))
            .count()
    };

    let both = [&SAFE[..], &UNSAFE[..]].concat();
    for (files, safe, all, summary, hint) in [
        (
            &both[..],
            2,
            3,
            "  3 issues are automatically fixable: 2 with --fix, 1 more with --fix-unsafe\n",
            "Run with --fix / --fix-unsafe to",
        ),
        (
            &SAFE,
            2,
            2,
            "  2 issues are automatically fixable with --fix\n",
            "Run with --fix to",
        ),
        (
            &UNSAFE,
            0,
            1,
            "  1 issue is automatically fixable with --fix-unsafe\n",
            "Run with --fix-unsafe to",
        ),
    ] {
        let stdout = run(files, None);
        assert!(stdout.contains(summary), "expected {summary:?}: {stdout}");
        assert!(stdout.contains(hint), "expected {hint:?}: {stdout}");
        assert_eq!(fixed_with(files, "--fix"), safe);
        assert_eq!(fixed_with(files, "--fix-unsafe"), all);
    }
}

/// Verify that all major autofix rule families produce fixable diagnostics
/// when run through the CLI.  This is a cross-crate end-to-end smoke test:
/// agnix-rules  ->  agnix-core (validators + fix generation)  ->  agnix-cli.
#[test]
fn test_autofix_rules_json_reports_fixes_available() {
    use std::fs;
    use std::io::Write;

    // Create temp fixtures that trigger fixable rules from each family

    let temp_dir = tempfile::tempdir().unwrap();

    // 1. Skill fixture (AS-004: invalid name -> fixable)
    let skill_dir = temp_dir.path().join("skills").join("test-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    {
        let mut f = fs::File::create(skill_dir.join("SKILL.md")).unwrap();
        write!(
            f,
            "---\nname: Test_Skill\ndescription: Use when testing\n---\nBody"
        )
        .unwrap();
    }

    // 2. Hooks fixture (CC-HK-001: invalid event -> fixable)
    let hooks_dir = temp_dir.path().join(".claude");
    fs::create_dir_all(&hooks_dir).unwrap();
    fs::write(
        hooks_dir.join("settings.json"),
        r#"{
  "hooks": {
    "pretooluse": [
      {
        "matcher": "Bash",
        "hooks": [
          { "type": "command", "command": "echo ok" }
        ]
      }
    ]
  }
}"#,
    )
    .unwrap();

    // 3. Agent fixture (CC-AG-003: invalid model -> fixable)
    let agent_dir = temp_dir.path().join(".claude").join("agents");
    fs::create_dir_all(&agent_dir).unwrap();
    fs::write(
        agent_dir.join("bad-agent.md"),
        "---\nname: bad-agent\ndescription: An agent\nmodel: gpt-4\n---\nBody",
    )
    .unwrap();

    // 4. MCP fixture (MCP-002: invalid jsonrpc version -> fixable)
    fs::write(
        temp_dir.path().join("tools.mcp.json"),
        r#"{"jsonrpc": "1.0", "method": "tools/list", "id": 1}"#,
    )
    .unwrap();

    // Run with --dry-run (text output includes [fixable] markers)
    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--dry-run")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify that at least one fixable diagnostic exists from each family
    assert!(
        stdout.contains("[fixable]"),
        "Expected at least one [fixable] diagnostic, got: {}",
        stdout
    );

    // Per-family assertions: each fixture path must produce a [fixable] diagnostic.
    // Rule IDs are not emitted in text output, so we match by fixture path segments.
    let family_markers: &[(&str, &str)] = &[
        ("AS-", "SKILL.md"),
        ("CC-HK-", "settings.json"),
        ("CC-AG-", "bad-agent.md"),
        ("MCP-", ".mcp.json"),
    ];
    for (family, path_marker) in family_markers {
        let has_fixable_in_family = stdout
            .lines()
            .any(|line| line.contains(path_marker) && line.contains("[fixable]"));
        assert!(
            has_fixable_in_family,
            "Expected a [fixable] diagnostic for the {} family (path contains '{}'), got: {}",
            family, path_marker, stdout
        );
    }
    // Verify the summary line reports a non-zero fixable count
    assert!(
        stdout.contains("automatically fixable"),
        "Expected fixable count in summary line, got: {}",
        stdout
    );
}

// ============================================================================
// CLI --fix Integration Tests for Pack 2 Rules (Issue #285)
// ============================================================================

/// CC-SK: Skill name fix (AS-004) via --fix-unsafe on invalid name
#[test]
fn test_fix_ccsk_invalid_skill_name() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("my-broken-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    {
        let mut f = fs::File::create(&skill_path).unwrap();
        write!(
            f,
            "---\nname: My_Broken_Skill\ndescription: Use when testing\n---\nBody"
        )
        .unwrap();
    }

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--fix-unsafe")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "--fix-unsafe should exit successfully after applying skill name fix"
    );

    let fixed = fs::read_to_string(&skill_path).unwrap();
    assert!(
        fixed.contains("name: my-broken-skill"),
        "AS-004 fix should convert name to kebab-case, got: {}",
        fixed
    );
}

/// CC-HK: Hook event-name fix (CC-HK-001) via --fix on invalid event casing
#[test]
fn test_fix_cchk_invalid_event_name() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let claude_dir = temp_dir.path().join(".claude");
    fs::create_dir_all(&claude_dir).unwrap();

    let settings_path = claude_dir.join("settings.json");
    fs::write(
        &settings_path,
        r#"{
  "hooks": {
    "pretooluse": [
      {
        "matcher": "Bash",
        "hooks": [
          { "type": "command", "command": "echo test" }
        ]
      }
    ]
  }
}"#,
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--fix")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "--fix should exit successfully after applying hook event name fix"
    );

    let fixed = fs::read_to_string(&settings_path).unwrap();
    assert!(
        fixed.contains("PreToolUse"),
        "CC-HK-001 fix should correct event name casing, got: {}",
        fixed
    );
}

/// CC-AG: Agent model fix (CC-AG-003) via --fix-unsafe on invalid model value
#[test]
fn test_fix_ccag_invalid_model() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let agent_dir = temp_dir.path().join(".claude").join("agents");
    fs::create_dir_all(&agent_dir).unwrap();

    let agent_path = agent_dir.join("test-agent.md");
    fs::write(
        &agent_path,
        "---\nname: test-agent\ndescription: An agent\nmodel: gpt-4\n---\nBody",
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--fix-unsafe")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "--fix-unsafe should exit successfully after applying agent model fix"
    );

    let fixed = fs::read_to_string(&agent_path).unwrap();
    // CC-AG-003 replaces invalid model 'gpt-4' with 'sonnet' (the default valid model)
    assert!(
        !fixed.contains("model: gpt-4"),
        "CC-AG-003 fix should replace invalid model 'gpt-4', got: {}",
        fixed
    );
    assert!(
        fixed.contains("model: sonnet"),
        "CC-AG-003 fix should replace invalid model with 'sonnet', got: {}",
        fixed
    );
}

/// MCP: jsonrpc version fix (MCP-002) via --fix
#[test]
fn test_fix_mcp_invalid_jsonrpc_version() {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let mcp_path = temp_dir.path().join("server.mcp.json");
    fs::write(
        &mcp_path,
        r#"{"jsonrpc": "1.0", "method": "tools/list", "id": 1}"#,
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--fix")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "--fix should exit successfully after applying jsonrpc version fix"
    );

    let fixed = fs::read_to_string(&mcp_path).unwrap();
    assert!(
        fixed.contains("\"2.0\""),
        "MCP-002 fix should correct jsonrpc version to 2.0, got: {}",
        fixed
    );
}

/// COP/CUR: Copilot scoped instruction file with fixable issue
#[test]
fn test_fix_copilot_scoped_missing_applyto() {
    use std::fs;

    // Create a copilot scoped instructions file.  COP-002 checks for missing
    // applyTo frontmatter in .instructions.md and provides a fix.
    let temp_dir = tempfile::tempdir().unwrap();
    let instructions_dir = temp_dir.path().join(".github").join("instructions");
    fs::create_dir_all(&instructions_dir).unwrap();

    let instr_path = instructions_dir.join("typescript.instructions.md");
    // Use an unknown frontmatter key (`someUnknownKey`) to trip COP-004's
    // delete-line fix. `description` was previously used here but became a
    // recognised key in the v0.43.0 catch-up (PR #748), so it no longer
    // triggers an unknown-key diagnostic.
    fs::write(
        &instr_path,
        "---\nsomeUnknownKey: TypeScript rules\n---\nUse strict TypeScript.",
    )
    .unwrap();

    // Run with --dry-run first to see if this triggers any fixable rule
    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--dry-run")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // The fixture must produce at least one [fixable] diagnostic; fail early
    // so a COP-002 regression (missing fix) does not go unnoticed.
    assert!(
        stdout.contains("[fixable]"),
        "Expected at least one [fixable] copilot diagnostic, got: {}",
        stdout
    );

    let original = fs::read_to_string(&instr_path).unwrap();

    let mut cmd2 = agnix();
    // Note: --fix may still exit non-zero if unfixable diagnostics remain
    // after applying available fixes.  We only assert the file was modified.
    cmd2.arg(temp_dir.path().to_str().unwrap())
        .arg("--fix")
        .output()
        .unwrap();

    let fixed = fs::read_to_string(&instr_path).unwrap();
    // --dry-run reported [fixable] diagnostics, so --fix must modify the file
    assert_ne!(
        fixed, original,
        "Fixable copilot diagnostics should result in file changes after --fix"
    );
}

/// `CLAUDE.md -> AGENTS.md` is a common layout. Writes refuse symlinks on
/// purpose, but the refusal must not stop the fixes for the regular files, and
/// the user must be told which files were rewritten.
#[cfg(unix)]
#[test]
fn test_fix_continues_past_a_symlinked_instruction_file() {
    use std::fs;

    for linked in [false, true] {
        let temp_dir = tempfile::tempdir().unwrap();
        let root = temp_dir.path();
        fs::create_dir(root.join(".git")).unwrap();
        fs::create_dir_all(root.join(".github/instructions")).unwrap();
        let regular = ["AGENTS.md", ".github/instructions/api.instructions.md"];
        fs::write(root.join(regular[0]), "# Project\n\n<example>\nfoo\n").unwrap();
        fs::write(
            root.join(regular[1]),
            "---\napplyTo: \"**/*.ts\"\nsomeUnknownKey: x\n---\nUse strict TypeScript.\n",
        )
        .unwrap();
        if linked {
            std::os::unix::fs::symlink("AGENTS.md", root.join("CLAUDE.md")).unwrap();
        }

        let preview = agnix()
            .current_dir(root)
            .args(["--fix-unsafe", "--dry-run", "."])
            .output()
            .unwrap();
        assert!(
            !fs::read_to_string(root.join(regular[0]))
                .unwrap()
                .contains("</example>"),
            "a dry run writes nothing"
        );
        let output = agnix()
            .current_dir(root)
            .args(["--fix-unsafe", "."])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(
            fs::read_to_string(root.join(regular[0]))
                .unwrap()
                .contains("</example>")
                && !fs::read_to_string(root.join(regular[1]))
                    .unwrap()
                    .contains("someUnknownKey"),
            "both regular files must be fixed (CLAUDE.md linked: {linked}), stderr: {stderr}"
        );
        for path in regular {
            assert!(
                stdout
                    .lines()
                    .any(|line| line.contains("Fixed:") && line.ends_with(path)),
                "{path} was rewritten and must be reported (CLAUDE.md linked: {linked}), \
                 stderr: {stderr}\nstdout: {stdout}"
            );
        }
        if linked {
            assert!(
                fs::symlink_metadata(root.join("CLAUDE.md"))
                    .unwrap()
                    .is_symlink(),
                "the link itself must stay a link"
            );
        }

        // The dry run and the real run name the same files.
        let files = |stdout: &[u8]| -> Vec<String> {
            let stdout = String::from_utf8_lossy(stdout).replace("Would fix:", "Fixed:");
            stdout
                .lines()
                .filter(|line| {
                    ["Fixed:", "Skipped:", "Failed:"]
                        .iter()
                        .any(|s| line.contains(s))
                })
                .map(str::to_string)
                .collect()
        };
        let reported = files(&output.stdout);
        assert_eq!(files(&preview.stdout), reported);
        assert_eq!(
            reported.iter().any(|line| line.starts_with("  Skipped:")
                && line.contains("CLAUDE.md (symlink to AGENTS.md")),
            linked,
            "a link that was not followed is named: {reported:?}"
        );
    }
}

/// A file that cannot be written must not hide the ones that were.
#[cfg(unix)]
#[test]
fn test_fix_continues_past_a_file_it_cannot_write() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path();
    fs::create_dir(root.join(".git")).unwrap();
    let locked = root.join(".github/instructions/locked");
    fs::create_dir_all(&locked).unwrap();
    let content = "---\napplyTo: \"**/*.ts\"\nsomeUnknownKey: x\n---\nUse strict TypeScript.\n";
    let files = [
        locked.join("a.instructions.md"),
        root.join(".github/instructions/b.instructions.md"),
    ];
    for file in &files {
        fs::write(file, content).unwrap();
    }
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    // Root can write anywhere.
    let writable = fs::write(locked.join("probe"), "").is_ok();

    let output = agnix()
        .current_dir(root)
        .args(["--fix-unsafe", "."])
        .output()
        .unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    if writable {
        return;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(fs::read_to_string(&files[0]).unwrap(), content);
    assert!(
        !fs::read_to_string(&files[1])
            .unwrap()
            .contains("someUnknownKey")
    );
    for (status, name) in [
        ("Fixed:", "b.instructions.md"),
        ("Failed:", "a.instructions.md"),
    ] {
        assert!(
            stdout
                .lines()
                .any(|line| line.trim_start().starts_with(status) && line.contains(name)),
            "{name} must be listed as {status}, got: {stdout}"
        );
    }
    assert!(stdout.contains("Permission denied"), "got: {stdout}");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn test_locale_es_translates_diagnostic_messages() {
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let skills_dir = temp_dir.path().join("skills").join("bad-skill");
    fs::create_dir_all(&skills_dir).unwrap();

    let skill_path = skills_dir.join("SKILL.md");
    let mut file = fs::File::create(&skill_path).unwrap();
    // Invalid name triggers AS-004 error
    writeln!(
        file,
        "---\nname: Bad-Skill\ndescription: test\n---\nContent"
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg(temp_dir.path().to_str().unwrap())
        .arg("--locale")
        .arg("es")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Spanish AS-004 message contains "debe tener" (must have) or
    // the Spanish summary "Encontrados" (Found)
    assert!(
        stdout.contains("Encontrados")
            || stdout.contains("debe tener")
            || stdout.contains("minusculas"),
        "--locale es should produce Spanish diagnostic output, got: {}",
        stdout
    );
}

/// Verify that CLI diagnostic output contains resolved messages, not raw
/// i18n key paths like "rules.as_004.message" or "cli.found_errors_warnings".
#[test]
fn test_no_raw_i18n_keys_in_diagnostic_output() {
    use regex::Regex;
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();

    // Create a skill with an invalid name to trigger AS-004
    let skills_dir = temp_dir.path().join("skills").join("bad-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    let mut file = fs::File::create(skills_dir.join("SKILL.md")).unwrap();
    writeln!(
        file,
        "---\nname: Bad-Skill\ndescription: test\n---\nContent"
    )
    .unwrap();

    // Create a CLAUDE.md with unclosed XML to trigger XML-001
    let mut claude_file = fs::File::create(temp_dir.path().join("CLAUDE.md")).unwrap();
    writeln!(claude_file, "<unclosed>\nSome memory content").unwrap();

    let mut cmd = agnix();
    let output = cmd.arg(temp_dir.path().to_str().unwrap()).output().unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // These patterns match raw i18n key paths that should never appear in output
    let raw_key_patterns = [
        Regex::new(r"\brules\.[a-z_]+_\d+\.message\b").unwrap(),
        Regex::new(r"\brules\.[a-z_]+_\d+\.suggestion\b").unwrap(),
        Regex::new(r"\bcli\.[a-z_]+\b").unwrap(),
        Regex::new(r"\blsp\.[a-z_]+\b").unwrap(),
        Regex::new(r"\bcore\.error\.[a-z_]+\b").unwrap(),
    ];

    for pattern in &raw_key_patterns {
        let matches: Vec<&str> = pattern.find_iter(&stdout).map(|m| m.as_str()).collect();
        assert!(
            matches.is_empty(),
            "Found raw i18n key(s) in CLI output: {:?}\nFull output:\n{}",
            matches,
            stdout
        );
    }

    // Sanity check: output should contain real diagnostic text
    assert!(
        !stdout.is_empty(),
        "CLI should produce diagnostic output for invalid fixtures"
    );
}

/// Verify that JSON format output also contains resolved messages, not raw
/// i18n key paths in the message and suggestion fields.
#[test]
fn test_no_raw_i18n_keys_in_json_output() {
    use regex::Regex;
    use std::fs;
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();

    // Create a skill with an invalid name to trigger AS-004
    let skills_dir = temp_dir.path().join("skills").join("bad-skill");
    fs::create_dir_all(&skills_dir).unwrap();
    let mut file = fs::File::create(skills_dir.join("SKILL.md")).unwrap();
    writeln!(
        file,
        "---\nname: Bad-Skill\ndescription: test\n---\nContent"
    )
    .unwrap();

    let mut cmd = agnix();
    let output = cmd
        .arg("--format")
        .arg("json")
        .arg(temp_dir.path().to_str().unwrap())
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Parse JSON output and check message/suggestion fields
    let json: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("Failed to parse JSON output: {}\nOutput: {}", e, stdout));

    let raw_key_re = Regex::new(r"^(rules|cli|lsp|core)\.[a-z_]+").unwrap();

    let diagnostics = json
        .get("diagnostics")
        .and_then(|v| v.as_array())
        .expect("JSON output should have a 'diagnostics' array");
    assert!(
        !diagnostics.is_empty(),
        "JSON output should contain at least one diagnostic"
    );

    for diag in diagnostics {
        if let Some(msg) = diag.get("message").and_then(|v| v.as_str()) {
            assert!(
                !raw_key_re.is_match(msg),
                "JSON diagnostic 'message' contains raw i18n key: {}",
                msg
            );
        }
        if let Some(sug) = diag.get("suggestion").and_then(|v| v.as_str()) {
            assert!(
                !raw_key_re.is_match(sug),
                "JSON diagnostic 'suggestion' contains raw i18n key: {}",
                sug
            );
        }
    }
}

#[test]
fn test_cli_nonexistent_path_returns_error() {
    let temp = tempfile::TempDir::new().unwrap();
    let missing = temp.path().join("nonexistent_subdir");

    let mut cmd = agnix();
    cmd.arg(missing.to_str().unwrap())
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("Validation root not found"))
        .stderr(predicate::str::contains(missing.to_str().unwrap()));
}

// Regression test for #723: pre-commit passes the list of changed files as
// positional args. The CLI must accept multiple paths and validate only those
// files rather than rescanning the whole repo.
#[test]
fn test_cli_accepts_multiple_file_paths() {
    let f1 = workspace_path("tests/fixtures/valid/skills/code-review/SKILL.md");
    let f2 = workspace_path("tests/fixtures/valid/skills/deploy-prod/SKILL.md");

    let mut cmd = agnix();
    cmd.arg(f1.to_str().unwrap())
        .arg(f2.to_str().unwrap())
        .arg("--format")
        .arg("json")
        .assert()
        .success();
}

// When multiple file paths are passed we should only validate those files,
// not every matching file under the workspace root.
#[test]
fn test_cli_multiple_paths_scope_to_listed_files() {
    let f1 = workspace_path("tests/fixtures/valid/skills/code-review/SKILL.md");
    let f2 = workspace_path("tests/fixtures/valid/skills/deploy-prod/SKILL.md");

    let (mut cmd, _config) = fixtures_agnix();
    let output = cmd
        .arg(f1.to_str().unwrap())
        .arg(f2.to_str().unwrap())
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    // Exactly two files checked -- not a full project walk.
    assert_eq!(
        json["files_checked"].as_u64(),
        Some(2),
        "expected exactly the two passed files to be checked, got: {}",
        stdout
    );
}

/// docs/CONFIGURATION.md "Path Exclusions": top-level `exclude` and
/// `[files].exclude` both remove matching paths from validation. pre-commit
/// passes files by name, so this has to hold for named files too, above all
/// with `--fix`.
#[test]
fn test_named_files_respect_both_exclude_keys() {
    use std::fs;

    let content = "---\napplyTo: \"**/*.ts\"\nsomeUnknownKey: x\n---\nUse strict TypeScript.\n";
    let vendored = "vendor/.github/instructions/api.instructions.md";
    let own = ".github/instructions/api.instructions.md";

    for config in [
        "[files]\nexclude = [\"vendor/**\"]\n",
        "exclude = [\"vendor/**\"]\n",
        "exclude = [\"vendor\"]\n",
    ] {
        let temp_dir = tempfile::tempdir().unwrap();
        let root = temp_dir.path();
        for path in [vendored, own] {
            fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            fs::write(root.join(path), content).unwrap();
        }
        fs::write(root.join(".agnix.toml"), config).unwrap();

        agnix()
            .current_dir(root)
            .args(["--fix", vendored, own])
            .output()
            .unwrap();

        assert_ne!(
            fs::read_to_string(root.join(own)).unwrap(),
            content,
            "a file outside the exclude is fixed, config: {config}"
        );
        assert_eq!(
            fs::read_to_string(root.join(vendored)).unwrap(),
            content,
            "--fix must not edit an excluded file, config: {config}"
        );
    }
}

fn diagnostics_for_rule(
    root: &std::path::Path,
    paths: &[&std::path::Path],
    rule: &str,
) -> Vec<serde_json::Value> {
    let output = agnix()
        .current_dir(root)
        .args(["--format", "json"])
        .args(paths)
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&output.stderr)));
    json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["rule"] == rule)
        .cloned()
        .collect()
}

/// A project with the same broken CLAUDE.md in its root and in `packages/a/`.
fn project_with_package(config: &str) -> tempfile::TempDir {
    use std::fs;

    let temp_dir = tempfile::tempdir().unwrap();
    let root = temp_dir.path();
    fs::create_dir(root.join(".git")).unwrap();
    fs::create_dir_all(root.join("packages/a")).unwrap();
    for path in ["CLAUDE.md", "packages/a/CLAUDE.md"] {
        fs::write(root.join(path), "# Project\n\n<unclosed>\n").unwrap();
    }
    fs::write(root.join(".agnix.toml"), config).unwrap();
    temp_dir
}

/// Config patterns are relative to the project root, so naming the same file
/// from a package folder must not change which of them apply.
#[test]
fn test_config_patterns_do_not_depend_on_the_working_directory() {
    use std::path::Path;

    let mut wrong = Vec::new();
    for (config, expected) in [
        ("tools = []\n", 1),
        ("[files]\nexclude = [\"packages/a/**\"]\n", 0),
        (
            "[[overrides]]\npaths = [\"packages/a/CLAUDE.md\"]\ndisabled_rules = [\"XML-001\"]\n",
            0,
        ),
        (
            "[[overrides]]\npaths = [\"CLAUDE.md\"]\ndisabled_rules = [\"XML-001\"]\n",
            1,
        ),
    ] {
        let temp_dir = project_with_package(config);
        let root = temp_dir.path();
        let from_root = Path::new("packages/a/CLAUDE.md");
        assert_eq!(
            diagnostics_for_rule(root, &[from_root], "XML-001").len(),
            expected,
            "from the project root, config: {config}"
        );

        let package = root.join("packages/a");
        let found = diagnostics_for_rule(&package, &[Path::new("CLAUDE.md")], "XML-001").len();
        if found != expected {
            wrong.push(format!(
                "expected {expected}, got {found}, config: {config}"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "`agnix CLAUDE.md` in packages/a/ must read the patterns as the root does:\n{}",
        wrong.join("\n")
    );
}

/// Write `files` in a new folder. A name that ends in `/` makes a folder.
fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let temp_dir = tempfile::tempdir().unwrap();
    for (name, content) in files {
        let path = temp_dir.path().join(name);
        if name.ends_with('/') {
            std::fs::create_dir_all(path).unwrap();
        } else {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
    }
    temp_dir
}

/// A nested repository has a root of its own, but the config file that applies
/// is the outer one. Its patterns are relative to the folder it lies in, so
/// `--fix` must leave what they exclude alone, whatever else is named.
#[test]
fn test_fix_leaves_excluded_files_in_nested_repositories_alone() {
    let fixable = "---\ndescription: x\nglobs: \"**/*.ts\"\nbogusKey: 1\n---\nUse tabs.\n";
    let nested = "vendor/lib/.cursor/rules/a.mdc";
    let mut edited = Vec::new();
    let mut check = |files: &[(&str, &str)], excluded: &str, args: &[&str]| {
        let temp_dir = tree(files);
        let output = agnix()
            .current_dir(temp_dir.path())
            .arg("--fix")
            .args(args)
            .output()
            .unwrap();
        let content = std::fs::read_to_string(temp_dir.path().join(excluded)).unwrap();
        if content != fixable {
            edited.push(format!("{args:?}, config: {:?}", files[0]));
        }
        assert!(
            !String::from_utf8_lossy(&output.stderr).contains("rror:"),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    };

    for config in [
        "[files]\nexclude = [\"vendor/**\"]\n",
        "exclude = [\"vendor/**\"]\n",
    ] {
        for name in [".agnix.toml", "ci/strict.toml"] {
            let files = [
                (name, config),
                (".git/", ""),
                ("CLAUDE.md", "# Project\n"),
                ("src/CLAUDE.md", "# Source\n"),
                ("vendor/lib/.git", "gitdir: ../../.git/modules/lib\n"),
                (nested, fixable),
            ];
            let flags: &[&str] = match name {
                ".agnix.toml" => &[],
                _ => &["--config", name],
            };
            for paths in [
                &[nested][..],
                &["CLAUDE.md", nested],
                &[nested, "CLAUDE.md"],
                &[nested, "src"],
            ] {
                check(&files, nested, &[flags, paths].concat());
            }
            if flags.is_empty() {
                check(&files, nested, &["vendor/lib"]);
                check(&files, nested, &["--config", ".agnix.toml", nested]);
            }
        }
    }

    // A config of another folder, given by `--config`. A run on `.` reads its
    // patterns from the project, so named files do too.
    let generated = "ci/gen/.cursor/rules/a.mdc";
    for marker in [".git/", "src/"] {
        let files = [
            ("ci/.agnix.toml", "[files]\nexclude = [\"ci/gen/**\"]\n"),
            (marker, ""),
            (generated, fixable),
        ];
        check(&files, generated, &["--config", "ci/.agnix.toml", "."]);
        check(
            &files,
            generated,
            &["--config", "ci/.agnix.toml", generated],
        );
    }

    // The config lies above the files, but not above the working directory.
    let generated = "proj/gen/.cursor/rules/a.mdc";
    for config in [
        "[files]\nexclude = [\"gen/**\"]\n",
        "exclude = [\"gen/**\"]\n",
    ] {
        for marker in [".git/", "src/"] {
            let files = [
                ("proj/.agnix.toml", config),
                (marker, ""),
                ("CLAUDE.md", "# Project\n"),
                (generated, fixable),
            ];
            for paths in [&[generated][..], &[generated, "CLAUDE.md"]] {
                let flags = &["--config", "proj/.agnix.toml"][..];
                check(&files, generated, &[flags, paths].concat());
            }
        }
    }

    // Two packages, each with its own config file.
    let drafts = "packages/b/drafts/.cursor/rules/a.mdc";
    let files = [
        ("packages/b/.agnix.toml", "exclude = [\"drafts/**\"]\n"),
        ("packages/a/.agnix.toml", "tools = []\n"),
        (".git/", ""),
        ("packages/a/CLAUDE.md", "# A\n"),
        ("packages/b/CLAUDE.md", "# B\n"),
        (drafts, fixable),
    ];
    for paths in [
        &[drafts][..],
        &["packages/a/CLAUDE.md", drafts],
        &[drafts, "packages/a/CLAUDE.md"],
        &["packages/b"],
        &["packages/a", "packages/b"],
        &["packages/b", "packages/a"],
        &["packages/a/CLAUDE.md", "packages/b"],
    ] {
        check(&files, drafts, paths);
    }

    assert!(edited.is_empty(), "--fix edited: {edited:#?}");
}

/// The nearest config governs a file. Naming a second file next to it, as
/// pre-commit does, must not bring in the exclude list of another config and
/// turn a failing run green.
#[test]
fn test_another_named_file_does_not_hide_findings() {
    let named = "pkg/.cursor/rules/a.mdc";
    for config in [
        "exclude = [\"pkg/**\"]\n",
        "[files]\nexclude = [\"pkg/**\"]\n",
    ] {
        let temp_dir = tree(&[
            (".agnix.toml", config),
            (".git/", ""),
            ("CLAUDE.md", "# Project\n"),
            ("pkg/.agnix.toml", "tools = []\n"),
            (named, "---\ndescription: x\nbogusKey: 1\n---\nUse tabs.\n"),
        ]);
        let mut passed = vec![
            vec![named],
            vec!["CLAUDE.md", named],
            vec![named, "CLAUDE.md"],
        ];
        passed.retain(|paths| {
            let output = agnix()
                .current_dir(temp_dir.path())
                .arg("--strict")
                .args(paths)
                .output()
                .unwrap();
            output.status.success()
        });
        assert!(
            passed.is_empty(),
            "no finding in {named} with {passed:?}, config: {config}"
        );
    }
}

/// The other patterns of an outer config reach into a nested repository too.
#[test]
fn test_outer_config_patterns_reach_a_nested_repository() {
    use std::path::Path;

    let broken = "# Project\n\n<unclosed>\n";
    let count = |config: &str, file: &str| {
        let temp_dir = tree(&[
            (".agnix.toml", config),
            (".git/", ""),
            ("sub/.git", "gitdir: ../.git/modules/sub\n"),
            ("sub/CLAUDE.md", broken),
            ("sub/docs/ai.md", broken),
        ]);
        diagnostics_for_rule(temp_dir.path(), &[Path::new(file)], "XML-001").len()
    };
    let overrides = |path: &str| {
        format!("[[overrides]]\npaths = [\"{path}\"]\ndisabled_rules = [\"XML-001\"]\n")
    };
    assert_eq!(count("tools = []\n", "sub/CLAUDE.md"), 1);
    assert_eq!(count(&overrides("sub/CLAUDE.md"), "sub/CLAUDE.md"), 0);
    assert_eq!(count(&overrides("CLAUDE.md"), "sub/CLAUDE.md"), 1);
    assert_eq!(count("tools = []\n", "sub/docs/ai.md"), 0);
    let memory = "[files]\ninclude_as_memory = [\"sub/docs/ai.md\"]\n";
    assert_eq!(count(memory, "sub/docs/ai.md"), 1);
}

/// A config given with `--config` that is not above the named file is read as
/// in a run on the project agnix runs in, not from the package of the file.
#[test]
fn test_given_config_patterns_count_from_the_project() {
    use std::path::Path;

    let broken = "# Project\n\n<unclosed>\n";
    let mut wrong = Vec::new();
    for (name, marker) in [
        ("ci/.agnix.toml", "packages/a/.git/"),
        ("ci/strict.toml", "src/"),
    ] {
        for (config, expected) in [
            ("[files]\nexclude = [\"CLAUDE.md\"]\n", 1),
            (
                "[[overrides]]\npaths = [\"packages/a/CLAUDE.md\"]\ndisabled_rules = [\"XML-001\"]\n",
                0,
            ),
        ] {
            let temp_dir = tree(&[
                (name, config),
                (marker, ""),
                ("packages/a/CLAUDE.md", broken),
            ]);
            let args = ["--config", name, "packages/a/CLAUDE.md"].map(Path::new);
            let found = diagnostics_for_rule(temp_dir.path(), &args, "XML-001").len();
            if found != expected {
                wrong.push(format!("{name}: {found}, not {expected}, with {config}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// SARIF and GitHub paths start at the repository agnix runs in, also when a
/// file lies in a submodule or the first one is a link to one.
#[test]
fn test_report_paths_with_submodules_and_links() {
    let broken = "# Project\n\n<unclosed>\n";
    let temp_dir = tree(&[
        (".git/", ""),
        ("shared/.git", "gitdir: ../.git/modules/shared\n"),
        ("shared/AGENTS.md", broken),
        ("shared/CLAUDE.md", broken),
        ("CLAUDE.md", broken),
        ("pkg/CLAUDE.md", broken),
    ]);
    let other = tree(&[(".git/", ""), ("AGENTS.md", broken)]);
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut runs = vec![
        (vec!["shared/CLAUDE.md"], vec!["shared/CLAUDE.md"]),
        (vec!["shared"], vec!["shared/AGENTS.md", "shared/CLAUDE.md"]),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink("shared/AGENTS.md", temp_dir.path().join("AGENTS.md")).unwrap();
        symlink(
            other.path().join("AGENTS.md"),
            temp_dir.path().join("pkg/AGENTS.md"),
        )
        .unwrap();
        for link in ["AGENTS.md", "pkg/AGENTS.md"] {
            let files = vec![link, "CLAUDE.md", "pkg/CLAUDE.md"];
            runs.push((files.clone(), files));
        }
    }
    let _ = &other;

    for (args, mut expected) in runs {
        let run = |format: &str| {
            let output = agnix()
                .current_dir(temp_dir.path())
                .args(["--format", format])
                .args(&args)
                .output()
                .unwrap();
            String::from_utf8(output.stdout).unwrap()
        };
        expected.sort_unstable();

        let sarif: serde_json::Value = serde_json::from_str(&run("sarif")).unwrap();
        let mut found: Vec<_> = sarif["runs"][0]["results"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|result| result["ruleId"] == "XML-001")
            .map(|result| {
                result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect();
        found.sort();
        assert_eq!(found, expected, "SARIF, {args:?}");

        let github = run("github");
        let mut found: Vec<_> = github
            .lines()
            .filter(|line| line.contains("XML-001"))
            .map(|line| {
                let file = line.split_once("file=").unwrap().1;
                file.split_once(',').unwrap().0.to_string()
            })
            .collect();
        found.sort();
        assert_eq!(found, expected, "GitHub, {args:?}");
    }
}

/// Without `.git` or `.agnix.toml` nothing says where a project starts. The
/// path as it was typed decides then: `guide.md` is not in a `docs/` folder.
#[test]
fn test_folder_of_a_named_file_without_a_project_does_not_hide_it() {
    use std::path::Path;

    let guide = "---\ntitle: Guide\n---\n# Guide\n\n<unclosed>\n";
    let count =
        |cwd: &Path, file: &str| diagnostics_for_rule(cwd, &[Path::new(file)], "XML-001").len();
    let mut hidden = Vec::new();
    for folder in ["docs", "wiki", "examples", "licenses", ".github", "plain"] {
        let guide_in = |path: &str| format!("{folder}/{path}");
        let temp_dir = tree(&[
            (&guide_in("guide.md"), guide),
            (&guide_in("proj/guide.md"), guide),
            (&guide_in("proj/docs/page.md"), guide),
        ]);
        let cwd = temp_dir.path().join(folder);
        for (dir, file) in [
            (cwd.clone(), "guide.md"),
            (cwd.clone(), "./guide.md"),
            (cwd.clone(), "proj/guide.md"),
            (cwd.join("proj"), "../guide.md"),
        ] {
            if count(&dir, file) != 1 {
                hidden.push(format!("{file} in {folder}/"));
            }
        }
        assert_eq!(count(&cwd, "proj/docs/page.md"), 0, "docs/ was typed");
        let absolute = cwd.join("guide.md").canonicalize().unwrap();
        assert_eq!(
            count(&cwd, absolute.to_str().unwrap()),
            usize::from(folder == "plain"),
            "{folder}/ was typed"
        );
    }
    assert!(hidden.is_empty(), "not checked: {hidden:#?}");
}

/// Text output names every file from the working directory when files are named
/// that way, a script that belongs to a named skill included.
#[test]
fn test_text_output_names_the_files_of_a_skill_from_the_working_directory() {
    let skill = "---\nname: demo\ndescription: Use when testing\n---\nRun scripts/run.sh.\n";
    let temp_dir = tree(&[
        (".git/", ""),
        ("skills/demo/SKILL.md", skill),
        (
            "skills/demo/scripts/run.sh",
            "#!/bin/sh\nread -p 'ok? ' x\n",
        ),
    ]);
    let output = agnix()
        .current_dir(temp_dir.path().join("skills"))
        .arg("demo/SKILL.md")
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.lines().any(|line| line
            .replace('\\', "/")
            .starts_with("demo/scripts/run.sh:2:")),
        "{text}"
    );
}

/// KR-SK-002 compares a skill that `.kiro/skills` links to with its original,
/// so the way through the link has to survive a `..` before it.
#[cfg(unix)]
#[test]
fn test_parent_segments_keep_the_link_after_them() {
    use std::path::Path;

    let skill = "---\nname: demo\ndescription: Use when testing\n---\nRun it.\n";
    let temp_dir = tree(&[
        (".git/", ""),
        (".agents/skills/demo/SKILL.md", skill),
        (".kiro/skills/", ""),
        ("sub/", ""),
    ]);
    let root = temp_dir.path();
    std::os::unix::fs::symlink("../../.agents/skills/demo", root.join(".kiro/skills/demo"))
        .unwrap();
    let count = |cwd: &Path, up: &str| {
        let kiro = format!("{up}.kiro/skills/demo/SKILL.md");
        let agents = format!("{up}.agents/skills/demo/SKILL.md");
        diagnostics_for_rule(cwd, &[Path::new(&kiro), Path::new(&agents)], "KR-SK-002").len()
    };
    assert_eq!(count(root, ""), 1);
    assert_eq!(count(&root.join("sub"), "../"), 1);
}

/// `..` and a link above the project are two more ways to spell a path that
/// the patterns have to see from the root. Text and JSON output keep the path
/// as it was typed.
#[test]
fn test_config_patterns_do_not_depend_on_the_spelling_of_a_path() {
    let excluded = project_with_package("[files]\nexclude = [\"packages/a/CLAUDE.md\"]\n");
    let checked = project_with_package("tools = []\n");
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut spellings = vec![
        "../a/CLAUDE.md".to_string(),
        "./CLAUDE.md".to_string(),
        "../../packages/./a/CLAUDE.md".to_string(),
    ];
    #[cfg(unix)]
    let links = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    for (name, project) in [("excluded", &excluded), ("checked", &checked)] {
        std::os::unix::fs::symlink(project.path(), links.path().join(name)).unwrap();
    }
    #[cfg(unix)]
    spellings.push("LINK/packages/a/CLAUDE.md".to_string());

    for spelling in spellings {
        let run = |name: &str, project: &tempfile::TempDir, format: &str| {
            #[cfg(unix)]
            let link = links.path().join(name).display().to_string();
            #[cfg(not(unix))]
            let link = name.to_string();
            let file = spelling.replace("LINK", &link);
            let output = agnix()
                .current_dir(project.path().join("packages/a"))
                .args(["--format", format, &file])
                .output()
                .unwrap();
            (file, String::from_utf8(output.stdout).unwrap())
        };

        let (_, json) = run("excluded", &excluded, "json");
        assert!(!json.contains("XML-001"), "{spelling} is excluded: {json}");

        let (file, text) = run("checked", &checked, "text");
        assert!(
            text.contains(&format!("{file}:3:1")),
            "text shows {file}: {text}"
        );
        let (file, json) = run("checked", &checked, "json");
        assert!(
            json.contains(&format!("\"{file}\"")),
            "json shows {file}: {json}"
        );
        // A path through a link keeps its own spelling, also in reports.
        if spelling.starts_with("LINK") {
            continue;
        }
        let (_, github) = run("checked", &checked, "github");
        assert!(
            github.contains("file=packages/a/CLAUDE.md,"),
            "github shows the path from the root: {github}"
        );
    }
}

/// Code scanning and annotations place a finding by its path from the
/// repository root, whatever folder agnix was started in.
#[test]
fn test_sarif_and_github_paths_start_at_the_repository_root() {
    let temp_dir = project_with_package("tools = []\n");
    let root = temp_dir.path();

    let mut wrong = Vec::new();
    for (dir, file) in [("", "packages/a/CLAUDE.md"), ("packages/a", "CLAUDE.md")] {
        let run = |format: &str| {
            let output = agnix()
                .current_dir(root.join(dir))
                .args(["--format", format, file])
                .output()
                .unwrap();
            String::from_utf8(output.stdout).unwrap()
        };
        let sarif: serde_json::Value = serde_json::from_str(&run("sarif")).unwrap();
        let uri = &sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]
            ["uri"];
        if uri != "packages/a/CLAUDE.md" {
            wrong.push(format!("sarif from {dir:?}: {uri}"));
        }
        let github = run("github");
        if !github.contains("file=packages/a/CLAUDE.md,") {
            wrong.push(format!("github from {dir:?}: {github}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "reports must name packages/a/CLAUDE.md:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn kiro_same_scope_skill_collision_reports_the_shared_copy() {
    use std::{fs, path::Path};
    let temp = tempfile::tempdir().unwrap();
    let shared = Path::new(".agents/skills/review/SKILL.md");
    let native = Path::new(".kiro/skills/review/SKILL.md");
    for (path, body) in [
        (shared, "Shared instructions"),
        (native, "Native instructions"),
    ] {
        let path = temp.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            path,
            format!("---\nname: review\ndescription: Review changes\n---\n{body}\n"),
        )
        .unwrap();
    }
    let config = temp.path().join(".agnix.toml");
    let collisions = || diagnostics_for_rule(temp.path(), &[Path::new(".")], "AS-025");
    for (scope, pin, expected) in [
        ("tools = [\"kiro\"]", Some("3.7.0"), false),
        ("tools = [\"kiro\"]", Some("3.7.1"), true),
        ("target = \"Codex\"", None, false),
        ("target = \"Kiro\"", None, true),
        ("", None, true),
    ] {
        let pin = pin
            .map(|v| format!("[tool_versions]\nkiro = \"{v}\"\n"))
            .unwrap_or_default();
        fs::write(&config, format!("severity = \"Info\"\n{scope}\n{pin}")).unwrap();
        let rows = collisions();
        assert_eq!(rows.len(), usize::from(expected), "{scope} {pin}: {rows:?}");
        if expected {
            assert!(Path::new(rows[0]["file"].as_str().unwrap()).ends_with(shared));
            let message = rows[0]["message"].as_str().unwrap().replace('\\', "/");
            assert!(
                message.contains(".kiro/skills/review/SKILL.md")
                    && message.split_whitespace().any(|word| word == "kiro"),
                "{message}"
            );
        }
    }
    for excluded in [".kiro/**", ".agents/**"] {
        fs::write(
            &config,
            format!("severity = \"Info\"\ntools = [\"kiro\"]\n[[overrides]]\npaths = [\"{excluded}\"]\ndisabled_rules = [\"AS-025\"]\n"),
        )
        .unwrap();
        assert!(collisions().is_empty(), "{excluded}");
    }
    fs::write(&config, "severity = \"Info\"\ntools = [\"kiro\"]\n").unwrap();
    fs::copy(temp.path().join(native), temp.path().join(shared)).unwrap();
    assert!(collisions().is_empty());
}

#[test]
fn antigravity_absolute_collection_matches_relative_file_arguments() {
    use std::{fs, path::Path};
    let physical_parent = tempfile::tempdir().unwrap();
    // macOS temporary directories can be reached through a system symlink. Test this
    // on other Unix platforms too, while the alias inside the project stays distinct.
    #[cfg(unix)]
    let linked_parent = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let project_parent = {
        let alias = linked_parent.path().join("project-parent");
        std::os::unix::fs::symlink(physical_parent.path(), &alias).unwrap();
        alias
    };
    #[cfg(not(unix))]
    let project_parent = physical_parent.path().to_path_buf();
    let root_path = project_parent.join("workspace");
    fs::create_dir(&root_path).unwrap();
    let root = root_path.as_path();
    fs::create_dir(root.join(".agent")).unwrap();
    let collection = root.join("team");
    fs::write(
        root.join(".agent/skills.json"),
        serde_json::json!({"entries": [{"path": collection}]}).to_string(),
    )
    .unwrap();
    let old = Path::new("team/1.0.0/SKILL.md");
    let current = Path::new("team/2.0.0/SKILL.md");
    for path in [old, current] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            path,
            "---\ndescription: Review changes\n---\nReview the change.\n",
        )
        .unwrap();
    }
    for (pin, inactive) in [("1.5.20", false), ("1.5.22", true)] {
        fs::write(
            root.join(".agnix.toml"),
            format!("tools = [\"antigravity\"]\n[tool_versions]\nantigravity = \"{pin}\"\n"),
        )
        .unwrap();
        for args in [
            vec![old, current],
            vec![&root.join(old), &root.join(current)],
            vec![Path::new(".")],
        ] {
            let rows = diagnostics_for_rule(root, &args, "AS-002");
            assert_eq!(
                rows.len(),
                usize::from(inactive),
                "{pin} {args:?}: {rows:?}"
            );
            if inactive {
                assert!(Path::new(rows[0]["file"].as_str().unwrap()).ends_with(old));
            }
        }
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&collection, root.join("alias")).unwrap();
        let alias = Path::new("alias/1.0.0/SKILL.md");
        assert!(diagnostics_for_rule(root, &[alias], "AS-002").is_empty());
        std::os::unix::fs::symlink(root, root.join("mirror")).unwrap();
        for copied in [
            "mirror/team/1.0.0/SKILL.md",
            "mirror/mirror/team/1.0.0/SKILL.md",
        ] {
            assert!(
                diagnostics_for_rule(root, &[Path::new(copied)], "AS-002").is_empty(),
                "internal alias {copied} inherited the declaration"
            );
        }
    }
    #[cfg(unix)]
    {
        // Adding a differently named link outside the project must not enroll a
        // second collection under that name, even if it reaches the same files.
        let sibling = tempfile::tempdir().unwrap();
        let external = sibling.path().join("external");
        let same_name = sibling.path().join(root.file_name().unwrap());
        std::os::unix::fs::symlink(root, &external).unwrap();
        std::os::unix::fs::symlink(root, &same_name).unwrap();
        fs::write(
            root.join(".agnix.toml"),
            "tools = [\"antigravity\",\"codex\"]\n[tool_versions]\nantigravity = \"1.5.22\"\n",
        )
        .unwrap();
        assert!(diagnostics_for_rule(root, &[current], "AS-002").is_empty());
        for path in [
            "alias/2.0.0/SKILL.md",
            "mirror/team/2.0.0/SKILL.md",
            "mirror/mirror/team/2.0.0/SKILL.md",
        ] {
            assert_eq!(
                diagnostics_for_rule(root, &[Path::new(path)], "AS-002").len(),
                1,
                "{path}"
            );
        }
        for alias in [external.join(current), same_name.join(current)] {
            assert_eq!(
                diagnostics_for_rule(root, &[&alias], "AS-002").len(),
                1,
                "{alias:?}"
            );
        }
        fs::write(
            root.join(".agnix.toml"),
            "tools = [\"antigravity\"]\n[tool_versions]\nantigravity = \"1.5.22\"\n",
        )
        .unwrap();
    }
    #[cfg(unix)]
    {
        let shared = project_parent.join("shared");
        let physical_shared = physical_parent.path().join("shared");
        for version in ["1.0.0", "2.0.0"] {
            fs::create_dir_all(shared.join(version)).unwrap();
            fs::copy(root.join(current), shared.join(version).join("SKILL.md")).unwrap();
        }
        fs::write(
            root.join(".agnix.toml"),
            "tools = [\"antigravity\",\"codex\"]\n[tool_versions]\nantigravity = \"1.5.22\"\n",
        )
        .unwrap();
        fs::write(
            root.join(".agent/skills.json"),
            serde_json::json!({"entries":[{"path":shared}]}).to_string(),
        )
        .unwrap();
        let older = physical_shared.join("1.0.0/SKILL.md");
        let active = physical_shared.join("2.0.0/SKILL.md");
        let hits = diagnostics_for_rule(
            root,
            &[
                Path::new("--config"),
                &root.join(".agnix.toml"),
                &older,
                &active,
            ],
            "AS-002",
        );
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(Path::new(hits[0]["file"].as_str().unwrap()).ends_with("1.0.0/SKILL.md"));
        fs::write(
            root.join(".agnix.toml"),
            "tools = [\"antigravity\"]\n[tool_versions]\nantigravity = \"1.5.22\"\n",
        )
        .unwrap();
    }
    // A bare file argument has an empty lexical parent; a direct declaration
    // still names the directory the CLI is running in.
    let direct = root.join("SKILL.md");
    fs::write(
        &direct,
        "---\ndescription: Review changes\n---\nReview the change.\n",
    )
    .unwrap();
    fs::write(
        root.join(".agent/skills.json"),
        serde_json::json!({"entries":[{"path": direct}]}).to_string(),
    )
    .unwrap();
    assert!(diagnostics_for_rule(root, &[Path::new("SKILL.md")], "AS-002").is_empty());
}

#[test]
fn kiro_power_components_work_from_bare_manifest_arguments() {
    use std::{fs, path::Path};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("power");
    fs::create_dir(&root).unwrap();
    fs::write(root.join(".agnix.toml"), "tools = [\"kiro\"]\n").unwrap();
    fs::write(root.join("POWER.md"), "---\nname: sample\ndisplayName: Sample\ndescription: Sample power\nkeywords: [sample]\n---\n# Sample\n").unwrap();
    fs::write(root.join("mcp.json"), r#"{"mcpServers":{}}"#).unwrap();
    let power = Path::new("POWER.md");
    assert!(diagnostics_for_rule(&root, &[power], "KR-PW-004").is_empty());
    fs::write(root.join("mcp.json"), "{}").unwrap();
    let malformed = diagnostics_for_rule(&root, &[power], "KR-PW-004");
    assert_eq!(malformed.len(), 1);
    assert!(
        malformed[0]["message"]
            .as_str()
            .unwrap()
            .contains("mcpServers")
    );

    let plugin = Path::new("plugin.json");
    fs::write(root.join(plugin), r#"{"$schema":"https://agent-plugins.org/schemas/1.0.0/plugin.schema.json","name":"sample"}"#).unwrap();
    for name in ["one", "two"] {
        let dir = root.join("skills").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("SKILL.md"),
            "---\nname: same\ndescription: Review changes\n---\nReview the change.\n",
        )
        .unwrap();
    }
    for path in [plugin, root.join(plugin).as_path()] {
        let duplicates = diagnostics_for_rule(&root, &[path], "KR-PW-014");
        assert_eq!(duplicates.len(), 1, "{path:?}: {duplicates:?}");
        assert!(duplicates[0]["message"].as_str().unwrap().contains("same"));
    }
}

// Regression test for #1368: the workspace root was taken from the parent of
// the first path, so `CLAUDE.md`'s root-relative `@imports` were reported as
// CC-MEM-001 "escapes project root" whenever a file in a subdirectory was
// listed first. pre-commit passes matched files in sorted order, which puts
// `.claude/...` ahead of `CLAUDE.md`, so the same tree passed or failed
// depending on argument order.
#[test]
fn test_cli_multiple_paths_root_is_argument_order_independent() {
    let temp = tempfile::TempDir::new().unwrap();
    std::fs::create_dir_all(temp.path().join("docs")).unwrap();
    std::fs::create_dir_all(temp.path().join(".claude/skills/demo")).unwrap();
    std::fs::write(
        temp.path().join("CLAUDE.md"),
        "# Project\n\n@docs/guide.md\n",
    )
    .unwrap();
    std::fs::write(temp.path().join("docs/guide.md"), "# Guide\n").unwrap();
    std::fs::write(
        temp.path().join(".claude/skills/demo/SKILL.md"),
        "---\nname: demo\ndescription: Demo skill\n---\n\n# Demo\n",
    )
    .unwrap();

    let run = |first: &str, second: &str| -> serde_json::Value {
        let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("agnix");
        let output = cmd
            .current_dir(temp.path())
            .arg(first)
            .arg(second)
            .arg("--format")
            .arg("json")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        serde_json::from_str(&stdout)
            .unwrap_or_else(|_| panic!("expected JSON output, got: {stdout}"))
    };

    let claude_first = run("CLAUDE.md", ".claude/skills/demo/SKILL.md");
    let skill_first = run(".claude/skills/demo/SKILL.md", "CLAUDE.md");

    for (label, json) in [
        ("CLAUDE.md first", &claude_first),
        ("SKILL.md first", &skill_first),
    ] {
        let diagnostics = json["diagnostics"].as_array().unwrap();
        assert!(
            !diagnostics
                .iter()
                .any(|d| d["rule"].as_str() == Some("CC-MEM-001")),
            "@docs/guide.md exists inside the project, so CC-MEM-001 must not fire ({label}): {json}"
        );
    }

    assert_eq!(
        claude_first["diagnostics"], skill_first["diagnostics"],
        "diagnostics must not depend on the order the paths are passed in"
    );
}

// Regression for #1629: directory walks must retain the workspace root used
// by the import validator, including when several directories are passed.
#[test]
fn test_cli_nested_imports_use_workspace_root() {
    for (marker, directory) in [(".git", true), (".git", false), (".agnix.toml", false)] {
        let temp = tempfile::TempDir::new().unwrap();
        if directory {
            std::fs::create_dir(temp.path().join(marker)).unwrap();
        } else {
            std::fs::write(temp.path().join(marker), "").unwrap();
        }
        std::fs::create_dir_all(temp.path().join(".myplugin/commands")).unwrap();
        std::fs::write(
            temp.path().join(".myplugin/commands/command1.md"),
            "# Layer A\n",
        )
        .unwrap();
        for (dir, filename, content) in [
            (
                ".claude/commands/myplugin",
                "spec.md",
                "---\ndescription: wrapper\n---\n\n@.myplugin/commands/command1.md\n",
            ),
            (
                ".claude/skills/demo",
                "SKILL.md",
                "---\nname: demo\ndescription: Demo skill\n---\n\n@.myplugin/commands/command1.md\n",
            ),
        ] {
            std::fs::create_dir_all(temp.path().join(dir)).unwrap();
            std::fs::write(temp.path().join(dir).join(filename), content).unwrap();
            let file = format!("{dir}/{filename}");
            let nested_cwd = temp.path().join(dir);
            for (cwd, paths) in [
                (temp.path(), vec![dir]),
                (temp.path(), vec![dir, ".myplugin/commands"]),
                (temp.path(), vec![".myplugin/commands", dir]),
                (temp.path(), vec![file.as_str()]),
                (nested_cwd.as_path(), vec!["."]),
            ] {
                let output = assert_cmd::cargo::cargo_bin_cmd!("agnix")
                    .current_dir(cwd)
                    .args(["--format", "json"])
                    .arg("validate")
                    .args(&paths)
                    .output()
                    .unwrap();
                let json: serde_json::Value = serde_json::from_slice(&output.stdout)
                    .unwrap_or_else(|_| panic!("expected JSON output: {output:?}"));
                assert!(
                    !json["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| { matches!(d["rule"].as_str(), Some("REF-001" | "CC-MEM-001")) }),
                    "project import exists ({marker}, {paths:?}): {json}"
                );
                assert_eq!(
                    json["files_checked"].as_u64(),
                    Some(paths.len() as u64),
                    "the scan must stay limited to the requested paths: {json}"
                );
            }
        }
    }
}

// Watch mode clears the screen before each run. When that run cannot start, for
// example because the config being edited no longer parses, the reason is the
// only thing the user has to go on.
#[test]
fn test_cli_watch_shows_why_a_run_failed() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config = temp_dir.path().join(".agnix.toml");
    std::fs::write(temp_dir.path().join("CLAUDE.md"), "# Project\n").unwrap();
    std::fs::write(&config, "tools = []\n").unwrap();
    let watch = WatchRun::start(temp_dir.path());

    // The watcher starts right after the first run, so write until it reacts.
    let first_run = watch.wait_for("Validating:", 20);
    let reacted = (0..5).any(|_| {
        std::fs::write(&config, "tools = [\n").unwrap();
        watch.wait_for("Changes detected", 4)
    });
    let explained = watch.wait_for("Failed to parse config", 3);

    let log = watch.log();
    assert!(first_run && reacted, "watch mode must react, log: {log:?}");
    assert!(
        explained,
        "watch mode must print why the run failed, log: {log:?}"
    );
}

/// A config that loads can still hold a mistake, such as an unknown rule ID.
/// Watch mode reports it like a normal run does.
#[test]
fn test_cli_watch_shows_config_warnings() {
    let temp_dir = tempfile::tempdir().unwrap();
    std::fs::write(temp_dir.path().join("CLAUDE.md"), "# Project\n").unwrap();
    std::fs::write(
        temp_dir.path().join(".agnix.toml"),
        "[rules]\ndisabled_rules = [\"NOPE-001\"]\n",
    )
    .unwrap();

    agnix()
        .current_dir(temp_dir.path())
        .arg(".")
        .assert()
        .stderr(predicate::str::contains("NOPE-001"));

    let watch = WatchRun::start(temp_dir.path());
    let first_run = watch.wait_for("Validating:", 20);
    let log = watch.log();
    assert!(first_run, "watch mode must run, log: {log:?}");
    assert!(
        log.contains("NOPE-001"),
        "watch mode must print config warnings, log: {log:?}"
    );
}

/// `agnix --watch .` in `root`, with both outputs in one log. Stops on drop.
struct WatchRun {
    child: std::process::Child,
    log_dir: tempfile::TempDir,
}

impl WatchRun {
    fn start(root: &std::path::Path) -> Self {
        let log_dir = tempfile::tempdir().unwrap();
        let log = std::fs::File::create(log_dir.path().join("watch.log")).unwrap();
        let child = std::process::Command::new(env!("CARGO_BIN_EXE_agnix"))
            .current_dir(root)
            .args(["--watch", "."])
            .stdin(std::process::Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .spawn()
            .unwrap();
        Self { child, log_dir }
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.log_dir.path().join("watch.log")).unwrap()
    }

    fn wait_for(&self, text: &str, seconds: u64) -> bool {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
        loop {
            let seen = self.log().contains(text);
            if seen || std::time::Instant::now() > deadline {
                return seen;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

impl Drop for WatchRun {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// --watch with more than one path should be rejected with the localized error,
// not silently pick one. Ensures we don't regress the ergonomics when someone
// combines --watch with a pre-commit style invocation.
#[test]
fn test_cli_watch_rejects_multiple_paths() {
    let f1 = workspace_path("tests/fixtures/valid/skills/code-review/SKILL.md");
    let f2 = workspace_path("tests/fixtures/valid/skills/deploy-prod/SKILL.md");

    let mut cmd = agnix();
    cmd.arg("--watch")
        .arg(f1.to_str().unwrap())
        .arg(f2.to_str().unwrap())
        .assert()
        .failure()
        .stderr(predicate::str::contains("single path"));
}

// Passing more files than `--max-files` should surface the same TooManyFiles
// error the full project walk emits, so a long pre-commit file list can't
// bypass the DoS guard.
#[test]
fn test_cli_multiple_paths_respect_max_files_limit() {
    let f1 = workspace_path("tests/fixtures/valid/skills/code-review/SKILL.md");
    let f2 = workspace_path("tests/fixtures/valid/skills/deploy-prod/SKILL.md");
    let f3 = workspace_path("tests/fixtures/valid/skills/with-model/SKILL.md");

    let (mut cmd, _config) = fixtures_agnix();
    cmd.arg("--max-files")
        .arg("1")
        .arg(f1.to_str().unwrap())
        .arg(f2.to_str().unwrap())
        .arg(f3.to_str().unwrap())
        .assert()
        .failure()
        .stderr(predicate::str::contains("Too many files"));
}

// ============================================================================
// `agnix tools` Command Integration Tests (Issue #717 Part 2)
// ============================================================================
//
// Full flow: agnix tools check / detect. The binary-resolution side of the
// logic (actually calling `claude --version` etc.) isn't exercised here - the
// test harness can't assume any specific CLIs are installed. Instead we
// verify the subcommand surface (help text, exit codes with/without --strict
// when nothing is configured) and the TOML-rewriting behavior via --write
// through the public CLI surface.

#[test]
fn test_tools_check_help_lists_strict_flag() {
    agnix()
        .arg("tools")
        .arg("check")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("--strict"));
}

#[test]
fn test_tools_detect_help_lists_write_flag() {
    agnix()
        .arg("tools")
        .arg("detect")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("--write"));
}

#[test]
fn test_tools_top_level_help_lists_subcommands() {
    agnix()
        .arg("tools")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("check"))
        .stdout(predicate::str::contains("detect"));
}

#[test]
fn test_tools_check_exits_zero_when_no_versions_pinned() {
    // With nothing pinned in .agnix.toml, `check` has nothing to drift
    // against - outcome is all Unpinned/Neither, no issues. Regardless
    // of whether any CLI is on PATH, exit should be 0.
    let temp_dir = tempfile::tempdir().unwrap();
    agnix()
        .current_dir(temp_dir.path())
        .arg("tools")
        .arg("check")
        .assert()
        .success();
}

#[test]
fn test_tools_check_strict_fails_on_missing_cli() {
    // Pin a made-up version for a tool whose real CLI we can assert is
    // not on PATH. The `claude_code` pin creates a [missing] outcome
    // (since no "claude" binary is available on CI runners by default),
    // and --strict should convert that to a non-zero exit.
    //
    // Guard: skip the assertion when `claude` IS unexpectedly on PATH
    // (some dev machines have it installed). In that case the test
    // degrades to `success()` which is still a valid behavior
    // assertion for that environment.
    let temp_dir = tempfile::tempdir().unwrap();
    std::fs::write(
        temp_dir.path().join(".agnix.toml"),
        "[tool_versions]\nclaude_code = \"0.0.0-test\"\n",
    )
    .unwrap();

    let claude_on_path = std::process::Command::new("claude")
        .arg("--version")
        .output()
        .is_ok();
    if claude_on_path {
        // Can't reliably assert failure path - actual drift behavior
        // is covered by unit tests. Just verify the command executes
        // (exit code depends on whether the installed version happens
        // to match our "0.0.0-test" pin, which is vanishingly unlikely
        // but not guaranteed). `.get_output()` is the `assert_cmd`
        // idiom for "run and consume" without asserting success/fail.
        let _ = agnix()
            .current_dir(temp_dir.path())
            .arg("tools")
            .arg("check")
            .arg("--strict")
            .output();
    } else {
        agnix()
            .current_dir(temp_dir.path())
            .arg("tools")
            .arg("check")
            .arg("--strict")
            .assert()
            .failure();
    }
}

#[test]
fn test_tools_detect_succeeds_with_or_without_tools_on_path() {
    // `detect --write` exits 0 whether or not any supported CLI is on
    // PATH. When nothing is detected, the command prints a hint and
    // returns early without writing anything. When something IS
    // detected, it writes the [tool_versions] section. Either way,
    // exit code is 0.
    //
    // We deliberately don't assert on the file: whether it's created
    // depends entirely on the test runner's PATH, which we can't
    // guarantee across CI machines. The exit-code contract is what
    // this test pins.
    let temp_dir = tempfile::tempdir().unwrap();
    agnix()
        .current_dir(temp_dir.path())
        .arg("tools")
        .arg("detect")
        .arg("--write")
        .assert()
        .success();
}
