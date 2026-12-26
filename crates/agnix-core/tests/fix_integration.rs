//! End-to-end fix application and integration tests
//!
//! This module tests the full pipeline: validate -> collect fixes -> apply -> re-validate.
//! It covers:
//! - E2E fix roundtrips for multiple rules (AS-005, AS-006, PE-005, XML-003, etc.)
//! - Fix safety flag correctness (safe vs unsafe)
//! - Fix determinism (same input -> same output)
//! - Fix ordering with MockFileSystem integration
//! - Safe-only filtering

use agnix_core::{
    Diagnostic, FileSystem, FileType, Fix, LintConfig, MockFileSystem, ValidatorRegistry,
    apply_fixes_with_fs,
};
use std::path::Path;
use std::sync::Arc;

// ============================================================================
// Shared Helper
// ============================================================================

/// Validate content, apply fixes for `target_rule`, re-validate, and assert the
/// target rule no longer fires. This is a rule-specific fix test, not a full
/// resolution test (other rules may still fire after fixing).
fn assert_fix_resolves(file_type: FileType, path: &Path, content: &str, target_rule: &str) {
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(file_type);

    // Step 1: Validate and collect diagnostics
    let mut all_diags = Vec::new();
    for v in validators {
        all_diags.extend(v.validate(path, content, &config));
    }

    // Step 2: Filter to target rule and verify it has fixes
    let target_diags: Vec<_> = all_diags.iter().filter(|d| d.rule == target_rule).collect();
    assert!(
        !target_diags.is_empty(),
        "Expected at least one {} diagnostic, got none. All diagnostics: {:?}",
        target_rule,
        all_diags.iter().map(|d| &d.rule).collect::<Vec<_>>()
    );
    assert!(
        target_diags.iter().any(|d| d.has_fixes()),
        "Expected {} to have fixes",
        target_rule
    );

    // Step 3: Build diagnostics for fix application (need owned Diagnostic with file path)
    let fix_diags: Vec<Diagnostic> = all_diags
        .iter()
        .filter(|d| d.rule == target_rule && d.has_fixes())
        .map(|d| {
            let mut cloned = d.clone();
            cloned.file = path.to_path_buf();
            cloned
        })
        .collect();

    // Step 4: Apply fixes via MockFileSystem
    let mock_fs = Arc::new(MockFileSystem::new());
    mock_fs.add_file(path, content);
    let fs_clone: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
    let results = apply_fixes_with_fs(&fix_diags, false, false, Some(fs_clone)).unwrap();
    assert!(
        !results.is_empty(),
        "Expected fixes to be applied for {}",
        target_rule
    );

    // Step 5: Get fixed content
    let fixed_content = mock_fs.read_to_string(path).unwrap();
    assert_ne!(
        fixed_content, content,
        "Fix should have changed the content for {}",
        target_rule
    );

    // Step 6: Re-validate and assert target rule is gone
    let mut re_diags = Vec::new();
    for v in validators {
        re_diags.extend(v.validate(path, &fixed_content, &config));
    }
    let remaining: Vec<_> = re_diags.iter().filter(|d| d.rule == target_rule).collect();
    assert!(
        remaining.is_empty(),
        "After fix, {} should not fire. Got {} remaining diagnostics. Fixed content:\n{}",
        target_rule,
        remaining.len(),
        fixed_content
    );
}

// ============================================================================
// E2E Pipeline Tests
// ============================================================================

#[test]
fn test_e2e_as_005_fix_trims_leading_trailing_hyphens() {
    let content = "---\nname: -my-skill-\ndescription: A test skill\n---\nBody content";
    assert_fix_resolves(FileType::Skill, Path::new("SKILL.md"), content, "AS-005");
}

#[test]
fn test_e2e_as_006_fix_collapses_consecutive_hyphens() {
    let content = "---\nname: my--skill\ndescription: A test skill\n---\nBody content";
    assert_fix_resolves(FileType::Skill, Path::new("SKILL.md"), content, "AS-006");
}

#[test]
fn test_e2e_pe_005_fix_removes_generic_instruction() {
    // PE-005 offers the deletion only for a line made of generic phrases;
    // "concise" is a response-length instruction, so it is not used here.
    let content = "# Project\n\nBe helpful and accurate.\n\n## Details\nActual content.";
    assert_fix_resolves(
        FileType::ClaudeMd,
        Path::new("CLAUDE.md"),
        content,
        "PE-005",
    );
}

#[test]
fn test_e2e_xml_003_fix_removes_orphan_tag() {
    let content =
        "---\nname: test-skill\ndescription: A test skill\n---\nSome text\n</example>\nMore text";
    assert_fix_resolves(FileType::Skill, Path::new("SKILL.md"), content, "XML-003");
}

