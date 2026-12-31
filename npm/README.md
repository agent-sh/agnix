# agnix

Linter for AI agent configurations. Validates SKILL.md, CLAUDE.md, hooks, MCP, and more.

**794 rules** | **Real-time validation** | **Auto-fix** | **Multi-tool support**

## Installation

From 0.63.0 this package is published as `@avifen/agnix`. The unscoped `agnix` package stays at 0.62.0.

```bash
npm install -g @avifen/agnix
```

Or run directly with npx:

```bash
npx @avifen/agnix .
```

## Usage

### Command Line

```bash
# Lint current directory
agnix .

# Lint specific file
agnix CLAUDE.md

# Auto-fix issues
agnix --fix .

# JSON output
agnix --format json .

# Target specific tool
agnix --target cursor .
```

### Node.js API

```javascript
const agnix = require('@avifen/agnix');

// Async lint. Rejects when agnix could not lint, for example on a missing path.
// The error carries the message of agnix and its exit code in error.exitCode.
const result = await agnix.lint('./', { target: 'claude-code' });
console.log(result.summary.errors, result.diagnostics);

// Sync run
const { stdout, exitCode } = agnix.runSync(['--version']);

// Get version
console.log(agnix.version());
```

## Supported Files

| File | Tool |
|------|------|
| `SKILL.md` | Claude Code |
| `CLAUDE.md`, `CLAUDE.local.md`, `AGENTS.md`, `AGENTS.local.md`, `AGENTS.override.md` | Claude Code, Codex |
| `.claude/settings.json`, `.claude/settings.local.json` | Claude Code |
| `plugin.json` | Claude Code |
| `*.mcp.json`, `mcp.json`, `mcp-*.json` | All |
| `.github/copilot-instructions.md`, `.github/instructions/*.instructions.md` | GitHub Copilot |
| `.cursor/rules/*.mdc`, `.cursorrules` | Cursor |

## Options

```
agnix [OPTIONS] [PATHS]... [COMMAND]

Commands:
  validate   Validate agent configs
  init       Initialize config file
  eval       Evaluate rule efficacy against labeled test cases
  explain    Explain a validation rule by ID
  telemetry  Manage telemetry settings (opt-in usage analytics)
  schema     Output JSON Schema for configuration files
  tools      Check or detect tool versions against `[tool_versions]` in `.agnix.toml`

Common options:
  -s, --strict
  -t, --target <pi|antigravity|grok-code|generic|claude-code|cursor|codex|kiro>
  -c, --config <CONFIG>
      --fix
      --dry-run
      --fix-safe
      --fix-unsafe
      --format <text|json|sarif|github>
  -w, --watch
  -v, --verbose
  -V, --version
  -h, --help
```

Run `agnix --help` for the full command reference.

## Links

- [GitHub Repository](https://github.com/agent-sh/agnix)
- [Validation Rules](https://agent-sh.github.io/agnix/docs/rules)
- [VS Code Extension](https://marketplace.visualstudio.com/items?itemName=avifenesh.agnix)

## License

MIT OR Apache-2.0
