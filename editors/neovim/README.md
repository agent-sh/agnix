# agnix.nvim

Neovim plugin for [agnix](https://github.com/agent-sh/agnix) - lint agent configurations before they break your workflow.

Provides real-time validation of AI agent configuration files (CLAUDE.md, AGENTS.md, SKILL.md, `.claude/settings.json`, `*.mcp.json`, `.cursor/rules/*.mdc`, and more) using the `agnix-lsp` language server.

![Inline diagnostic in Neovim](assets/diagnostic-inline.png)

## Features

- Automatic LSP attachment to supported file types
- Real-time diagnostics as you type
- Quick-fix code actions for auto-fixable issues
- Hover documentation for configuration fields
- 808 validation rules across 49 categories, including Pi, Antigravity CLI, Grok Code and Oh My Pi (OMP)
- Commands for server management and rule browsing
- Optional Telescope integration
- `:checkhealth` support

## Requirements

- Neovim >= 0.9
- `agnix-lsp` binary

Install the LSP server:

```bash
# Cargo
cargo install agnix-lsp

# Or download from releases
# https://github.com/agent-sh/agnix/releases
```

## Installation

### lazy.nvim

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

### packer.nvim

```lua
use {
  'agent-sh/agnix',
  config = function()
    require('agnix').setup()
  end,
}
```

### vim-plug

```vim
Plug 'agent-sh/agnix'
```

Then in your `init.lua`:

```lua
require('agnix').setup()
```

### Manual

Copy the `editors/neovim/` directory contents to:

```
~/.local/share/nvim/site/pack/plugins/start/agnix/
```

## Configuration

```lua
require('agnix').setup({
  -- Path to agnix-lsp binary (nil = auto-detect)
  cmd = nil,

  -- Neovim filetypes that may contain agnix files
  filetypes = { 'markdown', 'json' },

  -- Markers for project root detection
  root_markers = { '.git', '.agnix.toml', 'CLAUDE.md', 'AGENTS.md' },

  -- Start LSP automatically when opening a matching file
  autostart = true,

  -- Callback when LSP attaches to a buffer
  on_attach = function(client, bufnr)
    -- Add buffer-local keymaps, etc.
  end,

  -- LSP settings sent to the server
  settings = {
    -- Minimum severity: 'Error', 'Warning', 'Info'
    severity = nil,

    -- Target tool: 'Generic', 'ClaudeCode', 'Cursor', 'Codex'
    target = nil,

    -- Tools to validate for
    tools = nil,

    -- Rule category toggles
    rules = {
      skills = nil,           -- AS-*, CC-SK-*
      hooks = nil,            -- CC-HK-*
      agents = nil,           -- CC-AG-*
      memory = nil,           -- CC-MEM-*
      plugins = nil,          -- CC-PL-*
      xml = nil,              -- XML-*
      mcp = nil,              -- MCP-*
      imports = nil,          -- REF-*
      cross_platform = nil,   -- XP-*
      agents_md = nil,        -- AGM-*
      copilot = nil,          -- COP-*
      cursor = nil,           -- CUR-*
      prompt_engineering = nil, -- PE-*
      disabled_rules = nil,   -- List of rule IDs to disable
    },

    -- Tool version pins
    versions = {
      claude_code = nil,
      codex = nil,
      cursor = nil,
      copilot = nil,
    },

    -- Specification revision pins
    specs = {
      mcp_protocol = nil,
      agent_skills_spec = nil,
      agents_md_spec = nil,
    },
  },

  -- Log level: 'trace', 'debug', 'info', 'warn', 'error'
  log_level = 'warn',

  -- Telescope integration
  telescope = { enable = true },
})
```

The plugin also reads `.agnix.toml` in the project root. The settings above win over it. A change saved in Neovim applies without a restart. A file with an error in it changes nothing, and a message says so.

## Commands

| Command | Description |
|---------|-------------|
| `:AgnixStart` | Start the LSP server |
| `:AgnixStop` | Stop the LSP server |
| `:AgnixRestart` | Restart the LSP server |
| `:AgnixInfo` | Show server status and info |
| `:AgnixValidateFile` | Trigger re-validation of the current file |
| `:AgnixShowRules` | Browse rule categories (Telescope or fallback) |
| `:AgnixFixAll` | Apply all fixes for the buffer in one edit, also those to review, as `agnix --fix-unsafe` does |
| `:AgnixFixSafe` | Apply only the safe fixes for the buffer in one edit, as `agnix --fix-safe` does |
| `:AgnixIgnoreRule {id}` | Disable a rule in `.agnix.toml` |
| `:AgnixShowRuleDoc {id}` | Open rule documentation in the browser |

## Telescope Integration

If [telescope.nvim](https://github.com/nvim-telescope/telescope.nvim) is installed:

```lua
require('telescope').load_extension('agnix')
```

Then use:
- `:Telescope agnix rules` - Browse rule categories
- `:Telescope agnix diagnostics` - View agnix diagnostics

## Supported File Types

The plugin attaches `agnix-lsp` to these files when they are opened, whatever their filetype. A common name attaches only in the directory that makes it an agent file: `.claude/settings.json` does, `.vscode/settings.json` does not. Besides the table, every Markdown, JSON and TOML file below `.pi/`, `.grok/`, `.agents/`, `.agent/`, `_agents/`, `_agent/`, `.gemini/config/`, `.gemini/antigravity-cli/`, `.grok-plugin/`, `.antigravity-plugin/` or a directory `etc/grok/` attaches; the server skips those that are not agent files.

Directory names, and the file names and extensions inside them, match without regard to case, as on the server (`.KIRO/HOOKS/audit.JSON` attaches). A name that counts in any directory, such as `SKILL.md` or `REVIEW.md`, needs its exact case.

A file gets diagnostics only when it is inside the root the plugin gives the server: `agnix-lsp` does not validate a file outside it. The root is the nearest directory above the file that holds one of `root_markers` (`.git`, `.agnix.toml`, `CLAUDE.md`, `AGENTS.md`; the search stops below your home directory), or else Neovim's working directory. So the user-level and system paths in the table (`~/.codex/hooks.json`, `~/.config/opencode/`, `/etc/grok/`) are linted when Neovim's working directory contains them or a marker sits beside or above them (a `CLAUDE.md` in `~/.claude/` is enough for `~/.claude/settings.json`), and not when you open them while working in a project elsewhere.

| Tool | Files |
|------|-------|
| All | `SKILL.md`, `AGENTS.md` (`AGENTS.local.md`, `AGENTS.override.md`), `mcp.json`, `*.mcp.json`, `mcp-*.json` |
| Claude Code | `CLAUDE.md`, `CLAUDE.local.md`, `.claude/settings.json`, `.claude/settings.local.json`, managed settings, `hooks/hooks.json`, `plugin.json`, `.claude-plugin/marketplace.json`, `agents/*.md`, `.claude/rules/**/*.md`, `.claude/commands/**/*.md`, `.claude/output-styles/*.md`, `MEMORY.md` indexes, `.claudeignore`, `REVIEW.md` (also Kiro; linted where the repository shows either tool) |
| Codex CLI | `.codex/config.toml` (`.json`, `.yaml`), `.codex/hooks.json`, `.codex/agents/*.toml`, `.codex/rules/*.rules`, `.codex/prompts/*.md`, `codex/requirements.toml`, `.codex-plugin/plugin.json`, `skills/<skill>/agents/openai.yaml` |
| OpenCode | `opencode.json`, `opencode.jsonc`, `.opencode/agents/**/*.md`, `.opencode/commands/**/*.md`, `.opencode/tools/*.ts` (`.js`), `.opencode/plugins/*.ts` (`.js`), including the singular legacy directories and `~/.config/opencode/` |
| Kiro | `.kiro/steering/**/*.md`, `.kiro/agents/**/*.json` (`.md`), `.kiro/hooks/*.json`, `.kiro/hooks/*.kiro.hook`, `.kiro/settings/mcp.json`, `.kiro/settings/cli.json`, `permissions.yaml`, `.kiro/workflows/*.workflow.json` (`.yaml`, `.yml`), `.kiroignore`, `REVIEW_RULES.yaml`, `POWER.md` and power files, `.amazonq/cli-agents/*.json` |
| GitHub Copilot | `.github/copilot-instructions.md`, `.github/instructions/**/*.instructions.md`, `.github/agents/**/*.md`, `*.agent.md`, `*.chatmode.md`, `.github/prompts/*.prompt.md`, `.github/hooks/*.json`, `.github/copilot/settings.json`, `.github/plugin/plugin.json`, `copilot-setup-steps.yml` |
| Cline | `.clinerules` (file or folder, with workflows and hooks), `.cline/rules/`, `.cline/workflows/`, `.cline/hooks/`, `.clineignore`, `cline_mcp_settings.json` |
| Cursor | `.cursor/rules/**/*.mdc` (`.md`), `.cursor/agents/**/*.md`, `.cursor/hooks.json`, `.cursor/mcp.json`, `.cursor/environment.json`, `.cursor/cli.json`, `~/.cursor/cli-config.json`, `.cursor/permissions.json`, `.cursor-plugin/plugin.json`, `.cursor-plugin/marketplace.json`, `.cursorignore`, `.cursorrules` |
| Amp | `.amp/settings.json` (`.jsonc`), `~/.config/amp/settings.json` (`.jsonc`), managed settings, `.agents/checks/**/*.md`, skill `mcp.json` |
| Gemini CLI | `GEMINI.md`, `.gemini/settings.json`, `.gemini/agents/*.md`, `.gemini/commands/**/*.toml`, `.gemini/policies/*.toml`, `gemini-extension.json`, `.geminiignore`, an extension's `agents/` and `hooks/hooks.json`, and the `commands/` and `policies/` of an extension installed in `.gemini/extensions/` |
| Windsurf (Devin Desktop) | `.devin/rules/**/*.md`, `.devin/workflows/**/*.md`, `.devin/hooks.json` (and the legacy `.windsurf/` equivalents), `~/.codeium/windsurf/memories/global_rules.md`, global workflows, `.windsurfrules` |
| Pi | `.pi/settings.json`, `.pi/models.json`, `.pi/keybindings.json`, `.pi/mcp.json` (and the same files in `~/.pi/agent/`), `.pi/prompts/*.md`, `.pi/themes/*.json`, `SYSTEM.md`, `APPEND_SYSTEM.md` |
| Antigravity CLI | `.agents/mcp_config.json`, `.agents/hooks.json`, `.agents/rules.json`, `.agents/rules/*.md` (also in `.agent/`, `_agents/` and `_agent/`), and the same files, `settings.json` and plugins in `~/.gemini/config/` and `~/.gemini/antigravity-cli/` |
| Grok Build | `.grok/config.toml`, `requirements.toml`, `sandbox.toml`, `lsp.json` (also in `/etc/grok/`), `.grok/personas/*.toml`, `.grok/roles/*.toml`, `.grok/hooks/*.json`, `.grok/rules/*.md`, `.grok/agents/*.md`, `.grok/plugins/`, `.grok/workflows/*.js`, `.grok-plugin/marketplace.json` |
| Oh My Pi (OMP) | `~/.omp/agent/config.yml`, `models.yml`, `keybindings.yml` (and the same files in a project `.omp/`), `.omp/mcp.json`, `.omp/skills/**/*.md`, `.omp/plugins/`, `.omp-plugin/plugin.json`, `.omp-plugin/marketplace.json` |

`REVIEW.md` is linted where the repository shows Claude Code or Kiro, and `REVIEW_RULES.yaml` at the root of a Kiro project.

Not attached: files the server types from a sibling marker, the file's content or configuration, not from its path. Examples: the `commands/` and `policies/` files of a Gemini CLI extension outside `.gemini/extensions/`; the `package.json` of a Pi package and the prompts, themes and skills it names; the files of a standalone Antigravity plugin (marker `.antigravity-plugin/plugin.json`: `rules/*.md`, `mcp_config.json`, `hooks.json`) or Grok Build plugin (marker `.grok-plugin/plugin.json`: `hooks/*.json` other than `hooks.json`, `.lsp.json`, and what its manifest names); JSON with a Pi or Antigravity `$schema`; rules and skills named by an Antigravity discovery manifest; Markdown typed by `[files]` globs in `.agnix.toml`. The agnix CLI checks them.

## Health Check

Run `:checkhealth agnix` to verify your setup.

## Troubleshooting

**agnix-lsp not found**

```bash
# Check if installed
which agnix-lsp   # Unix
where agnix-lsp   # Windows

# Or set the path explicitly
require('agnix').setup({ cmd = '/path/to/agnix-lsp' })
```

**No diagnostics appearing**

1. Verify the file is a supported type (see table above)
2. Run `:AgnixInfo` to check server status
3. Run `:checkhealth agnix` for detailed diagnostics
4. Check `:LspLog` for server errors

**Manual LSP alternative (without this plugin)**

If you prefer using nvim-lspconfig directly:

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

## License

MIT - see [LICENSE](LICENSE)