#[test]
fn test_e2e_cc_hk_001_fix_corrects_event_name() {
    // "pretooluse" is a case-insensitive match for "PreToolUse"
    let content = r#"{
    "hooks": {
        "pretooluse": [
            {
                "matcher": "Bash",
                "hooks": [
                    { "type": "command", "command": "echo test", "timeout": 30 }
                ]
            }
        ]
    }
}"#;
    assert_fix_resolves(
        FileType::Hooks,
        Path::new("settings.json"),
        content,
        "CC-HK-001",
    );
}

#[test]
fn test_e2e_cc_hk_011_fix_timeout_range() {
    let content = r#"{
    "hooks": {
        "PreToolUse": [
            {
                "matcher": "Bash",
                "hooks": [
                    { "type": "command", "command": "echo test", "timeout": -5 }
                ]
            }
        ]
    }
}"#;
    assert_fix_resolves(
        FileType::Hooks,
        Path::new("settings.json"),
        content,
        "CC-HK-011",
    );
}

#[test]
fn test_e2e_mcp_011_fix_transport_case() {
    // "Stdio" has incorrect casing (should be lowercase "stdio")
    let content = r#"{
    "mcpServers": {
        "my-server": {
            "type": "Stdio",
            "command": "node"
        }
    }
}"#;
    assert_fix_resolves(
        FileType::Mcp,
        Path::new("test.mcp.json"),
        content,
        "MCP-011",
    );
}

#[test]
fn test_e2e_as_004_fix_name_format() {
    let content = "---\nname: My Skill Name\ndescription: A test skill\n---\nBody content";
    assert_fix_resolves(FileType::Skill, Path::new("SKILL.md"), content, "AS-004");
}

