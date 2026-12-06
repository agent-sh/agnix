# agnix for Zed

Zed extension for [agnix](https://github.com/agent-sh/agnix) - lint agent configurations before they break your workflow.

Provides real-time validation of AI agent configuration files (CLAUDE.md, AGENTS.md, SKILL.md, `.claude/settings.json`, `*.mcp.json`, `.cursor/rules/*.mdc`, and more) using the `agnix-lsp` language server.

## Features

- Automatic LSP binary download from GitHub releases
- Real-time diagnostics as you type
- Quick-fix code actions for auto-fixable issues
- Hover documentation for configuration fields
- 786 validation rules across 48 categories

## Requirements

- [Zed](https://zed.dev/) editor

The extension automatically downloads the `agnix-lsp` binary - no manual installation needed.

## Installation

1. Open Zed
2. Open the Extensions panel (Zed > Extensions, or `cmd+shift+x`)
3. Search for "agnix"
4. Click Install

## Configuration

agnix reads configuration from `.agnix.toml` in your project root. See the [Configuration Reference](../../docs/CONFIGURATION.md) for all options.

Example `.agnix.toml`:

```toml
tools = ["claude-code"]
severity = "Warning"

[rules]
disabled_rules = ["AS-001"]
```

## Supported File Types

The extension attaches `agnix-lsp` to Markdown and JSON files, and the server lints the ones it recognises as agent configuration. The most common ones:

| File Pattern | Type |
|---|---|
| `SKILL.md` | Agent skill definitions |
| `CLAUDE.md`, `CLAUDE.local.md` | Claude Code memory |
| `AGENTS.md`, `AGENTS.local.md`, `AGENTS.override.md` | Agent memory |
| `.claude/settings.json`, `.claude/settings.local.json` | Hook configurations |
| `plugin.json` | Plugin manifests |
| `*.mcp.json`, `mcp.json`, `mcp-*.json` | MCP tool configurations |
| `.github/copilot-instructions.md` | Copilot instructions |
| `.github/instructions/*.instructions.md` | Copilot scoped instructions |
| `.cursor/rules/*.mdc` | Cursor project rules |
| `.cursorrules` | Legacy Cursor rules |
| `.claude/agents/*.md` | Claude agent definitions |
| `.claude/rules/**/*.md`, `.claude/commands/**/*.md` | Claude Code rules and commands |
| `REVIEW.md` | Review instructions (linted where the repository shows Claude Code or Kiro) |
| `.kiro/steering/**/*.md`, `.kiro/agents/**/*.json`, `.kiro/hooks/*.json` | Kiro steering, agents and hooks |
| `.codex/hooks.json`, `opencode.json`, `.pi/settings.json`, `.grok/hooks/*.json` | Other tools' JSON configuration |

Other Markdown and JSON agent files are linted too; the [VS Code extension README](../vscode/README.md#supported-file-types) has the full list by tool.

Files in other languages are not sent to the server in Zed, because a Zed extension attaches a language server by language and this one registers Markdown and JSON only. That leaves out TOML (`.codex/config.toml`, `.gemini/commands/*.toml`, `.grok/config.toml`), YAML (`REVIEW_RULES.yaml`, `.kiro/workflows/*.workflow.yaml`), JSONC (`opencode.jsonc`), JavaScript and TypeScript (`.grok/workflows/*.js`, `.opencode/tools/*.ts`), `.codex/rules/*.rules` and ignore files such as `.cursorignore`. Run the `agnix` CLI to check those.

## Troubleshooting

**No diagnostics appearing**

1. Verify the file is a supported type (see table above)
2. Check the Zed log (`cmd+shift+p` > "zed: open log") for LSP errors
3. Ensure the project has a `.git` directory or `.agnix.toml` for root detection

**LSP binary download fails**

The extension downloads the `agnix-lsp` binary from GitHub releases. If the download fails:

1. Check your internet connection
2. Verify you can access https://github.com/agent-sh/agnix/releases
3. Try restarting Zed to trigger a fresh download

**Manual LSP binary**

The extension does not use an `agnix-lsp` on your PATH. It runs the copy it downloads and checks GitHub releases each time Zed starts, so Zed needs network access to start the server.

## License

MIT - see [LICENSE](../../LICENSE-MIT)
