# Changelog

All notable changes to the agnix JetBrains plugin are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.70.0] - 2027-01-02

### Added
- The plugin downloads agnix-lsp 0.70.0, which adds Oh My Pi (OMP) validation (14 `OMP-*` rules, bringing the catalog to 808 rules) and sends `.omp/mcp.json`, `.omp/skills/**/*.md`, `.omp/plugins/` and `.omp-plugin/{plugin,marketplace}.json` to `agnix-lsp`. Thanks to [@elazar](https://github.com/elazar) (#2120).

### Changed
- Update `CUR-016`, `CUR-031` and `CUR-037` for Cursor's updated `.cursor/environment.json` schema (`platform`, `virtualization`, `baseInstall`, Windows `shell` and macOS `xcode`) (#2110, #2121).

### Fixed
- Validate agent and MCP config files such as `.mcp.json` even when listed in the user's global Git ignore (`core.excludesFile`), while counting `core.excludesFile` across personal Claude files (`CC-MEM-020`) with Git's repository `.gitignore` precedence. Thanks to [@elazar](https://github.com/elazar) for the reports (#2118, #2119).

## [0.69.0] - 2026-12-31

### Added
- Warn about unclosed code fences in skills and their Markdown references (AS-028), unfamiliar Pi tool names (PI-SK-001) and stale inline suppressions (XP-011).
- Report Claude Code grants with no matching mention in the skill body (CC-SK-036) and missing final newlines in Markdown (XP-010). Both are informational. The newline has a safe fix.

### Fixed
- Check nested scripts and references for missing mentions (AS-023). Skip Claude Code checks in unrecognized client directories such as `.omp/skills/`. Thanks to [@elazar](https://github.com/elazar) for all seven reports.

## [0.68.1] - 2026-12-30

### Changed

- The plugin downloads agnix-lsp 0.68.1.

## [0.68.0] - 2026-12-27

### Changed

- The plugin downloads agnix-lsp 0.68.0. Findings after Hebrew, accents or an emoji are underlined where they are, and a changed `.agnix.toml` takes effect without a restart.

### Fixed

- The plugin starts an `agnix-lsp` in `~/.cargo/bin`, `/opt/homebrew/bin` and the other common folders. It accepted such a server as installed, downloaded nothing, and then reported "binary not found" because the launch looked only at the configured path, the download and `PATH`.
- **Restart Language Server** restarts the server. It stopped the server and left it disabled until the next IDE start. Changing the WSL settings did the same.
- **Enable agnix validation** turns validation on and off. The checkbox only skipped a check at startup, and the server ran and downloaded itself either way. This setting and the binary path now take effect when you apply them, and turning validation off removes the findings from the open editors.
- **Trace level** shows the LSP messages in LSP4IJ's console. Nothing read the setting before.
- A server at the configured path is no longer reported as "not found" when a project opens with auto-download off.

## [0.67.1] - 2026-12-25

### Fixed

- The plugin downloads agnix-lsp 0.67.1. Claude Code sandbox diagnostics (CC-SET-037) cover more `excludedCommands` patterns and `allowWrite` targets.

## [0.67.0] - 2026-12-24

### Changed

- The plugin downloads agnix-lsp 0.67.0, which adds CC-MEM-022 (a Claude Code instruction file or import over the per-file character limit) and brings the catalog to 789 rules.

### Fixed

- Claude Code size diagnostics count text after an HTML comment, and six more tool names are recognized.
- Kiro diagnostics cover 22 more settings and the `session_type` hook matcher from 3.12.0.
- Codex 0.180.0, Pi 1.11.0 and Antigravity CLI 1.6.0 additions are checked against the configured tool versions.

## [0.66.2] - 2026-12-18

### Changed

- The plugin downloads agnix-lsp 0.66.2.

### Fixed

- Claude Code diagnostics recognize MCP parameter rules in `deny` and `ask` from 2.1.352 and flag misplaced managed settings.
- Codex configuration, requirements and hook checks cover releases through 0.179.0.
- OpenCode diagnostics accept `identities` from 2.5.1. Antigravity settings checks respect the version that introduced each key.

## [0.66.1] - 2026-12-12

### Changed

- The plugin now downloads agnix-lsp 0.66.1.

### Fixed

- Codex CLI 0.175.0 configuration keys and `allow_local` in `requirements.toml` are recognized when the configured version supports them.
- Claude Code settings diagnostics flag four more keys used outside their supported scopes.
- Pi and Antigravity diagnostics check the new startup flag, color choices and usage indicators against the configured tool versions.

## [0.66.0] - 2026-12-09

### Changed

- The plugin downloads agnix-lsp 0.66.0, which adds CC-PL-026 (a plugin manifest without the recommended `description` or `version`) and brings the catalog to 788 rules. A missing `name` stays an error under CC-PL-004.

### Fixed

- `AGENTS.md` and `GEMINI.md` saved with a UTF-8 BOM are read correctly: a fence or heading on line 1 is no longer missed.
- Skill rules point at the top-level frontmatter key, not at an indented line that starts with the same name.
- A plugin shared by Claude Code and Cursor no longer gets a finding for Cursor's `readonly` and `is_background` agent fields.

## [0.65.1] - 2026-12-06

### Fixed

- The plugin downloads agnix-lsp 0.65.1, whose quick fixes were audited. A fix that could edit another place than the one reported, or remove only the first line of an entry that spans several, now edits the reported entry in full or is not offered. This covers the fixes of more than thirty rules, for example unknown frontmatter keys in rule files, hook fields in `.claude/settings.json`, and names and paths in plugin manifests.
- CDX-004 points at the header of an unknown table in `.codex/config.toml`, not at line 1, and offers its "remove" fix only for a single `key = value` line.

## [0.65.0] - 2026-12-06

### Changed

- The plugin downloads agnix-lsp 0.65.0, which adds KR-RV-007 (a `REVIEW_RULES.yaml` below the repository root, which Kiro reviewer does not read) and brings the catalog to 787 rules.
- Existing rules check more than before, so a file that was clean can show a new finding: the Claude Code hook rules run on inline `hooks` in `.claude-plugin/plugin.json`, CC-HK-025 reports the StopFailure matcher `overloaded`, CC-AG-019 reports `mode` in subagent frontmatter, CC-SK-005 warns about a miscased built-in agent name, and CUR-039 reports a project `.cursor/cli.json` whose `permissions` lacks `allow` or `deny`.

### Fixed

- `REVIEW.md` and `REVIEW_RULES.yaml` are now opened for agnix-lsp, so the rules agnix 0.64.0 added for them show in the IDE: CC-RV-001 to CC-RV-004 and KR-RV-001 to KR-RV-006. `REVIEW.md` is checked where the repository shows Claude Code or Kiro, and `REVIEW_RULES.yaml` at the root of a repository that uses Kiro; a copy below the repository root gets only KR-RV-007.
- The plugin now opens the other Markdown, JSON and TOML files agnix detects from their path, which it used to skip:
  - Claude Code: managed settings, a plugin's `hooks/hooks.json`, `.claude-plugin/marketplace.json`, subagents (`agents/*.md`), `.claude/rules/`, `.claude/commands/`, `.claude/output-styles/` and `MEMORY.md` indexes.
  - Codex CLI: `.codex/config.toml` (`.json`), `.codex/hooks.json`, `.codex/agents/*.toml`, `.codex/prompts/` and `codex/requirements.toml`.
  - OpenCode: `opencode.json` and the agents and commands of `.opencode/`.
  - Kiro: steering, agents, hooks, `.kiro/settings/`, `permissions.json`, `*.workflow.json`, `POWER.md` and power files.
  - GitHub Copilot: custom agents, `*.prompt.md`, hook files and `.github/copilot/settings.json`.
  - Cursor: `.cursor/rules/**/*.md`, `.cursor/agents/`, `.cursor/hooks.json`, `environment.json`, `cli.json`, `permissions.json`, `.cursor-plugin/marketplace.json` and `.cursorrules.md`.
  - Cline: Markdown rules and workflows in `.clinerules/` and `.cline/`, and `cline_mcp_settings.json`.
  - Gemini CLI: `GEMINI.md`, `.gemini/settings.json`, `.gemini/agents/`, `.gemini/commands/`, `.gemini/policies/` and `gemini-extension.json`.
  - Amp: `.amp/settings.json`, managed settings and `.agents/checks/`.
  - Windsurf (Devin Desktop): rules, workflows, `hooks.json` and global rules.
  - Also `mcp-*.json`, Antigravity project folders named `_agents/` or `_agent/` and `.grok-plugin/marketplace.json`.
- Files whose name alone says agent file are opened too: the ignore files (`.claudeignore`, `.cursorignore`, `.clineignore`, `.geminiignore`, `.kiroignore`), `.clinerules`, `.windsurfrules`, `opencode.jsonc`, `copilot-setup-steps.yml` and Kiro `*.kiro.hook` files.
- Common names are still opened only where they are agent files: `settings.json` in a tool's own directory, `hooks.json` or `config.toml` in the directory the tool reads.
- Directory names, and the file names and extensions inside them, match without regard to case, as on the server, so `.KIRO/HOOKS/audit.JSON` or `.GITHUB/copilot-instructions.md` are opened. A name that counts in any directory, such as `SKILL.md`, needs its exact case.
- Only files inside the open project get diagnostics, as before: agnix-lsp does not validate a file outside the root LSP4IJ gives it, which is the project directory. A user-level or system file, such as `~/.codex/hooks.json` or one in `/etc/grok/`, is linted when the project you opened contains it.
- Still not opened for the server: Grok Build workflow files (`.grok/workflows/<name>.js`, GRK-WF-001 to GRK-WF-004), OpenCode tools and plugins, `.codex/rules/*.rules`, a Codex skill's `agents/openai.yaml`, YAML and JSONC files with common names (`.codex/config.yaml`, Kiro `permissions.yaml` and `*.workflow.yaml`, `.amp/settings.jsonc`), `.txt` rules and hook scripts of Cline, and files the server types from a sibling marker, the file's content or configuration, not from its path (for example a Gemini CLI extension's `commands/` outside `.gemini/extensions/`, the `package.json` of a Pi package, or the rules of a standalone Antigravity plugin). LSP4IJ maps a server by file name, and a mapping for every `.js`, `.ts`, `.yaml` or `.txt` file changes how LSP4IJ treats ordinary files of those types, so the plugin does not add one. The README has the list.

## [0.64.1] - 2026-12-06

### Changed

- The plugin downloads agnix-lsp 0.64.1, which follows a review of six Claude Code documentation pages (hooks, memory, plugins reference, skills, sub-agents and best practices) on 2026-12-06.
- Hooks in the frontmatter of a `SKILL.md` are checked for a hook type on an event that does not support it (CC-HK-002), and a `type: "mcp_tool"` hook on `Setup` in `.claude/settings.json` is reported.
- The emphasis note on `CLAUDE.md` (CC-MEM-017) no longer advises keeping emphasis for one line.

### Fixed

- A skill whose `agent` names a custom subagent outside kebab-case, such as `CodeReviewer` or `my-plugin:code-reviewer`, is no longer reported (CC-SK-005).
- The Notification hook matcher `auth_storage_failure` is no longer reported as unknown (CC-HK-025). With a `claude_code` version pinned below v2.1.288 it is still reported, and a pin below v2.1.234 now also reports the three `quota_auto_resume_*` values.

## [0.64.0] - 2026-12-06

### Changed

- The plugin downloads agnix-lsp 0.64.0, which has 22 new rules. In this plugin they show on the files it already opens for the server, such as Pi `mcp.json` (PI-MCP-006, PI-MCP-007), Grok hook files (GRK-HK-004) and Claude Code `plugin.json` (CC-PL-024). `REVIEW.md`, `REVIEW_RULES.yaml` and Grok workflow files are not opened for the server yet.

### Fixed

- A Cursor `.mdc` rule saved with a UTF-8 BOM is no longer reported as missing its frontmatter.

## [0.63.1] - 2026-12-05

### Changed

- The plugin downloads agnix-lsp 0.63.1.
- The language server follows Claude Code v2.1.337, Codex 0.174.0, OpenCode 2 v2.4.5, Pi v1.8.0, Antigravity CLI 1.5.25 and Grok Build 2.0.9.

### Fixed

- A YAML comment in the frontmatter of a Cursor rule or a Copilot instruction file is no longer reported as an unknown key.
- A Copilot instruction, agent or prompt file saved with a UTF-8 BOM keeps its frontmatter.

## [0.63.0] - 2026-12-04

### Changed

- The plugin downloads agnix-lsp 0.63.0.
- The language server reports CC-SK-035 for Claude Code injection examples that run when a skill loads, and follows Antigravity CLI 1.5.22, Codex 0.173.0, Kiro CLI 3.8.0 and Claude Code v2.1.334.

## [0.62.1] - 2026-11-30

### Fixed

- The plugin downloads agnix-lsp 0.62.1, including the Intel macOS binary and its archive checksum.
- The language server follows section links in skill references and recognizes OpenCode 2.4.3 agent names and OAuth aliases.

## [0.62.0] - 2026-11-26

### Changed

- The plugin now downloads agnix-lsp 0.62.0 by default. It checks Kiro hook version requirements and compaction thresholds, and reports non-boolean `pool` values in OpenCode MCP server settings.

## [0.61.0] - 2026-11-04

### Changed

- Update the default language-server download to agnix-lsp 0.61.0, with Pi v1.5.0, Kiro CLI 3.0.0 and Antigravity registry compatibility fixes and the new KR-SET-012 rule.

## [0.60.3] - 2026-11-02

### Changed

- Update the default language-server download to agnix-lsp 0.60.3, with Kiro CLI 2.35+/2.36.0 and OpenCode 2 v2.2.5 compatibility fixes.
- Extend the declared JetBrains IDE compatibility range through build `263.*`.

## [0.60.2] - 2026-10-30

### Changed

- Update the default language-server download to agnix-lsp 0.60.2, with Codex 0.166 and OpenCode 2.2.3 compatibility fixes.

## [0.59.3] - 2026-10-24

### Changed

- Update the default language-server download to agnix-lsp 0.59.3.

## [0.59.2] - 2026-10-24

### Fixed

- Preserve the native Markdown file type for `SKILL.md`, retaining the Markdown preview and editor layouts alongside agnix diagnostics. Keep the skill icon through a file icon provider. (#1700)

## [0.59.1] - 2026-10-23

### Added

- WSL execution mode for `agnix-lsp` (#1346). On Windows, projects that live inside a WSL distribution can now run the language server inside that distribution without JetBrains Remote Development. Enable **Run agnix-lsp inside WSL (Windows only)** in Settings > Tools > agnix, optionally name the distribution (empty reuses the distribution the project is opened from, detected from its `\\wsl$\` or `\\wsl.localhost\` path), and give the absolute Linux path to `agnix-lsp`. The server is started as an argument list via `wsl.exe --distribution <name> --exec <path>` - no shell is involved, so spaces in paths need no quoting - and document/workspace URIs are translated between Windows and Linux paths (including `/mnt/<drive>` automounts) at the LSP request and response boundary. Host-local binary installation and download are skipped while WSL mode is on, invalid configuration is rejected in the settings dialog, and a launch-time notification with a "Settings" action reports misconfiguration. Native launches keep their existing behavior.

### Fixed

- Render `SKILL.md` files with Markdown syntax highlighting instead of
  registering them as plain text. (#1265)
- Surface an actionable notification when the OS or a security policy blocks execution of `agnix-lsp` (e.g. AppLocker/WDAC, EDR, or antivirus on locked-down Windows producing `CreateProcess error=5, Access is denied`). Previously this only appeared as a raw `CannotStartProcessException` stack trace. The notification explains the cause and offers "Set Binary Path" and "Troubleshooting" actions, since upgrading the IDE does not resolve an OS-level execution block. Access-denied detection is locale-independent (matches the Win32 `error=5` / POSIX `errno=13`/`EACCES` codes, not localized text).
- Reject relative values in **LSP binary path** (for example `agnix-lsp.exe`) and tell users to provide the full absolute executable path, preventing the plugin from silently falling back to the blocked downloaded copy.

## [0.36.2] - 2026-06-27

### Fixed

- Extend JetBrains IDE compatibility through build `262.*` (upgrade Gradle wrapper to 9.6.1 and the IntelliJ Platform Gradle plugin to 2.17.0).
- Resolve the plugin version from a build-time generated resource (with a jar-manifest fallback) instead of the now-internal `PluginManagerCore` descriptor API, keeping version resolution verifier-clean and working in local development.

## [0.9.1] - 2026-02-06

### Fixed
- Exclude developer-focused markdown files from validation scope.
- Detect positive alternatives after negatives in configuration memory rules (CC-MEM-006).


## [0.7.3] - 2026-02-05

### Fixed

- Replace deprecated URL constructors with URI-based parsing and resolution in binary downloader.
- Replace deprecated settings file chooser APIs to remove scheduled-for-removal usage.
- Use the same plugin icon asset as VS Code in JetBrains plugin metadata.

## [0.1.1] - 2026-02-05

### Fixed

- Re-resolve `agnix-lsp` at startup so first-run installer downloads can launch immediately.
- Keep `.cursorrules` matching global and remove misleading GitHub-specific grouping.
- Add explicit `.cursorrules` path coverage in JetBrains file-type tests.
- Extend plugin compatibility range through JetBrains build `253.*`.

### Changed

- Use LSP4IJ `OSProcessStreamConnectionProvider` for language server startup.
- Add LSP4IJ `ServerInstaller` integration for `agnix-lsp` check/install flow.
- Restrict file mappings with `AgnixDocumentMatcher` to avoid false activation on unrelated files.
- Harden download redirects to trusted HTTPS GitHub asset domains.
- Replace custom TAR parser with Apache Commons Compress.
- Add real JetBrains diagnostics screenshot to plugin and repository docs.

## [0.1.0] - 2026-02-05

### Added

- Initial JetBrains plugin implementation for agnix.
- Support for IntelliJ IDEA, WebStorm, and PyCharm (2023.3+).
- Auto-download and resolution of `agnix-lsp` binary.
- Actions for restart server, validate current file, and settings.
- Settings UI for enable/disable, binary path, auto-download, trace level, and CodeLens.