#[test]
fn test_e2e_multi_fix_same_file() {
    // Content with violations at different byte ranges:
    // - AS-005 on the name field (leading/trailing hyphens)
    // - XML-003 orphan closing tag in the body
    // These target non-overlapping regions so both fixes should apply.
    let content =
        "---\nname: -my-skill-\ndescription: A test skill\n---\nSome text\n</orphan>\nMore text";
    let path = Path::new("SKILL.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::Skill);

    // Step 1: Validate
    let mut all_diags = Vec::new();
    for v in validators {
        all_diags.extend(v.validate(path, content, &config));
    }

    // Verify both rules fire
    let as_005: Vec<_> = all_diags.iter().filter(|d| d.rule == "AS-005").collect();
    let xml_003: Vec<_> = all_diags.iter().filter(|d| d.rule == "XML-003").collect();
    assert!(!as_005.is_empty(), "Expected AS-005 diagnostic");
    assert!(!xml_003.is_empty(), "Expected XML-003 diagnostic");

    // Step 2: Collect ALL diagnostics with fixes (both rules)
    let fix_diags: Vec<Diagnostic> = all_diags
        .iter()
        .filter(|d| (d.rule == "AS-005" || d.rule == "XML-003") && d.has_fixes())
        .map(|d| {
            let mut cloned = d.clone();
            cloned.file = path.to_path_buf();
            cloned
        })
        .collect();

    // Step 3: Apply all fixes
    let mock_fs = Arc::new(MockFileSystem::new());
    mock_fs.add_file(path, content);
    let fs_clone: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
    let results = apply_fixes_with_fs(&fix_diags, false, false, Some(fs_clone)).unwrap();
    assert!(!results.is_empty(), "Expected fixes to be applied");

    // Step 4: Re-validate
    let fixed_content = mock_fs.read_to_string(path).unwrap();
    let mut re_diags = Vec::new();
    for v in validators {
        re_diags.extend(v.validate(path, &fixed_content, &config));
    }

    // Both violations should be resolved
    let remaining_005: Vec<_> = re_diags.iter().filter(|d| d.rule == "AS-005").collect();
    let remaining_003: Vec<_> = re_diags.iter().filter(|d| d.rule == "XML-003").collect();
    assert!(
        remaining_005.is_empty(),
        "AS-005 should not fire after fix. Fixed content:\n{}",
        fixed_content
    );
    assert!(
        remaining_003.is_empty(),
        "XML-003 should not fire after fix. Fixed content:\n{}",
        fixed_content
    );
}

// ============================================================================
// Fix Safety Flag Tests
// ============================================================================

#[test]
fn test_safe_fix_deterministic_as_005() {
    let content = "---\nname: -my-skill-\ndescription: A test skill\n---\nBody content";
    let path = Path::new("SKILL.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::Skill);

    let mut reference_fix: Option<Fix> = None;
    for _ in 0..3 {
        let mut diags = Vec::new();
        for v in validators {
            diags.extend(v.validate(path, content, &config));
        }
        let as_005: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "AS-005" && d.has_fixes())
            .collect();
        assert!(!as_005.is_empty());
        let fix = &as_005[0].fixes[0];

        if let Some(ref prev) = reference_fix {
            assert_eq!(
                prev.start_byte, fix.start_byte,
                "start_byte must be deterministic"
            );
            assert_eq!(
                prev.end_byte, fix.end_byte,
                "end_byte must be deterministic"
            );
            assert_eq!(
                prev.replacement, fix.replacement,
                "replacement must be deterministic"
            );
            assert_eq!(prev.safe, fix.safe, "safe flag must be deterministic");
        } else {
            reference_fix = Some(fix.clone());
        }
    }
}

#[test]
fn test_safe_fix_deterministic_as_006() {
    let content = "---\nname: my--skill\ndescription: A test skill\n---\nBody content";
    let path = Path::new("SKILL.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::Skill);

    let mut reference_fix: Option<Fix> = None;
    for _ in 0..3 {
        let mut diags = Vec::new();
        for v in validators {
            diags.extend(v.validate(path, content, &config));
        }
        let as_006: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "AS-006" && d.has_fixes())
            .collect();
        assert!(!as_006.is_empty());
        let fix = &as_006[0].fixes[0];

        if let Some(ref prev) = reference_fix {
            assert_eq!(
                prev.start_byte, fix.start_byte,
                "start_byte must be deterministic"
            );
            assert_eq!(
                prev.end_byte, fix.end_byte,
                "end_byte must be deterministic"
            );
            assert_eq!(
                prev.replacement, fix.replacement,
                "replacement must be deterministic"
            );
            assert_eq!(prev.safe, fix.safe, "safe flag must be deterministic");
        } else {
            reference_fix = Some(fix.clone());
        }
    }
}

#[test]
fn test_unsafe_fix_correctly_marked_xml_001() {
    // Unclosed tag should produce an unsafe fix
    let content = "<example>test content";
    let path = Path::new("test.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    // XML validator runs on Skill files (among others)
    let validators = registry.validators_for(FileType::Skill);

    let mut diags = Vec::new();
    for v in validators {
        diags.extend(v.validate(path, content, &config));
    }
    let xml_001: Vec<_> = diags
        .iter()
        .filter(|d| d.rule == "XML-001" && d.has_fixes())
        .collect();
    assert!(!xml_001.is_empty(), "Expected XML-001 diagnostic with fix");
    assert!(!xml_001[0].fixes[0].safe, "XML-001 fix should be unsafe");
}

#[test]
fn test_xml_markdown_literals_do_not_generate_diagnostics_or_fixes() {
    let content = "# Notes\n\n<!-- e.g. build reputation in <field> -->\n\n\
        - Draft a post about \\<one of the trends\\>\n\
        - Ask \\<name> first\n\n\
        The pin is `plugin <key in\n\
        installed_plugins.json>`, `cmd <version command>`, or `none`.\n";
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let diagnostics =
        agnix_core::validate_content(Path::new("CLAUDE.md"), content, &config, &registry);
    assert!(
        diagnostics.iter().all(|d| !d.rule.starts_with("XML-")),
        "Markdown literals must not generate XML diagnostics or unsafe fixes: {diagnostics:?}"
    );
    for content in [
        "<!-- unclosed block comment\n<hidden>",
        r"\<hidden> \</hidden>",
        r"\\\<hidden>",
        "`<hidden>\ntext` <real></real>",
        "<!-- <hidden> --> <real></real>",
    ] {
        assert!(
            agnix_core::validate_content(Path::new("CLAUDE.md"), content, &config, &registry)
                .iter()
                .all(|d| !d.rule.starts_with("XML-")),
            "content: {content:?}"
        );
    }
}

/// A tag named like a generic type parameter (`<Context>`, `<list>`) is still a
/// tag when the file closes it. Only the opening tag was dropped, so the
/// closing one looked unmatched and the unsafe fix deleted or renamed it.
#[test]
fn test_xml_balanced_tags_named_like_types_are_left_alone() {
    let path = Path::new("CLAUDE.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    // Findings, and the file after every XML fix, unsafe ones included.
    let run = |content: &str| -> (Vec<String>, String) {
        let diagnostics: Vec<Diagnostic> =
            agnix_core::validate_content(path, content, &config, &registry)
                .into_iter()
                .filter(|d| d.rule.starts_with("XML-"))
                .collect();
        let mock_fs = Arc::new(MockFileSystem::new());
        mock_fs.add_file(path, content);
        let fs: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
        apply_fixes_with_fs(&diagnostics, false, false, Some(fs)).unwrap();
        (
            diagnostics.into_iter().map(|d| d.rule).collect(),
            mock_fs.read_to_string(path).unwrap(),
        )
    };

    let prose = "# Types\n\nReturns Vec<Item> or list<string>.\n";
    assert_eq!(run(prose), (vec![], prose.to_string()));
    let pair = "# Prompt\n\n<context>\nA repo.\n</context>\n";
    assert_eq!(run(pair), (vec![], pair.to_string()));
    let orphan = "# Prompt\n\nA repo.\n</context>\n";
    assert_eq!(run(orphan).0, ["XML-003"]);
    // Next to a tag that is really unclosed, the path is still only text.
    // The same name can be closed in another place.
    for (before, after) in [
        ("<example>\n", ""),
        ("Run ssh <host> now.\n", "<host>a</host>\n"),
    ] {
        let path = "In lib/features/<feature>/data.\n";
        let without_path = format!("<feature>\n{before}</feature>\n{after}");
        let with_path = format!("<feature>\n{before}{path}</feature>\n{after}");
        assert_eq!(run(&with_path).0, run(&without_path).0, "{with_path}");
    }

    let damaged: Vec<_> = [
        "# Prompt\n\n<Context>\nA repo.\n</Context>\n",
        "# Prompt\n\n<list>\none\n</list>\n",
        "# Prompt\n\n<example>\n<Output>done</Output>\n</example>\n",
        "# Prompt\n\nUse <file>/etc/hosts</file>.\n",
        "<feature>\nFiles are in lib/features/<feature>/data.\n</feature>\n",
        "<feature>\nRun ssh <host> now.\nFiles are in lib/features/<feature>/data.\n</feature>\n",
        "<name>\nuse <id> then src/<name>/x\n</name>\n",
        "<path>\n<step>\n<path>/etc/hosts</path>\n</step>\n</path>\n",
        "<path>\n<path>/etc/hosts</path>\n</path>\n",
        "# Prompt\n\n<Context>\n\u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{1f600} Vec<Context>\n</Context>\n",
    ]
    .into_iter()
    .map(|content| (content, run(content)))
    .filter(|(content, (rules, fixed))| !rules.is_empty() || fixed != content)
    .collect();
    assert!(
        damaged.is_empty(),
        "balanced files, their findings and the file after --fix-unsafe: {damaged:#?}"
    );
}

#[test]
#[cfg(feature = "filesystem")]
fn test_xml_comment_exclusion_preserves_cross_platform_comment_guards() {
    let cases = [
        (
            "# Config\n\n<!-- Claude Code Specific <hidden> -->\n\
             - type: Notification\n  command: notify-send\n\n\
             <!-- General Settings <also-hidden> -->\n\
             `agent: code-reviewer\n<code-tag>`\nagent: reviewer\n",
            10,
        ),
        (
            "# Config\n\n`<!-- Claude Code Specific <hidden> -->\n\
             wrapped`\n- type: Notification\n  command: notify-send\n",
            5,
        ),
    ];
    for (content, unguarded_line) in cases {
        let project = tempfile::TempDir::new().unwrap();
        std::fs::write(project.path().join("AGENTS.md"), content).unwrap();
        let result = agnix_core::validate_project(project.path(), &LintConfig::default()).unwrap();
        assert!(
            result
                .diagnostics
                .iter()
                .all(|d| !d.rule.starts_with("XML-")),
            "Hidden comment/code tags must not produce XML diagnostics: {:?}",
            result.diagnostics
        );
        let platform: Vec<_> = result
            .diagnostics
            .iter()
            .filter(|d| d.rule == "XP-001")
            .collect();
        assert_eq!(
            platform.len(),
            1,
            "content: {content:?}; diagnostics: {platform:?}"
        );
        assert_eq!(platform[0].line, unguarded_line);
    }
}

#[test]
fn test_xml_markdown_skipping_preserves_real_tag_diagnostics() {
    // `<real>body` runs straight into content, so it reads as a structural tag
    // rather than a prose placeholder like `run <host> now`.
    let cases = [
        ("<!-- <hidden> --> <real>body", "XML-001", "<real>"),
        ("<!-->\n<real>body", "XML-001", "<real>"),
        ("<!--->\n<real>body", "XML-001", "<real>"),
        ("<!-- <hidden>\n```\n-->\n<real>body", "XML-001", "<real>"),
        ("prefix <!-- <hidden>\n--> <real>body", "XML-001", "<real>"),
        ("prefix <!-- <real>body\n\n-->", "XML-001", "<real>"),
        ("`<hidden>\ntext` <real>body", "XML-001", "<real>"),
        ("``<hidden> `\ntext`` <real>body", "XML-001", "<real>"),
        ("`<!-- <hidden>` <real>body", "XML-001", "<real>"),
        ("`unmatched\n\n<real>body `", "XML-001", "<real>"),
        ("`unmatched\n```\n`\n```\n<real>body", "XML-001", "<real>"),
        ("`unmatched\n# <real>body `", "XML-001", "<real>"),
        ("`unmatched\n- <real>body `", "XML-001", "<real>"),
        (r"\\<real>body", "XML-001", "<real>"),
        (r"\`<real>body", "XML-001", "<real>"),
        (r"\\</real>", "XML-003", "</real>"),
        ("<!-- <hidden> -->\n</real>", "XML-003", "</real>"),
    ];
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    for (content, rule, tag) in cases {
        let diagnostics =
            agnix_core::validate_content(Path::new("CLAUDE.md"), content, &config, &registry);
        let xml: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule.starts_with("XML-"))
            .collect();
        assert_eq!(xml.len(), 1, "content: {content:?}; diagnostics: {xml:?}");
        assert_eq!(xml[0].rule, rule, "content: {content:?}");
        let offset = content.find(tag).unwrap();
        let prefix = &content[..offset];
        assert_eq!(
            xml[0].line,
            prefix.bytes().filter(|&b| b == b'\n').count() + 1
        );
        assert_eq!(
            xml[0].column,
            prefix
                .rfind('\n')
                .map_or(offset + 1, |newline| offset - newline)
        );
    }
}

#[test]
fn test_xml_fix_after_multiline_literals_preserves_original_bytes() {
    let content = "<!-- <hidden>\né -->\n`<ignored>\nwrapped` \\<escaped>\n<real>é";
    let path = Path::new("CLAUDE.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let diagnostics = agnix_core::validate_content(path, content, &config, &registry);
    let xml: Vec<_> = diagnostics
        .into_iter()
        .filter(|d| d.rule.starts_with("XML-"))
        .collect();
    assert_eq!(xml.len(), 1);
    assert_eq!(xml[0].rule, "XML-001");
    assert_eq!((xml[0].line, xml[0].column), (5, 1));
    assert_eq!(xml[0].fixes[0].start_byte, content.len());
    assert_eq!(xml[0].fixes[0].end_byte, content.len());

    let fs = Arc::new(MockFileSystem::new());
    fs.add_file(path, content);
    apply_fixes_with_fs(&xml, false, false, Some(fs.clone())).unwrap();
    let fixed = fs.read_to_string(path).unwrap();
    assert_eq!(fixed, format!("{content}</real>"));
    assert!(
        agnix_core::validate_content(path, &fixed, &config, &registry)
            .iter()
            .all(|d| !d.rule.starts_with("XML-"))
    );
}

#[test]
fn test_unsafe_fix_correctly_marked_xml_003() {
    // Orphan closing tag should produce an unsafe fix
    let content = "</orphan>";
    let path = Path::new("test.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::Skill);

    let mut diags = Vec::new();
    for v in validators {
        diags.extend(v.validate(path, content, &config));
    }
    let xml_003: Vec<_> = diags
        .iter()
        .filter(|d| d.rule == "XML-003" && d.has_fixes())
        .collect();
    assert!(!xml_003.is_empty(), "Expected XML-003 diagnostic with fix");
    assert!(!xml_003[0].fixes[0].safe, "XML-003 fix should be unsafe");
}

#[test]
fn test_pe_005_fix_is_safe() {
    // A line with only generic phrases; "concise" would make the line keep a
    // real instruction, and then no deletion is offered.
    let content = "Be helpful and accurate.";
    let path = Path::new("CLAUDE.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::ClaudeMd);

    let mut diags = Vec::new();
    for v in validators {
        diags.extend(v.validate(path, content, &config));
    }
    let mem_005: Vec<_> = diags
        .iter()
        .filter(|d| d.rule == "PE-005" && d.has_fixes())
        .collect();
    assert!(!mem_005.is_empty(), "Expected PE-005 diagnostic with fix");
    assert!(
        !mem_005[0].fixes[0].safe,
        "PE-005 fix should be unsafe (content deletion needs review)"
    );
}

#[test]
fn test_safe_only_filter_skips_unsafe() {
    // Create content that has both safe and unsafe fixes
    // XML-001 produces unsafe fix, so we use a skill file with both name issue (safe) and XML (unsafe)
    let content = "---\nname: -my-skill-\ndescription: A test skill\n---\n<example>unclosed tag";
    let path = Path::new("SKILL.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::Skill);

    let mut all_diags = Vec::new();
    for v in validators {
        all_diags.extend(v.validate(path, content, &config));
    }

    // Verify we have both safe and unsafe fixes
    let all_fix_diags: Vec<Diagnostic> = all_diags
        .iter()
        .filter(|d| d.has_fixes())
        .map(|d| {
            let mut cloned = d.clone();
            cloned.file = path.to_path_buf();
            cloned
        })
        .collect();

    let has_safe = all_fix_diags.iter().any(|d| d.fixes.iter().any(|f| f.safe));
    let has_unsafe = all_fix_diags
        .iter()
        .any(|d| d.fixes.iter().any(|f| !f.safe));
    assert!(has_safe, "Expected at least one safe fix");
    assert!(has_unsafe, "Expected at least one unsafe fix");

    // Apply with safe_only=true
    let mock_fs = Arc::new(MockFileSystem::new());
    mock_fs.add_file(path, content);
    let fs_clone: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
    let results = apply_fixes_with_fs(&all_fix_diags, false, true, Some(fs_clone)).unwrap();

    // Verify that fixes were applied
    assert!(
        !results.is_empty(),
        "Expected some safe fixes to be applied"
    );

    // Verify the fixed content still has unclosed XML (unsafe fix was skipped)
    let fixed_content = mock_fs.read_to_string(path).unwrap();

    // Re-validate: XML-001 should still fire (unsafe fix was skipped)
    let mut re_diags = Vec::new();
    for v in validators {
        re_diags.extend(v.validate(path, &fixed_content, &config));
    }
    let remaining_xml: Vec<_> = re_diags.iter().filter(|d| d.rule == "XML-001").collect();
    assert!(
        !remaining_xml.is_empty(),
        "XML-001 should still fire when safe_only=true (unsafe fix skipped)"
    );
}

#[test]
fn test_all_fixes_filter_applies_both() {
    // Same content as above but with safe_only=false
    let content = "---\nname: -my-skill-\ndescription: A test skill\n---\n<example>unclosed tag";
    let path = Path::new("SKILL.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::Skill);

    let mut all_diags = Vec::new();
    for v in validators {
        all_diags.extend(v.validate(path, content, &config));
    }

    let all_fix_diags: Vec<Diagnostic> = all_diags
        .iter()
        .filter(|d| d.has_fixes())
        .map(|d| {
            let mut cloned = d.clone();
            cloned.file = path.to_path_buf();
            cloned
        })
        .collect();

    // Apply with safe_only=false (all fixes)
    let mock_fs = Arc::new(MockFileSystem::new());
    mock_fs.add_file(path, content);
    let fs_clone: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
    let results = apply_fixes_with_fs(&all_fix_diags, false, false, Some(fs_clone)).unwrap();
    assert!(!results.is_empty(), "Expected fixes to be applied");

    let fixed_content = mock_fs.read_to_string(path).unwrap();

    // The fixed content should have the closing tag appended (XML-001 fix)
    assert!(
        fixed_content.contains("</example>"),
        "Expected closing tag to be added when safe_only=false. Got:\n{}",
        fixed_content
    );
}

#[test]
fn test_fix_is_insertion_is_deletion_helpers() {
    // Insertion: start == end, non-empty replacement
    let insertion = Fix::insert(5, "hello", "Add word", true);
    assert!(insertion.is_insertion());
    assert!(!insertion.is_deletion());

    // Deletion: empty replacement, start < end
    let deletion = Fix::delete(5, 10, "Remove word", true);
    assert!(deletion.is_deletion());
    assert!(!deletion.is_insertion());

    // Replacement: start != end, non-empty replacement
    let replacement = Fix::replace(5, 10, "world", "Replace word", true);
    assert!(!replacement.is_insertion());
    assert!(!replacement.is_deletion());
}

// ============================================================================
// Fix Ordering Integration Tests
// ============================================================================

#[test]
fn test_ordering_multiple_diagnostics_same_file() {
    // Create 3 diagnostics for the same file with fixes at different positions
    let content = "aaaaa_____bbbbb_____ccccc_____";
    let path = Path::new("/test.md");

    let diags =
        vec![
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-001", "Fix at 20")
                .with_fix(Fix::replace(20, 25, "CCCCC", "Fix third", true)),
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-002", "Fix at 10")
                .with_fix(Fix::replace(10, 15, "BBBBB", "Fix second", true)),
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-003", "Fix at 0")
                .with_fix(Fix::replace(0, 5, "AAAAA", "Fix first", true)),
        ];

    let mock_fs = Arc::new(MockFileSystem::new());
    mock_fs.add_file("/test.md", content);
    let fs_clone: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
    let results = apply_fixes_with_fs(&diags, false, false, Some(fs_clone)).unwrap();

    assert_eq!(results.len(), 1);
    let fixed = &results[0].fixed;
    assert_eq!(fixed, "AAAAA_____BBBBB_____CCCCC_____");
}

#[test]
fn test_ordering_overlapping_fixes_skipped() {
    // 3 diagnostics: fix at 10-14, fix at 6-12 (overlaps with first), fix at 0-4
    let content = "0123456789abcdef0123456789";
    let path = Path::new("/test.md");

    let diags =
        vec![
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-001", "Fix at 10")
                .with_fix(Fix::replace(10, 14, "XX", "Fix at 10-14", true)),
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-002", "Fix at 6")
                .with_fix(Fix::replace(6, 12, "YY", "Fix at 6-12 (overlaps)", true)),
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-003", "Fix at 0")
                .with_fix(Fix::replace(0, 4, "ZZ", "Fix at 0-4", true)),
        ];

    let mock_fs = Arc::new(MockFileSystem::new());
    mock_fs.add_file("/test.md", content);
    let fs_clone: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
    let results = apply_fixes_with_fs(&diags, false, false, Some(fs_clone)).unwrap();

    assert_eq!(results.len(), 1);
    let fixed = &results[0].fixed;
    // Fix at 10-14 applied, fix at 6-12 skipped (overlaps), fix at 0-4 applied
    assert!(fixed.contains("XX"), "Fix at 10-14 should be applied");
    assert!(fixed.contains("ZZ"), "Fix at 0-4 should be applied");
    assert!(
        !fixed.contains("YY"),
        "Overlapping fix at 6-12 should be skipped"
    );
    // Only 2 of 3 fixes should be applied
    assert_eq!(results[0].applied.len(), 2);
}

#[test]
fn test_ordering_safe_only_integration() {
    let content = "aaaaa_____bbbbb_____ccccc_____";
    let path = Path::new("/test.md");

    let diags =
        vec![
            // Position 20: safe
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-001", "Fix at 20")
                .with_fix(Fix::replace(20, 25, "CCCCC", "Fix third (safe)", true)),
            // Position 10: unsafe
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-002", "Fix at 10")
                .with_fix(Fix::replace(10, 15, "BBBBB", "Fix second (unsafe)", false)),
            // Position 0: safe
            Diagnostic::error(path.to_path_buf(), 1, 1, "TEST-003", "Fix at 0")
                .with_fix(Fix::replace(0, 5, "AAAAA", "Fix first (safe)", true)),
        ];

    let mock_fs = Arc::new(MockFileSystem::new());
    mock_fs.add_file("/test.md", content);
    let fs_clone: Arc<dyn FileSystem> = Arc::clone(&mock_fs) as Arc<dyn FileSystem>;
    let results = apply_fixes_with_fs(&diags, false, true, Some(fs_clone)).unwrap();

    assert_eq!(results.len(), 1);
    let fixed = &results[0].fixed;
    // Safe fixes at 0 and 20 should be applied
    assert!(fixed.contains("AAAAA"), "Safe fix at 0 should be applied");
    assert!(fixed.contains("CCCCC"), "Safe fix at 20 should be applied");
    // Unsafe fix at 10 should NOT be applied
    assert!(
        !fixed.contains("BBBBB"),
        "Unsafe fix at 10 should be skipped"
    );
    // Original content at position 10-15 should remain
    assert!(
        fixed.contains("bbbbb"),
        "Original content at 10 should remain"
    );
}

// ============================================================================
// Round-trip tests for newly added fixes
// ============================================================================

#[test]
fn test_e2e_pe_005_fix_removes_redundant_instruction() {
    // PE-005 is in PromptValidator which runs on ClaudeMd file type
    let content = "Line one.\nBe helpful and accurate.\nLine three.";
    let path = Path::new("CLAUDE.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::ClaudeMd);

    let mut diags = Vec::new();
    for v in validators {
        diags.extend(v.validate(path, content, &config));
    }
    let pe_005: Vec<_> = diags
        .iter()
        .filter(|d| d.rule == "PE-005" && d.has_fixes())
        .collect();
    assert!(!pe_005.is_empty(), "PE-005 should fire with fix");

    let fix = &pe_005[0].fixes[0];
    let mut fixed = content.to_string();
    fixed.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);
    assert_eq!(fixed, "Line one.\nLine three.");

    // Re-validate - PE-005 should not fire on fixed content
    let mut re_diags = Vec::new();
    for v in validators {
        re_diags.extend(v.validate(path, &fixed, &config));
    }
    assert!(
        !re_diags.iter().any(|d| d.rule == "PE-005"),
        "PE-005 should not fire after fix"
    );
}

#[test]
fn test_e2e_cop_008_fix_removes_unknown_field() {
    let content = "---\ndescription: Test agent\nunknown-field: true\n---\nTest body.\n";
    let path = Path::new(".github/agents/test.agent.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::CopilotAgent);

    let mut diags = Vec::new();
    for v in validators {
        diags.extend(v.validate(path, content, &config));
    }
    let cop_008: Vec<_> = diags
        .iter()
        .filter(|d| d.rule == "COP-008" && d.has_fixes())
        .collect();
    assert!(!cop_008.is_empty(), "COP-008 should fire with fix");

    let fix = &cop_008[0].fixes[0];
    let mut fixed = content.to_string();
    fixed.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);

    // Re-validate - COP-008 should not fire on fixed content
    let mut re_diags = Vec::new();
    for v in validators {
        re_diags.extend(v.validate(path, &fixed, &config));
    }
    assert!(
        !re_diags.iter().any(|d| d.rule == "COP-008"),
        "COP-008 should not fire after removing unknown field"
    );
}

#[test]
fn test_e2e_agm_001_fix_closes_code_block() {
    let content = "# Project\n\n```python\ndef hello():\n    pass";
    let path = Path::new("AGENTS.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validators = registry.validators_for(FileType::ClaudeMd);

    let mut diags = Vec::new();
    for v in validators {
        diags.extend(v.validate(path, content, &config));
    }
    let agm_001: Vec<_> = diags
        .iter()
        .filter(|d| d.rule == "AGM-001" && d.has_fixes())
        .collect();
    assert!(!agm_001.is_empty(), "AGM-001 should fire with fix");

    let fix = &agm_001[0].fixes[0];
    let mut fixed = content.to_string();
    fixed.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);
    assert!(
        fixed.contains("```\n"),
        "Fixed content should have closing code fence"
    );

    // Re-validate - AGM-001 unclosed code block should not fire
    let mut re_diags = Vec::new();
    for v in validators {
        re_diags.extend(v.validate(path, &fixed, &config));
    }
    assert!(
        !re_diags
            .iter()
            .any(|d| d.rule == "AGM-001" && d.message.contains("Unclosed")),
        "AGM-001 unclosed code block should not fire after fix"
    );
}

/// User-typed inline `/inline-authorized-skill` supplies invocation permission even when
/// the command is hidden from users and automatic model invocation is disabled.
/// Validation and unsafe fix application must preserve those permission limits.
#[test]
fn inline_authorized_skill_preserves_invocation_guards_through_fixes() {
    let path = Path::new(".claude/skills/inline-authorized-skill/SKILL.md");
    let content =
        include_str!("../../../tests/fixtures/valid/skills/inline-authorized-skill/SKILL.md");
    let config = LintConfig::default();
    let registry = ValidatorRegistry::with_defaults();
    let validate = |source: &str| {
        registry
            .validators_for(FileType::Skill)
            .iter()
            .flat_map(|validator| validator.validate(path, source, &config))
            .collect::<Vec<_>>()
    };
    let diagnostics = validate(content);
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "CC-SK-011"),
        "Both flags permit inline user authorization; they do not make a skill unreachable: {diagnostics:?}"
    );
    let fs = Arc::new(MockFileSystem::new());
    fs.add_file(path, content);
    let filesystem: Arc<dyn FileSystem> = fs.clone();
    apply_fixes_with_fs(&diagnostics, false, false, Some(filesystem)).unwrap();
    assert_eq!(fs.read_to_string(path).unwrap(), content);

    // Retiring the reachability error must not weaken the independent guard
    // against Claude automatically invoking a skill with deployment effects.
    let unguarded = content
        .replace("disable-model-invocation: true\n", "")
        .replace("inline-authorized-skill", "deploy-staging");
    let diagnostics = validate(&unguarded);
    let dangerous = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.rule == "CC-SK-006")
        .expect("Deployment still requires disable-model-invocation");
    assert!(
        dangerous
            .fixes
            .iter()
            .any(|fix| fix.replacement.contains("disable-model-invocation: true"))
    );
}
