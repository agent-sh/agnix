---
title: Editor Integration
description: "Set up agnix real-time diagnostics in VS Code, Neovim, JetBrains, and Zed."
---

# Editor Integration

agnix ships an LSP server (`agnix-lsp`) that provides real-time diagnostics, code actions, and hover documentation in your editor.

## Capabilities

- Diagnostics on open, save, and change
- Code actions for fixable findings
- Hover details for rule explanations

## VS Code

Install the extension from the
[VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=avifenesh.agnix).

The extension bundles the LSP server. No additional setup needed.

For manual configuration, see the
[VS Code extension README](https://github.com/agent-sh/agnix/tree/v0.65.1/editors/vscode).

## JetBrains (IntelliJ, WebStorm, etc.)

Install from the
[JetBrains Plugin Marketplace](https://plugins.jetbrains.com/plugin/30087-agnix).

Configure the `agnix-lsp` binary path in plugin settings if not auto-detected.

For details, see the
[JetBrains plugin README](https://github.com/agent-sh/agnix/tree/v0.65.1/editors/jetbrains).

## Neovim

Install with lazy.nvim:

```lua
{ "agent-sh/agnix.nvim" }
```

Then in your config:

```lua
require('agnix').setup()
```

The plugin auto-detects and downloads the `agnix-lsp` binary. For full setup instructions, see the
[agnix.nvim README](https://github.com/agent-sh/agnix.nvim).

## Zed

Install the agnix extension from the
[Zed extension marketplace](https://zed.dev/extensions?query=agnix), or see the
[Zed extension README](https://github.com/agent-sh/agnix/tree/v0.65.1/editors/zed).

## Files each editor opens

`agnix-lsp` lints every file the CLI detects from its path, such as `SKILL.md`, `CLAUDE.md`, `.claude/settings.json`, `REVIEW.md`, `REVIEW_RULES.yaml`, `.codex/config.toml` or `.grok/workflows/*.js`. The editor integration decides which files reach the server:

| Editor | Files sent to `agnix-lsp` |
|--------|---------------------------|
| VS Code | Every detected file, in any language mode, and every other Markdown and JSON document |
| JetBrains | Detected Markdown, JSON and TOML files, and files whose name alone says agent file (`REVIEW_RULES.yaml`, the ignore files, `opencode.jsonc`, `copilot-setup-steps.yml`, `*.kiro.hook`). Not Grok Build workflows, OpenCode tools and plugins, `.codex/rules/*.rules`, a Codex skill's `agents/openai.yaml`, other YAML and JSONC files, Cline `.txt` rules and hook scripts, or files the server types from a sibling marker, the file's content or configuration, not from its path; the [plugin README](https://github.com/agent-sh/agnix/tree/v0.65.1/editors/jetbrains#supported-files) lists them and says why |
| Neovim | Every file detected from its path. Not files the server types from a sibling marker, the file's content or configuration, not from its path, such as the `commands/` and `policies/` files of a Gemini CLI extension outside `.gemini/extensions/`, the `package.json` of a Pi package or Markdown typed by `[files]` globs in `.agnix.toml`; the plugin README lists more |
| Zed | Every Markdown and JSON file, and nothing else |

Whatever the editor sends, `agnix-lsp` validates only files inside the root the editor gives it: the first workspace folder in VS Code, the project directory in JetBrains, and in Neovim the nearest directory above the file with a root marker (`.git`, `.agnix.toml`, `CLAUDE.md`, `AGENTS.md`) or else the working directory. A user-level or system file such as `~/.codex/hooks.json` gets diagnostics when that root contains it.

## Other editors

Any editor with LSP support can use `agnix-lsp`. Point your LSP client to the binary:

```bash
cargo install agnix-lsp
agnix-lsp
```

For the full editor support matrix, see
[docs/EDITOR-SETUP.md](https://github.com/agent-sh/agnix/blob/v0.65.1/docs/EDITOR-SETUP.md).
