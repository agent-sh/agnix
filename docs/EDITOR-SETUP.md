# Editor Setup

Real-time validation in your editor using the agnix LSP server.

## Installation

```bash
cargo install agnix-lsp
```

Or build from source:

```bash
cargo build --release -p agnix-lsp
# Binary at target/release/agnix-lsp
```

## VS Code

The VS Code extension auto-downloads `agnix-lsp` on first use. Manual install is optional.
Install from the [VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=avifenesh.agnix).

Install the extension from source:

```bash
cd editors/vscode
npm install
npm run compile
npm run package
code --install-extension agnix-*.vsix
```

### Settings

```json
{
  "agnix.lspPath": "agnix-lsp",
  "agnix.enable": true,
  "agnix.trace.server": "off"
}
```

### Commands

- `agnix: Restart Language Server` - Restart the server
- `agnix: Show Output Channel` - View debug output

### Troubleshooting

**agnix-lsp not found:**

```bash
# Check if installed
which agnix-lsp  # Unix
where agnix-lsp  # Windows

# Or specify full path in settings
"agnix.lspPath": "/path/to/agnix-lsp"
```

**No diagnostics appearing:**

1. Check file is a supported type (see below)
2. Verify server is running (check status bar)
3. Open output channel for errors

## Neovim

### agnix.nvim Plugin (Recommended)

The agnix Neovim plugin provides automatic LSP attachment, file type
detection, commands, Telescope integration, and health checks.

With lazy.nvim:

```lua
{
  'agent-sh/agnix',
  ft = { 'markdown', 'json' },
  opts = {},
  config = function(_, opts)
    require('agnix').setup(opts)
  end,
}
```

With packer.nvim:

```lua
use {
  'agent-sh/agnix',
  config = function()
    require('agnix').setup()
  end,
}
```

See [editors/neovim/README.md](../editors/neovim/README.md) for full
configuration, commands, and troubleshooting.

### Manual Setup with nvim-lspconfig

If you prefer manual configuration without the plugin:

```lua
local lspconfig = require('lspconfig')
local configs = require('lspconfig.configs')

if not configs.agnix then
  configs.agnix = {
    default_config = {
      cmd = { 'agnix-lsp' },
      filetypes = { 'markdown', 'json' },
      root_dir = function(fname)
        return lspconfig.util.find_git_ancestor(fname)
      end,
      settings = {},
    },
  }
end

lspconfig.agnix.setup{}
```

Note: The manual approach attaches to all markdown and JSON files. The
plugin is smarter and only attaches to files that agnix actually validates.

## Helix

Add to `~/.config/helix/languages.toml`:

```toml
[[language]]
name = "markdown"
language-servers = ["agnix-lsp"]

[language-server.agnix-lsp]
command = "agnix-lsp"
```

## Cursor

Cursor is built on VS Code, so the VS Code extension works directly. The extension validates `.cursor/rules/*.mdc` files automatically.

### Installation

1. Install the VS Code extension from the [VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=avifenesh.agnix)
2. Cursor will detect and use it automatically

### Cursor-Specific Validation

agnix validates Cursor project rules with the following rules:

| Rule | Severity | Description |
|------|----------|-------------|
| CUR-001 | ERROR | Empty .mdc rule file |
| CUR-002 | WARNING | Missing frontmatter |
| CUR-003 | ERROR | Invalid YAML frontmatter |
| CUR-004 | ERROR | Invalid glob pattern in globs field |
| CUR-005 | WARNING | Unknown frontmatter keys |
| CUR-006 | WARNING | Legacy .cursorrules detected |

### File Structure

Cursor project rules should be in `.cursor/rules/`:

```
.cursor/
  rules/
    typescript.mdc
    testing.mdc
    documentation.mdc
```

### MDC Frontmatter

Each `.mdc` file should have frontmatter:

```markdown
---
description: TypeScript coding standards
globs: ["**/*.ts", "**/*.tsx"]
alwaysApply: false
---

# TypeScript Rules

Your rules here...
```

### Migration from .cursorrules

If using legacy `.cursorrules` file, agnix warns about migration (CUR-006). To migrate:

