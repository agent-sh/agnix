# agnix JetBrains Plugin

JetBrains IDE integration for agnix using LSP4IJ.

<!-- Plugin description -->
Real-time validation for AI agent configuration files in JetBrains IDEs.
Install from the [JetBrains Marketplace](https://plugins.jetbrains.com/plugin/30087-agnix).

Features:

- Validation for `SKILL.md`, `CLAUDE.md`, `AGENTS.md`, `.claude/settings.json`, `*.mcp.json`, `.cursor/rules/*.mdc`, `REVIEW.md`, `REVIEW_RULES.yaml`, and the Markdown, JSON and TOML configuration files of Codex CLI, OpenCode, Kiro, Pi, Grok Build, Oh My Pi (OMP) and other tools
- Diagnostics with quick fixes and hover docs through `agnix-lsp`
- Native Markdown highlighting and preview, including for `SKILL.md`
- Automatic `agnix-lsp` install/update via LSP4IJ server installer flow
- Actions to restart the server, validate current file, and open settings

![agnix diagnostics in JetBrains](https://raw.githubusercontent.com/agent-sh/agnix/main/editors/jetbrains/assets/jetbrains-validation.png)
<!-- Plugin description end -->

## Supported Files

The plugin sends these files to `agnix-lsp`. A common name is sent only in the directory that makes it an agent file: `.claude/settings.json` is, `.vscode/settings.json` is not. Besides the table, the plugin sends every `.mdc` file and every Markdown, JSON and TOML file below `.pi/`, `.grok/`, `.omp/`, `.agents/`, `.agent/`, `_agents/`, `_agent/`, `.gemini/config/`, `.gemini/antigravity-cli/`, `.grok-plugin/`, `.antigravity-plugin/`, `.omp-plugin/` or a directory `etc/grok/`; the server skips those that are not agent files. No other Markdown, JSON, TOML or YAML file is sent.

Directory names, and the file names and extensions inside them, match without regard to case, as on the server (`.KIRO/HOOKS/audit.JSON` is sent). A name that counts in any directory, such as `SKILL.md` or `REVIEW.md`, needs its exact case.

Only files inside the open project are linted. LSP4IJ gives the server the project directory as its root, and `agnix-lsp` does not validate a file outside that root. The user-level and system paths in the table (`~/.codex/hooks.json`, `~/.config/opencode/`, `~/.codeium/windsurf/`, `/etc/grok/`) are sent when you open them, and get diagnostics only when the project you opened contains them, for example your home directory or `~/.codex` itself.

| Tool | Files |
|------|-------|
| All | `SKILL.md`, `AGENTS.md` (`AGENTS.local.md`, `AGENTS.override.md`), `mcp.json`, `*.mcp.json`, `mcp-*.json` |
| Claude Code | `CLAUDE.md`, `CLAUDE.local.md`, `.claude/settings.json`, `.claude/settings.local.json`, managed settings, `hooks/hooks.json`, `plugin.json`, `.claude-plugin/marketplace.json`, `agents/*.md`, `.claude/rules/**/*.md`, `.claude/commands/**/*.md`, `.claude/output-styles/*.md`, `MEMORY.md` indexes, `.claudeignore`, `REVIEW.md` (also Kiro; linted where the repository shows either tool) |
| Codex CLI | `.codex/config.toml` (`.json`), `.codex/hooks.json`, `.codex/agents/*.toml`, `.codex/prompts/*.md`, `codex/requirements.toml`, `.codex-plugin/plugin.json` |
| OpenCode | `opencode.json`, `opencode.jsonc`, `.opencode/agents/**/*.md`, `.opencode/commands/**/*.md`, including the singular legacy directories and `~/.config/opencode/` |
| Kiro | `.kiro/steering/**/*.md`, `.kiro/agents/**/*.json` (`.md`), `.kiro/hooks/*.json`, `.kiro/hooks/*.kiro.hook`, `.kiro/settings/mcp.json`, `.kiro/settings/cli.json`, `permissions.json`, `.kiro/workflows/*.workflow.json`, `.kiroignore`, `REVIEW_RULES.yaml`, `POWER.md` and power files, `.amazonq/cli-agents/*.json` |
| GitHub Copilot | `.github/copilot-instructions.md`, `.github/instructions/**/*.instructions.md`, `.github/agents/**/*.md`, `*.agent.md`, `*.chatmode.md`, `.github/prompts/*.prompt.md`, `.github/hooks/*.json`, `.github/copilot/settings.json`, `.github/plugin/plugin.json`, `copilot-setup-steps.yml` |
| Cline | `.clinerules` (file, or folder of `.md` rules and workflows), `.cline/rules/`, `.cline/workflows/`, `.clineignore`, `cline_mcp_settings.json` |
| Cursor | `.cursor/rules/**/*.mdc` (`.md`), `.cursor/agents/**/*.md`, `.cursor/hooks.json`, `.cursor/mcp.json`, `.cursor/environment.json`, `.cursor/cli.json`, `~/.cursor/cli-config.json`, `.cursor/permissions.json`, `.cursor-plugin/plugin.json`, `.cursor-plugin/marketplace.json`, `.cursorignore`, `.cursorrules` |
| Amp | `.amp/settings.json`, `~/.config/amp/settings.json`, managed settings, `.agents/checks/**/*.md`, skill `mcp.json` |
| Gemini CLI | `GEMINI.md`, `.gemini/settings.json`, `.gemini/agents/*.md`, `.gemini/commands/**/*.toml`, `.gemini/policies/*.toml`, `gemini-extension.json`, `.geminiignore`, an extension's `agents/` and `hooks/hooks.json`, and the `commands/` and `policies/` of an extension installed in `.gemini/extensions/` |
| Windsurf (Devin Desktop) | `.devin/rules/**/*.md`, `.devin/workflows/**/*.md`, `.devin/hooks.json` (and the legacy `.windsurf/` equivalents), `~/.codeium/windsurf/memories/global_rules.md`, global workflows, `.windsurfrules` |
| Pi | `.pi/settings.json`, `.pi/models.json`, `.pi/keybindings.json`, `.pi/mcp.json` (and the same files in `~/.pi/agent/`), `.pi/prompts/*.md`, `.pi/themes/*.json`, `SYSTEM.md`, `APPEND_SYSTEM.md` |
| Antigravity CLI | `.agents/mcp_config.json`, `.agents/hooks.json`, `.agents/rules.json`, `.agents/rules/*.md` (also in `.agent/`, `_agents/` and `_agent/`), and the same files, `settings.json` and plugins in `~/.gemini/config/` and `~/.gemini/antigravity-cli/` |
| Grok Build | `.grok/config.toml`, `requirements.toml`, `sandbox.toml`, `lsp.json` (also in `/etc/grok/`), `.grok/personas/*.toml`, `.grok/roles/*.toml`, `.grok/hooks/*.json`, `.grok/rules/*.md`, `.grok/agents/*.md`, `.grok/plugins/`, `.grok-plugin/marketplace.json` |
| Oh My Pi (OMP) | `.omp/mcp.json`, `~/.omp/agent/mcp.json`, `.omp/skills/**/*.md` (also in `~/.omp/agent/skills/` and `~/.omp/profiles/*/agent/skills/`), `.omp/plugins/`, `.omp-plugin/plugin.json`, `.omp-plugin/marketplace.json` |

`REVIEW.md` is linted where the repository shows Claude Code or Kiro, and `REVIEW_RULES.yaml` at the root of a Kiro project.

Not sent, because their file names cannot be mapped to the server without touching every file of that kind (see below):

| Files | Why |
|-------|-----|
| Grok Build workflows (`.grok/workflows/*.js`), OpenCode tools and plugins (`.ts`, `.js`, `.mts`, `.mjs`, `.cts`, `.cjs`) | Any name with a JavaScript or TypeScript extension |
| `.codex/config.yaml` (`.yml`), Oh My Pi `.omp/{config,models,keybindings}.yml` (`.yaml`, and in `~/.omp/agent/` and `~/.omp/profiles/*/agent/`), Kiro `permissions.yaml`, `.kiro/workflows/*.workflow.yaml` (`.yml`), and misnamed Kiro files in `.yaml`, `.yml`, `.jsonc` or `.json5` | Common or free YAML and JSONC names |
| `.amp/settings.jsonc` | A common JSONC name |
| `.codex/rules/*.rules` | Any name with the `.rules` extension |
| `.clinerules/**/*.txt`, Cline hook scripts (`.clinerules/hooks/`, `.cline/hooks/`) | Any text file name; hook scripts have any extension or none |
| A Codex skill's `agents/openai.yaml` | `openai.yaml` is an ordinary file name too |
| Files the server types from a sibling marker, the file's content or configuration, not from its path, such as the `commands/` and `policies/` files of a Gemini CLI extension outside `.gemini/extensions/`; the `package.json` of a Pi package and the prompts, themes and skills it names; the files of a standalone Antigravity plugin (marker `.antigravity-plugin/plugin.json`: `rules/*.md`, `mcp_config.json`, `hooks.json`) or Grok Build plugin (marker `.grok-plugin/plugin.json`: `hooks/*.json` other than `hooks.json`, `.lsp.json`, and what its manifest names); JSON with a Pi or Antigravity `$schema`; rules and skills named by an Antigravity discovery manifest; Markdown typed by `[files]` globs in `.agnix.toml` | No path pattern can name them |

The agnix CLI and the VS Code extension check all of them.

LSP4IJ, which connects the plugin to `agnix-lsp`, maps a server by file name and asks the plugin about the path afterwards. A file whose name is mapped counts as supported by a language server even when the plugin then declines it: LSP4IJ hides its own "install a language server" suggestion on it and, for plain text and TextMate files, replaces the view provider. A mapping for `*.yaml`, `*.js`, `*.ts`, `*.txt` or `*.rules` would do that to every such file in every project, so beyond Markdown, JSON and TOML the plugin maps only names that say agent file by themselves (`REVIEW_RULES.yaml`, `copilot-setup-steps.yml`, `opencode.jsonc`, `*.kiro.hook`, the ignore files, `.clinerules`, `.windsurfrules`). Names that ordinary files also have (`openai.yaml`, `permissions.yaml`, `config.yaml`) are not mapped. An exact name still has the effect on a file of the same name outside an agent location: a `REVIEW_RULES.yaml` in a subdirectory is sent and the server reports nothing on it, and LSP4IJ shows no suggestion banner on it.

## Requirements

- IntelliJ Platform 2023.3+
- Java 17

## Build From Source

```bash
cd editors/jetbrains
./gradlew test
./gradlew buildPlugin
```

Built plugin zip:

```text
editors/jetbrains/build/distributions/agnix-<version>.zip
```

## Run In Sandbox IDE

```bash
cd editors/jetbrains
./gradlew runIde
```

After the sandbox IDE launches:

1. Open a project with agnix config files.
2. Open `Tools > agnix > Settings`.
3. Confirm diagnostics appear for invalid files and clear after fixes.
4. Use `Tools > agnix > Restart Language Server` and verify reconnect.

## WSL Execution Mode (Windows)

If your project lives inside a WSL distribution (`\\wsl$\Ubuntu\home\you\project`
or `\\wsl.localhost\Ubuntu\...`) and `agnix-lsp` is installed inside that
distribution rather than on Windows, enable WSL execution mode so the server runs
where the files are. This does not require JetBrains Remote Development.

`Settings > Tools > agnix`:

1. Check **Run agnix-lsp inside WSL (Windows only)**.
2. **WSL distribution** - the name as printed by `wsl --list --quiet`, for
   example `Ubuntu`. Leave it empty to reuse the distribution the project itself
   is opened from (derived from its `\\wsl$\` / `\\wsl.localhost\` path).
3. **agnix-lsp path in WSL** - the absolute *Linux* path inside the distribution,
   for example `/home/you/.cargo/bin/agnix-lsp`. Windows paths and relative paths
   are rejected.

Behavior while WSL mode is on:

- The server is started as an argument list through
  `wsl.exe --distribution <name> --exec <path>`. No shell is involved, so spaces
  in the path need no quoting and nothing is interpreted by `bash`.
- Document and workspace URIs are translated at the LSP boundary: UNC paths under
  the selected distribution become plain Linux paths, `C:\src` becomes
  `/mnt/c/src`, and diagnostics coming back from the server are mapped to the
  matching Windows path. If your distribution moves the automount root away from
  `/mnt` (`[automount] root=` in `/etc/wsl.conf`), drive-letter paths outside WSL
  will not map.
- No working directory is passed to `wsl.exe`; `agnix-lsp` takes the workspace
  root from the translated `rootUri`.
- Host-local install and download of `agnix-lsp.exe` are skipped, so the Windows
  binary is not fetched.
- Files opened from a *different* distribution than the configured one are not
  mapped, and the server is not asked to validate them.

Misconfiguration (blank or shell-unsafe distribution name, non-Linux path) is
rejected when you apply the settings, and a launch-time error notification with a
**Settings** action appears if the stored configuration cannot produce a command.

Turning the checkbox off restores the normal host-local launch path exactly as
before.

## Real IDE Test Matrix

Run these checks against real installs (not only sandbox):

1. IntelliJ IDEA Community 2023.3+
2. WebStorm 2023.3+
3. PyCharm Community 2023.3+

For each IDE, verify:

1. Plugin installs from zip without startup errors.
2. `agnix-lsp` auto-download works (with auto-download enabled).
3. Manual path override works (`Settings > Tools > agnix > LSP binary path`).
4. Diagnostics and hover work on supported files.
5. Unrelated `settings.json` files (for example `.vscode/settings.json`) do not activate agnix diagnostics.

On Windows with WSL installed, additionally verify:

1. A project opened from `\\wsl.localhost\<distro>\...` with WSL mode enabled
   starts the server and reports diagnostics at the right lines.
2. Quick fixes applied from the IDE land in the correct file inside the distribution.
3. Disabling WSL mode falls back to the host-local binary with no leftover state.

## Troubleshooting

- If `agnix-lsp` is not detected, set `LSP binary path` explicitly.
- For download issues, verify internet access to GitHub release asset domains.
- Enable trace logging with `Trace level = Messages` or `Verbose`. The messages
  are in the console of `View > Tool Windows > Language Servers > agnix`.
- In WSL mode, confirm the path resolves inside the distribution:
  `wsl --distribution <name> --exec <path> --version`. If that fails, the plugin
  cannot start it either.

### "agnix-lsp could not be started (access denied)" on locked-down Windows

On managed/corporate machines, the OS or a security policy
(AppLocker, Windows Defender Application Control, EDR, or antivirus) can
**block execution** of the auto-downloaded `agnix-lsp.exe` because it lives in a
user-writable location (`%AppData%\...\plugins\agnix\bin\`). This surfaces as a
process-launch failure:

```text
Cannot run program "...\plugins\agnix\bin\agnix-lsp.exe": CreateProcess error=5, Access is denied
```

`error=5` is the Win32 `ERROR_ACCESS_DENIED` code (the trailing text is localized,
e.g. Danish "Adgang nægtet"). Note this is *access denied*, not *file not found*
(`error=2`) — the binary downloaded fine; the OS is refusing to run it.
**Upgrading the IDE does not fix this** — it is an OS/security-policy decision.

Resolve it by running `agnix-lsp` from an allowed location:

1. Get `agnix-lsp` into an execution-allowed directory — download
   `agnix-lsp-x86_64-pc-windows-msvc.zip` from the
   [GitHub releases](https://github.com/agent-sh/agnix/releases) and extract it to
   a whitelisted path (e.g. `C:\Program Files\agnix\`), or use `%USERPROFILE%\.cargo\bin`.
   (`cargo install agnix-cli` installs the CLI, not the LSP server, so use the
   release asset.)
2. In the IDE: **Tools → agnix → Settings → LSP binary path** → point it at the
   full absolute path to that executable, e.g. `C:\Program Files\agnix\agnix-lsp.exe`
   (not just `agnix-lsp.exe`), then restart the language server (`Tools → agnix →
   Restart Language Server`). The configured path takes priority over the blocked
   auto-downloaded copy.
3. Alternatively, ask IT to allowlist the binary or the `%AppData%` plugin path.
