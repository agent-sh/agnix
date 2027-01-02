use agnix_core::{LintConfig, validate_project, validate_project_rules};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const CHILD_ENV: &str = "AGNIX_GLOBAL_IGNORE_WALK_CHILD";

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .join("tests/fixtures")
}

#[test]
fn project_walk_checks_agent_configs_despite_global_git_excludes() {
    if std::env::var_os(CHILD_ENV).is_some() {
        let global_ignore = ignore::gitignore::gitconfig_excludes_path()
            .expect("child process must resolve configured global excludesFile");
        assert!(
            global_ignore.is_file(),
            "global ignore file must exist: {global_ignore:?}"
        );

        let fixtures = fixtures_dir();
        let config = LintConfig::default();

        let claude_result = validate_project(&fixtures.join("claude-ext"), &config)
            .expect("claude-ext walk should succeed");
        assert!(
            claude_result
                .diagnostics
                .iter()
                .any(|d| d.rule == "CC-MCP-005"),
            "claude-ext walk must report CC-MCP-005 even when .mcp.json is in global gitignore; got rules: {:?}",
            claude_result
                .diagnostics
                .iter()
                .map(|d| d.rule.as_str())
                .collect::<Vec<_>>()
        );

        let codex_result = validate_project(&fixtures.join("codex-invalid"), &config)
            .expect("codex-invalid walk should succeed");
        assert!(
            codex_result
                .diagnostics
                .iter()
                .any(|d| d.rule == "CDX-PL-019"),
            "codex-invalid walk must report CDX-PL-019 even when .mcp.json is in global gitignore; got rules: {:?}",
            codex_result
                .diagnostics
                .iter()
                .map(|d| d.rule.as_str())
                .collect::<Vec<_>>()
        );

        // Exercise validate_project_rules (second WalkBuilder in pipeline.rs) inside a git repo
        // where AGENTS.md is listed in the user's global excludesFile, and confirm a globally
        // ignored CLAUDE.local.md is walked without triggering a false CC-MEM-020.
        let repo_temp = tempfile::tempdir().expect("repo tempdir");
        let repo = repo_temp.path().join("repo");
        fs::create_dir_all(repo.join(".git")).expect("create .git");
        fs::create_dir_all(repo.join("sub")).expect("create sub");
        fs::create_dir_all(repo.join(".claude/agent-memory-local/reviewer"))
            .expect("create local agent memory dir");
        fs::write(repo.join("sub/AGENTS.md"), "# Sub instructions\n").expect("write sub AGENTS.md");
        fs::write(
            repo.join(".claude/agent-memory-local/reviewer/MEMORY.md"),
            "# Local reviewer notes\n",
        )
        .expect("write local agent MEMORY.md");
        fs::write(
            repo.join("CLAUDE.local.md"),
            "Ignore AGENTS.md in this workspace.\n",
        )
        .expect("write CLAUDE.local.md");
        fs::write(repo.join("AGENTS.md"), "# Root instructions\n").expect("write AGENTS.md");

        let walk_result = validate_project(&repo, &config).expect("repo walk should succeed");
        assert!(
            walk_result
                .diagnostics
                .iter()
                .any(|d| d.rule == "CC-MEM-018"),
            "CLAUDE.local.md must still be linted when in global gitignore; got: {:?}",
            walk_result.diagnostics
        );
        assert!(
            walk_result
                .diagnostics
                .iter()
                .all(|d| d.rule != "CC-MEM-020"),
            "globally gitignored CLAUDE.local.md must not report CC-MEM-020; got: {:?}",
            walk_result.diagnostics
        );

        // Repo `.gitignore` `!CLAUDE.local.md` overrides global `core.excludesFile`, so CC-MEM-020 fires again.
        fs::write(repo.join(".gitignore"), "!CLAUDE.local.md\n").expect("write negating gitignore");
        let negated_walk = validate_project(&repo, &config).expect("negated repo walk");
        assert!(
            negated_walk
                .diagnostics
                .iter()
                .any(|d| d.rule == "CC-MEM-020" && d.file.ends_with("CLAUDE.local.md")),
            "repo !CLAUDE.local.md negation must override global excludes; got: {:?}",
            negated_walk.diagnostics
        );

        fs::remove_file(repo.join("AGENTS.md")).expect("remove root AGENTS.md");
        let project_diags =
            validate_project_rules(&repo, &config).expect("project rules walk should succeed");
        assert!(
            project_diags.iter().any(|d| d.rule == "AGM-009"),
            "validate_project_rules must report AGM-009 even when AGENTS.md is in global gitignore; got: {:?}",
            project_diags
        );
        return;
    }

    // Use a ~1 prefix to exercise Windows 8.3 paths safely with ~/global-ignore.
    let temp = tempfile::Builder::new()
        .prefix("agnix-gign~1-")
        .tempdir()
        .expect("tempdir");
    let home = temp.path().join("home");
    fs::create_dir_all(&home).expect("create isolated home");
    fs::write(
        home.join("global-ignore"),
        ".mcp.json\nAGENTS.md\nCLAUDE.local.md\n.claude/agent-memory-local/\n",
    )
    .expect("write global-ignore");
    fs::write(
        home.join(".gitconfig"),
        "[core]\n\texcludesFile = ~/global-ignore\n",
    )
    .expect("write .gitconfig");

    let output = Command::new(std::env::current_exe().expect("test binary path"))
        .args([
            "--exact",
            "project_walk_checks_agent_configs_despite_global_git_excludes",
            "--nocapture",
        ])
        .env(CHILD_ENV, "1")
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("XDG_CONFIG_HOME", &home)
        .env("GIT_CONFIG_GLOBAL", home.join(".gitconfig"))
        .env("GIT_CONFIG_SYSTEM", home.join(".gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("spawn child test");

    assert!(
        output.status.success(),
        "child failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