1. Create `.cursor/rules/` directory
2. Split rules into focused `.mdc` files
3. Add frontmatter with `description` and `globs`
4. Delete `.cursorrules`

## JetBrains IDEs

JetBrains plugin source is in `editors/jetbrains/` and integrates with `agnix-lsp` through LSP4IJ.
Install from the [JetBrains Marketplace](https://plugins.jetbrains.com/plugin/30087-agnix).

### Build and Run

```bash
cd editors/jetbrains
./gradlew test
./gradlew buildPlugin
./gradlew runIde
```

### Settings

- **Enable agnix validation**: Global plugin on/off
- **LSP binary path**: Custom path to `agnix-lsp` (optional)
- **Auto-download**: Automatically install `agnix-lsp` if missing
- **Trace level**: `off`, `messages`, `verbose`
- **CodeLens**: Show inline rule annotations

### Real IDE Validation Checklist

1. Install built zip in IntelliJ IDEA, WebStorm, and PyCharm (2023.3+).
2. Confirm diagnostics on supported files and no diagnostics on unrelated files.
3. Confirm `agnix-lsp` auto-download works when binary is missing.
4. Confirm manual `LSP binary path` override works.
5. Confirm `Restart Language Server` action reconnects cleanly.

### Troubleshooting: "access denied" on locked-down Windows

On managed/corporate machines, security policy (AppLocker, Windows Defender
Application Control, EDR, or antivirus) may block execution of the
auto-downloaded `agnix-lsp.exe` from its user-writable plugin directory,
producing `CreateProcess error=5, Access is denied` (`error=5` is Win32
`ERROR_ACCESS_DENIED`; the trailing text is localized). The binary is present —
the OS is refusing to run it — so upgrading the IDE does not help. Fix it by
running the server from an allowed location: download
`agnix-lsp-x86_64-pc-windows-msvc.zip` from the
[releases](https://github.com/agent-sh/agnix/releases), extract it somewhere
whitelisted (e.g. `C:\Program Files\agnix\`), set **Tools → agnix → Settings →
LSP binary path** to the full absolute executable path (for example
`C:\Program Files\agnix\agnix-lsp.exe`, not just `agnix-lsp.exe`), and restart
the language server. Alternatively, ask IT to allowlist the path. See the
[JetBrains plugin README](../editors/jetbrains/README.md#troubleshooting) for details.

## Zed

Zed extension source is in `editors/zed/` and provides automatic LSP binary download.

### Installation

1. Open Zed
2. Open the Extensions panel (Zed > Extensions, or `cmd+shift+x`)
3. Search for "agnix"
4. Click Install

The extension automatically downloads the `agnix-lsp` binary from GitHub releases.

### Configuration

agnix reads configuration from `.agnix.toml` in your project root.

### Troubleshooting

**No diagnostics appearing:**

1. Verify the file is a supported type
2. Check Zed log (`cmd+shift+p` > "zed: open log") for LSP errors
3. Ensure project has a `.git` directory or `.agnix.toml` for root detection

**LSP binary download fails:**

1. Check internet connection
2. Verify access to https://github.com/agent-sh/agnix/releases
3. Try restarting Zed to trigger fresh download

**Manual installation:**

```bash
# npm
npm install -g @avifen/agnix

# Cargo
cargo install agnix-lsp
```

## Supported File Types

`agnix-lsp` lints every file the CLI detects from its path. The most common ones:

- `SKILL.md` - Agent skill definitions
- `CLAUDE.md`, `CLAUDE.local.md`, `AGENTS.md`, `AGENTS.local.md`, `AGENTS.override.md` - Memory files
- `.claude/settings.json`, `.claude/settings.local.json` - Hook configurations
- `plugin.json` - Plugin manifests
- `*.mcp.json`, `mcp.json`, `mcp-*.json` - MCP tool configurations
- `.github/copilot-instructions.md`, `.github/instructions/*.instructions.md` - Copilot instructions
- `.cursor/rules/*.mdc`, `.cursorrules` - Cursor project rules
- `REVIEW.md` - Review instructions, linted where the repository shows Claude Code or Kiro
- `REVIEW_RULES.yaml` - Kiro reviewer rules, at the root of a Kiro project
- `.grok/workflows/*.js` - Grok Build workflow modules
- Codex CLI, OpenCode, Kiro, Pi, Antigravity CLI, Grok Build, Oh My Pi (OMP), Gemini CLI, Cline, Amp and Windsurf configuration files

The full list by tool is in the [VS Code extension README](../editors/vscode/README.md#supported-file-types).

Which of them an editor sends to the server depends on the integration:

| Editor | Files sent to `agnix-lsp` |
|--------|---------------------------|
| VS Code, Cursor | Every detected file, in any language mode, and every other Markdown and JSON document |
| JetBrains | Detected Markdown, JSON and TOML files, and files whose name alone says agent file (`REVIEW_RULES.yaml`, the ignore files, `opencode.jsonc`, `copilot-setup-steps.yml`, `*.kiro.hook`). Not Grok Build workflows, OpenCode tools and plugins, `.codex/rules/*.rules`, a Codex skill's `agents/openai.yaml`, other YAML and JSONC files, Cline `.txt` rules and hook scripts, or files the server types from a sibling marker, the file's content or configuration, not from its path; the [plugin README](../editors/jetbrains/README.md#supported-files) lists them and says why |
| Neovim (agnix.nvim) | Every file detected from its path. Not files the server types from a sibling marker, the file's content or configuration, not from its path, such as the `commands/` and `policies/` files of a Gemini CLI extension outside `.gemini/extensions/`, the `package.json` of a Pi package or Markdown typed by `[files]` globs in `.agnix.toml`; the plugin README lists more |
| Zed | Every Markdown and JSON file, and nothing else: not TOML, YAML, JSONC, JavaScript, TypeScript, `.rules` or ignore files |
| Other LSP clients | The files your client configuration attaches the server to |

JetBrains and Neovim keep common names narrow: `settings.json` is sent in `.claude/` and other tool directories, not in `.vscode/` or anywhere else. VS Code and Zed attach by language as well, so every document in JSON or Markdown mode reaches the server, and the server lints a `settings.json` in any directory as Claude Code settings.

Whatever the editor sends, `agnix-lsp` validates only files inside the root the editor gives it: the first workspace folder in VS Code, the project directory in JetBrains, and in Neovim the nearest directory above the file with a root marker (`.git`, `.agnix.toml`, `CLAUDE.md`, `AGENTS.md`) or else the working directory. A user-level or system file such as `~/.codex/hooks.json` gets diagnostics when that root contains it.

## Features

- Real-time diagnostics as you type
- Quick-fix code actions for auto-fixable issues
- Code actions that fix a whole file, see [Fix a whole file](#fix-a-whole-file)
- Hover documentation for frontmatter fields
- 808 validation rules
- Status bar indicator (VS Code)
- Syntax highlighting for SKILL.md (VS Code)

### Fix a whole file

| Code action kind | Holds | Same as |
|------------------|-------|---------|
| `source.fixAll.agnix` | The safe fixes that delete nothing you wrote | - |
| `source.agnix.fixAllSafe` | All safe fixes, also those that remove a key agnix does not know | `agnix --fix-safe` and `agnix --fix` |
| `source.agnix.fixAllUnsafe` | All fixes, also those to review | `agnix --fix-unsafe` |

Only the first kind is safe to run on save. Editors run `source.fixAll` and every kind below it on save when you ask them to, so it never removes a mistyped key with its value. It corrects letter case, quotes and hyphens, and adds what is missing. The other two run when you ask for them by name.

| Command | Kind |
|---------|------|
| VS Code: Fix All Safe Issues; Neovim: `:AgnixFixSafe` | `source.agnix.fixAllSafe` |
| VS Code: Fix All Issues in File; Neovim: `:AgnixFixAll` | `source.agnix.fixAllUnsafe` |

Each edit names the version of the document it was made for. The VS Code extension and the Neovim plugin check it, and never apply an old edit to newer text. Another editor has to check it itself. `agnix-lsp` offers these kinds only to a client that announces `workspace.workspaceEdit.documentChanges`, and only for a document version above 0. Neovim before 0.13 does not announce it by itself, so a configuration of your own has to set it:

```lua
local capabilities = vim.lsp.protocol.make_client_capabilities()
capabilities.workspace.workspaceEdit.documentChanges = true
```

