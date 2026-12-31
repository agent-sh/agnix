---
title: API Reference
description: "agnix CLI flags, output formats, MCP server tools, and LSP capabilities."
---

# API Reference

## CLI

```bash
agnix [OPTIONS] [PATH]
```

### Options

| Flag | Description |
|------|-------------|
| `[PATH]` | Directory or file to validate (default: `.`) |
| `--target <TOOL>` | Single tool focus (`generic`, `claude-code`, `cursor`, `codex`, `kiro`) |
| `--fix` | Apply only HIGH confidence fixes |
| `--dry-run` | Preview fixes without modifying files |
| `--fix-safe` | Same as `--fix`, stated explicitly |
| `--fix-unsafe` | Apply all fixes, including MEDIUM and LOW confidence fixes |
| `--show-fixes` | Show proposed fix diffs in text output |
| `--format <FMT>` | Output format: `text` (default), `json`, `sarif` |
| `--strict` | Treat warnings as errors (exit code 1) |
| `--config <PATH>` | Config file path (default: `.agnix.toml`) |
| `--watch`, `-w` | Watch mode - re-validate on file changes |
| `--locale <LOCALE>` | Set output locale, e.g. `en`, `es`, `zh-CN` |
| `--list-locales` | List supported locales and exit |
| `--max-files <N>` | Maximum number of files to validate |
| `--verbose`, `-v` | Verbose output |
| `--version` | Print version |
| `--help` | Print help |

### Subcommands

| Command | Description |
|---------|-------------|
| `agnix validate [PATH]` | Validate agent configs explicitly |
| `agnix init [--force]` | Initialize a config file. An existing file is replaced only with `--force` |
| `agnix eval <FILE>` | Evaluate rule efficacy against labeled test cases |
| `agnix schema [--output FILE] [--fix]` | Output or regenerate JSON Schema for `.agnix.toml` |
| `agnix tools check` | Check configured tool versions |
| `agnix tools detect` | Detect installed tool versions |
| `agnix telemetry <status\|enable\|disable>` | Manage telemetry settings |

### Output formats

- **text** - Human-readable terminal output with colors
- **json** - Machine-readable JSON object with diagnostics and summary metadata (e.g. version, files_checked, diagnostics, config_warnings, summary, category, rule_severity, applies_to_tool)
- **sarif** - SARIF format for GitHub Code Scanning integration

## MCP server

```bash
cargo install agnix-mcp
agnix-mcp
```

The MCP server exposes these tools:

| Tool | Description |
|------|-------------|
| `validate_file` | Validate a single configuration file |
| `validate_project` | Validate all config files in a project |
| `get_rules` | List all available validation rules |
| `get_rule_docs` | Get documentation for a specific rule |

Both validation tools read the project's `.agnix.toml` on every call: the nearest one from the requested path up to its repository root, else the one in the server's working directory. The `tools` and `target` arguments override it only when given. A config that does not load is returned as an error.

`extend` may name a file outside the server's working directory. The server never quotes such a file: when the config then does not load, the error names the file but not the reason. Run `agnix` on the command line to see it.

The server does not search for a config above its working directory, as the CLI does. When there is one and the working directory has none, `note` in the result names it.

When `validate_file` did not validate the file, `files_checked` is 0 and `skipped` says why: agnix has no rules for that kind of file, `[files] exclude` covers it, or the path is a folder.

## LSP server

```bash
cargo install agnix-lsp
agnix-lsp
```

Supported LSP capabilities:

- `textDocument/publishDiagnostics` - real-time validation
- `textDocument/codeAction` - a `quickfix` for each fixable finding, and on
  request one edit for the whole document: `source.fixAll.agnix` with the safe
  fixes that delete nothing (for use on save), `source.agnix.fixAllSafe` with
  the fixes of `--fix-safe`, `source.agnix.fixAllUnsafe` with those of
  `--fix-unsafe`. They need a client with
  `workspace.workspaceEdit.documentChanges`
- `textDocument/hover` - rule documentation on hover
- `workspace/didChangeConfiguration` - runtime config updates
- `workspace/didChangeWatchedFiles` - applies a changed `.agnix.toml`
- `workspace/executeCommand` - project-level validation (`agnix.validateProjectRules` command)

## References

- [SPEC.md](https://github.com/agent-sh/agnix/blob/v0.69.0/SPEC.md) - full technical specification
- [MCP Protocol](https://modelcontextprotocol.io) - MCP specification
