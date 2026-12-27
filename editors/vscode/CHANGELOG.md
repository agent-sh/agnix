# Change Log

All notable changes to the "agnix" extension will be documented in this file.

## [Unreleased]

### Fixed

- **Fix commands apply fixes** - Fix All Issues in File, Fix All Safe Issues and Preview Fixes always said that no automatic fixes were available. They now apply one edit that the server computes for the current text, the same fixes as `agnix --fix-unsafe` and `agnix --fix-safe`, and one undo takes it back. Nothing is applied when the file changed in the meantime. This needs `agnix-lsp` 0.68.0 or later
- **Fix on save** - `source.fixAll.agnix` in `editor.codeActionsOnSave` applies the safe fixes that delete nothing you wrote
- **`null` clears a setting in a workspace** - `null` for a version pin, a spec pin or `agnix.locale` in the workspace settings wins over the user settings
- **Ignore Rule in Project keeps `.agnix.toml` loadable** - the rule goes into the list of the `[rules]` table whatever the layout of the file, and not into a list of `[[overrides]]`
- **Palette commands ask which rule you mean** - Ignore Rule in Project and Show Rule Documentation offer the rules of the open file. The first disabled a rule named `undefined`, the second failed
- **`agnix.lspPath` wins** - the server at the path you set runs instead of the downloaded one, and a message says when its version differs or the path is not a program
- **Validate Current File validates** - it sent the server nothing
- **The Command Palette shortcut works again** - Preview Fixes used `Ctrl+Shift+P` (`Cmd+Shift+P`) as the first key of its shortcut, so the palette did not open from an editor. It is `Ctrl+K Ctrl+Shift+F` (`Cmd+K Cmd+Shift+F`) now
- **Antigravity and Grok Build locations** - the extension now starts for, and watches, Antigravity project folders named `_agents/` or `_agent/` (`mcp_config.json`, `hooks.json`, `rules.json`, `rules/*.md`), and its patterns for Grok Build personas, roles and workflows include `/etc/grok/` (linted, like any file, when the opened folder contains it)
- **Download cleanup hardening** - `downloadFile()` now handles write-stream and non-200 failures safely (#240)
  - Closes stream handles on failure paths
  - Deletes temporary download artifacts when a download fails
  - Adds dedicated unit tests for error and success branches
- **Client lifecycle race fix** - serialize VS Code LSP client start/stop/restart to avoid stale clients (#241)

### Added

- **Comprehensive Settings UI** - All 25+ validation settings configurable via VS Code Settings UI
  - General settings: enable/disable validation, LSP path, severity level, trace logging
  - Rule categories: toggle 13 rule categories (skills, hooks, agents, memory, plugins, xml, mcp, imports, crossPlatform, agentsMd, copilot, cursor, promptEngineering)
  - Version pinning: Pin tool versions (claudeCode, codex, cursor, copilot)
  - Spec revisions: Pin specification versions (mcpProtocol, agentSkills, agentsMd)
  - Disabled rules: Array of specific rule IDs to disable
  - Settings apply immediately without server restart via workspace/didChangeConfiguration
  - VS Code settings take priority over .agnix.toml configuration files
- **Dynamic LSP configuration** - LSP server responds to settings changes in real-time
  - Added VsCodeConfig deserialization types in agnix-lsp
  - Implemented workspace/didChangeConfiguration handler
  - Config merging preserves .agnix.toml values while allowing VS Code overrides

### Changed

- Documentation updated with comprehensive settings tables in editors/vscode/README.md
- Main README.md now references VS Code settings UI capability

## [0.7.0] - 2026-02-05

### Added

- **Auto-download agnix-lsp** - Binary is automatically downloaded on first use
  - Detects platform (Windows, macOS, Linux) and architecture
  - Downloads from GitHub releases
  - Extracts and installs to extension storage
  - No manual installation required
- **Diagnostics Tree View** - Sidebar panel showing all issues
  - Organized by file with expand/collapse
  - Click to navigate to issue location
  - Error/warning icons with counts
  - Activity bar icon for quick access
- **CodeLens support** - Rule info shown inline above lines with issues
  - Shows error/warning count and rule IDs
  - Click rule ID to view documentation
  - Configurable via `agnix.codeLens.enable` setting
- **Quick-fix preview** - See changes before applying fixes
  - `agnix: Preview Fixes` - Browse and preview all available fixes
  - Shows diff view before applying each fix
  - Confidence indicators (Safe/Review) for each fix
- **Safe fixes only** - `agnix: Fix All Safe Issues` applies only high-confidence fixes
- **Ignore rule command** - `agnix: Ignore Rule in Project` adds rule to `.agnix.toml`
- **Rule documentation** - `agnix: Show Rule Documentation` opens rule docs
- **New commands:**
  - `agnix: Validate Current File` - Validate the active file
  - `agnix: Validate Workspace` - Validate all agent configs in workspace
  - `agnix: Show All Rules` - Browse 145 validation rules by category
  - `agnix: Fix All Issues in File` - Apply all available quick fixes
- **Context menu integration** - Right-click on agent config files
- **Keyboard shortcuts:**
  - `Ctrl+Shift+V` / `Cmd+Shift+V` - Validate current file
  - `Ctrl+Shift+.` / `Cmd+Shift+.` - Fix all issues
  - `Ctrl+Alt+.` / `Cmd+Alt+.` - Fix all safe issues

## [0.1.0] - 2025-02-04

### Added

- Initial release
- LSP client connecting to agnix-lsp for real-time validation
- Support for all agnix-validated file types:
  - SKILL.md (Agent Skills)
  - CLAUDE.md, AGENTS.md (Claude Code memory)
  - .claude/settings.json (Hooks)
  - plugin.json (Plugins)
  - *.mcp.json (MCP tools)
  - .github/copilot-instructions.md (GitHub Copilot)
  - .cursor/rules/*.mdc (Cursor)
- Status bar indicator showing validation status
- Syntax highlighting for SKILL.md YAML frontmatter
- Commands:
  - `agnix: Restart Language Server`
  - `agnix: Show Output Channel`
- Configuration options:
  - `agnix.lspPath` - Custom path to agnix-lsp binary
  - `agnix.enable` - Enable/disable validation
  - `agnix.trace.server` - Server communication tracing
