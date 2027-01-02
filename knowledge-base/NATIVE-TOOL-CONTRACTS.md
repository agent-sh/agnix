# Pi, Antigravity CLI, Grok Code and Oh My Pi contracts

First verified on 2026-10-29; the counts are as of 2026-12-05. These four tools have 76 rules: 19 Pi, 18 Antigravity CLI, 25 Grok Code and 14 Oh My Pi (OMP). Tiers remain the owner's maintenance priorities: Pi A, Antigravity CLI B, Grok Code B and OMP B.

## Qualified sources

| Tool | Qualification | Primary contracts |
|---|---|---|
| Pi | [v1.11.0 settings and models schemas](https://github.com/earendil-works/pi/tree/v1.11.0/packages/coding-agent/schemas), v1.8.0 for other schemas | [Configuration](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/configuration.md), [settings](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/settings.md), [schemas](https://github.com/earendil-works/pi/tree/v1.8.0/packages/coding-agent/schemas), [native parsers](https://github.com/earendil-works/pi/tree/v1.8.0/packages/coding-agent/src/core) |
| Antigravity CLI (`agy`) | 1.5.29 installer manifest and current documentation | [Settings](https://antigravity.google/docs/settings?tab=cli), [settings schema](https://antigravity.google/schemas/v1/settings.json), [plugin schema](https://antigravity.google/schemas/v1/plugin.json), [rules](https://antigravity.google/docs/rules), [MCP](https://antigravity.google/docs/mcp), [hooks](https://antigravity.google/docs/hooks), [subagents](https://antigravity.google/docs/subagents) |
| Oh My Pi (OMP) | [v19.9.1](https://github.com/can1357/oh-my-pi/tree/v19.9.1) | [Models schema bundle](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/models-config-schema-bundle.ts), [MCP schema](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/mcp-schema.json), [Settings](https://omp.sh/docs/settings), [Models](https://omp.sh/docs/models), [Keybindings](https://omp.sh/docs/keybindings), [MCP config](https://omp.sh/docs/mcp-config), [Marketplace](https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/marketplace.md) |
| Grok Code (Grok Build CLI, `grok`) | Public source snapshot `2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8`, reconciled with released CLI 2.0.9 | [Source](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8), [bundled guides](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-pager/docs/user-guide), [settings](https://docs.x.ai/build/settings/reference), [released changelog](https://grok.com/product/build/changelog), [unified installer](https://x.ai/cli/unified/install.sh) |

The Grok source snapshot predates the latest released CLI. Released additions take precedence over that snapshot: command-hook `args`, `keys.vim`, and retirement of `ui.simple_mode` are reconciled against the changelog. The 1.0.89 reconciliation (verified 2026-11-20) adds the 1.0.78-1.0.89 changelog items that touch a validated surface: `keys.vim = "all"` (`/vim-mode all`, 1.0.79), the `minimal` built-in sandbox profile (1.0.82, GRK-SBX-001's reserved names) and the MCP `headers_helper` string command (1.0.88). The remaining changelog items in that range are TUI/dashboard behavior, command output and installer fixes with no static config surface; the 1.0.90-1.0.92 reconciliation (verified 2026-11-25) adds the 1.0.90 contract change, "unknown keys in sandbox.toml are reported as errors" (GRK-SBX-002 closed shape for grok-code pins of 1.0.90 or later and unpinned files), and types `workspace_write` as a boolean from its 1.0.82 introduction (the bundled CLI guide's field table), which also adds `minimal` to the `extends` values. The 1.0.91 and 1.0.92 items are runtime, UI and model behavior with no static config surface. The 1.0.93-2.0.9 reconciliation (verified 2026-12-05) covers Grok Build 2.0, which "unifies the Grok Build terminal interface with Cursor's upgraded agent harness" (2.0.5). Its installer selects `[cli] channel = "unified"` or `"unified-alpha"` and defines the matching `[cli.channels.<name>]` table, so `cli.channel` is an open string: GRK-CFG-003 reports only a name that is neither public (blank, `stable`, `alpha`, `enterprise`) nor defined under `[cli.channels]` in the same file. The `--sandbox enabled` (2.0.6) and `--sandbox disabled` (1.0.94) flag values reserve no profile name. The other items in that range are commands, flags, headless output, sign-in and TUI behavior that change no validated file. JavaScript workflows in `.grok/workflows/<name>.js` and `$GROK_HOME/workflows/<name>.js` are checked by GRK-WF-001 to GRK-WF-004 for grok-code pins of 2.0.5 or later and unpinned files. The changelog moved to grok.com/product/build/changelog, and on 2026-12-05 the installer feeds were ahead of it (unified 2.0.13, legacy stable 1.0.104) with no published notes for those builds. Version-dependent advice uses the optional `tool_versions.grok_code` pin. An omitted pin uses the current qualified contract. Older releases have not been independently qualified by this onboarding.

Pi and Antigravity publish machine-readable schemas. Agnix bundles seven normalized constraint files, with source and normalized SHA-256 digests in [`sources.json`](../crates/agnix-core/src/schemas/vendor/sources.json). Grok's static schema is derived by agnix from its public parsers and guides. It is not a vendor-published schema. OMP publishes the MCP JSON schema and the models ArkType bundle; its settings constraint (`omp-settings.json`) is derived from the upstream `register({...})` declarations, and its keybinding action list (`omp-keybindings.json`) is extracted from the keybinding tables. Both are qualified to v19.9.1; all 123 enum settings in the 721-setting contract carry their full value lists.

## Static validation surfaces

| Tool | Files and resource roots | Rule groups |
|---|---|---|
| Pi | User `~/.pi/agent/` or `$PI_CODING_AGENT_DIR`; project `.pi/`; settings, models, keybindings, MCP, package manifests, JSON themes, Markdown prompts and skills | `PI-CFG`, `PI-MDL`, `PI-KB`, `PI-MCP`, `PI-PKG`, `PI-TH`, `PI-PR`, `PI-SK`, applicable shared skill/MCP rules |
| Antigravity CLI | `~/.gemini/antigravity-cli/` settings and keybindings; `.agents/`, `.agent/` and `~/.gemini/config/` rules, registries, MCP and hooks; native agents and plugin manifests | `AGY-CFG`, `AGY-KB`, `AGY-MCP`, `AGY-PL`, `AGY-HK`, `AGY-RL`, `AGY-AG`, applicable shared skill/MCP rules |
| Grok Code | `.grok/`, `$GROK_HOME`, system `/etc/grok/requirements.toml`; TOML settings, roles, personas and sandbox profiles; JSON hooks, marketplace indexes and LSP config; plugin manifests, Markdown agents, rules and skills; JavaScript workflow modules | `GRK-CFG`, `GRK-SBX`, `GRK-MCP`, `GRK-HK`, `GRK-PL`, `GRK-AG`, `GRK-SK`, `GRK-WF`, applicable shared skill/MCP rules |
| Oh My Pi (OMP) | User `~/.omp/agent/` or `$PI_CODING_AGENT_DIR` (default profile only), `$PI_CONFIG_DIR` root; project `.omp/`; YAML settings, models and keybindings; JSON MCP, plugin manifests and `.omp-plugin/` marketplaces | `OMP-CFG`, `OMP-MDL`, `OMP-KB`, `OMP-MCP`, `OMP-PL`, applicable shared skill rules |

Rules validate configuration and local metadata. They do not run extensions, launch servers, authenticate, execute command references, infer credentials or contact model providers. Unknown extension fields remain open where the native client accepts them. A valid file does not establish project trust or prove that a referenced executable is installed.

Authentication/session stores, including Pi's manually editable `auth.json`, remain outside these rules. Grok `pager.toml` renderer settings, Antigravity App-only sidecars and SDK program configuration are also outside CLI agent-file validation. This inventory describes implemented coverage, not every file a tool can read.

### Pi

- Settings, keybindings, themes, packages and MCP use strict JSON with an optional BOM. `models.json` follows Pi's distinct parser: line comments and trailing commas are accepted; block comments are rejected.
- Settings, model providers, bindings and themes use the tagged published schemas, plus parser-backed checks for requirements those schemas do not encode.
- Project settings that only apply globally receive an advisory. User MCP login credentials cannot be selected by project files. Partial project MCP overrides do not need to repeat an inherited transport.
- Environment/header values beginning with `!` are runtime command references. Agnix recognizes the reference without executing it or reporting its literal text as a credential.
- Package metadata recognizes both a `pi` resource object and the `pi-package` keyword. A `pi` object without resource lists (only `changelogPath` or gallery media) keeps directory auto-discovery. Package paths resolve from the package root. Manifest globs discover resources; top-level settings globs filter resources found through plain paths. Exclusions and exact overrides preserve native precedence.
- Declared themes keep their theme subtype even if named `models.json` or `mcp.json`. They do not become model or MCP configurations. Custom prompt and skill paths retain their native metadata rules.
- Conventional prompt/theme directories load immediate children. Recursive loading requires a declared resource root. A skill directory's first `SKILL.md` ends traversal of that subtree; reference Markdown stays reference material.
- Pi reads an actual string description. An omitted, empty or non-string skill name falls back to the directory. Claude-only fields ignored by Pi do not make the skill's YAML invalid.
- Theme checks cover missing variables, cycles, ANSI indexes and the native color literal forms. Prompt empty/null headers follow native body fallback.

### Antigravity CLI

- The native CLI is distinct from legacy Gemini CLI. Global MCP is `~/.gemini/config/mcp_config.json`; project MCP is `.agents/mcp_config.json`. MCP and hooks placed inside CLI `settings.json` are ignored by the client and receive an advisory.
- MCP supports stdio and Streamable HTTP. Negative timeouts disable the timeout and zero uses the default. Legacy SSE fields are not accepted as native Streamable HTTP configuration.
- Settings and plugin schemas do not by themselves establish fatal runtime behavior. Malformed permission resources, unknown formatter fallback, ignored logo values and folder-loaded plugin name fallback use advisories where appropriate.
- `~/.gemini/config/config.json` checks the documented `cliRemoteControlHostname` field's type without starting or restarting the daemon.
- Hooks use native event maps, tool matcher groups and direct handlers. A command handler's `type` may be omitted where the native format permits it.
- Modular rules use `always_on`, `model_decision`, `glob` or `manual`. Default rule discovery is flat. Nested or external rules require registry entries, including inherited registries and relative include/exclude lists. Project registry paths resolve from the folder that contains `.agents/`, then from the repository root; `~/.gemini/config/rules.json` entries resolve from `~/.gemini/config/`, and `~` is not expanded. A folder entry registers its direct children only; nested rules need an `include_only` entry. `include_only` and `exclude` items match a file name with or without `.md` or a relative path, without wildcards. Antigravity also reads the `.agent/`, `_agents/` and `_agent/` folders.
- `@[label](path)` includes resolve from the containing rule; `~/` resolves from the user home. Included frontmatter is stripped before byte counting. Expansion uses the configured filesystem, rejects symlink reads, detects cycles and shares agnix's existing aggregate read limit. An unavailable expansion leaves the expanded size unknown.
- Agent model values remain open strings. Official examples use both aliases and full model IDs; an invented closed model list would reject valid agents.

### Grok Code

- User settings and project settings have different scopes. Project `config.toml` contributes MCP servers, plugins, permissions and `mcp.max_output_bytes`. User settings belong under `$GROK_HOME` or the default user directory.
- Managed ZDR video storage checks required S3-compatible storage fields and credential-object shapes. Diagnostics never include credential values. The undocumented minimum URL lifetime is not invented as a constraint.
- The bypass-permissions lock is effective only in the native system policy file. An unrelated ancestor named `etc/grok` does not establish system scope.
- MCP timeouts and per-tool timeout maps use unsigned integers. Blank commands/URLs and malformed inline agent MCP configurations receive native diagnostics.
- Hooks accept documented event aliases, command and HTTP handlers, and released command arguments. Ignored-event matchers do not receive false regex errors. `failClosed: true` is reported outside `PreToolUse` and `UserPromptSubmit`, where the hooks guide says it is ignored (GRK-HK-004).
- A workflow is a `.js` file directly in a `workflows` folder of `.grok/` or `$GROK_HOME`. Only its front-matter comment is read: the module body is never parsed or run. The public workflows guide establishes the placement of the comment, the four keys, the required `name` and `description`, the name's form and file name, and distinct phase titles. The comment's exact shape, the BOM refusal and the size limits come from the guide and loader messages inside the 2.0.13 binary, recorded with the rules in VALIDATION-RULES.md.
- Plugin paths must stay within their plugin root. In-root absolute paths are accepted when the root can be established. Plugin versions are opaque strings rather than an invented SemVer requirement.
- Declared hook, MCP and LSP component paths establish their JSON format independently of the filename suffix, including extensionless files and names ending in `.toml`.
- Grok skill names normalize spaces and underscores to hyphens. Omitted names and descriptions use the native fallback behavior. `allowed-tools` is advisory metadata rather than an enforced runtime sandbox.
- Agent metadata preserves the native YAML scalar coercion for typed strings. Recovery objects require the complete native field set. Plugin agents cannot gain privileged MCP, hooks or bypass permission settings through their own metadata.
- Marketplace indexes and LSP maps use their own contracts; they are not parsed as hook files. Static LSP checks cover documented command/argument types, transports, extension maps, aliases and timeout fields.

### Oh My Pi (OMP)

- OMP's settings, models and keybindings are YAML, unlike Pi's JSON. YAML is converted to a JSON value before validation, so diagnostics report the top-level key's line rather than a precise span. Unknown containers are flagged once, at the container, when nothing below them matches a known setting.
- Settings validation is derived, not published: 721 settings extracted mechanically from the upstream `register({id, type, ...})` declarations (v19.9.1, including the domain `settings.ts` files imported by `config/all-settings.ts`), including credential flags. All 123 enum settings carry full value lists, so enum values are checked, not only types.
- Credential-shaped settings (for example `live.apiKey`) and provider `apiKey` values must use environment references (`$VAR`, `env:`, `${...}`), not literals.
- Keybinding actions come from the upstream keybinding tables (v19.9.1). A binding is a chord string or an array of chords; an empty array unbinds. Chords are modifiers (`ctrl`, `alt`, `shift`, `super`, and `meta`/`cmd`/`option` synonyms) joined with `+` to a final key.
- MCP uses the vendored published schema; secrets in credential fields, secret-named `env` entries and `headers` are reported when literal.
- The MCP schema `$schema` URL points at the `main` branch, not a tag; agnix vendors the v19.9.1 copy and never fetches user-provided schema URLs.
- TypeScript extensions and hooks are runtime code and are outside static validation, as with Pi extensions. Themes, prompts and skill frontmatter beyond shared skill rules are deferred to a follow-up.

## Discovery and interfaces

Recognized `$schema` IDs select bundled Pi or Antigravity contracts. Pi's `mcp.json` schema ID (`https://pi.dev/schemas/mcp.schema.json`, published with v1.8.0) selects the PI-MCP rules. Its bundled copy supplies the field names for PI-MCP-007 and is not compiled as a validator, since Pi keeps unknown fields at load time. A generic MCP file moves to Pi only by that exact ID, and a file another client reads from its location (`.mcp.json`, `mcp-config.json`, or an MCP file under `.cursor/`, `.vscode/`, `.github/`, `.claude/`, `.codex/`, `.copilot/` or `.kiro/`) keeps that client's rules. Agnix never fetches a user-provided schema. Renamed schema-tagged JSON documents work in explicit-file validation, project scans and editor buffers. Explicit `[files]` exclusions take precedence.

Editor buffer content replaces the saved copy during classification and validation, including package ownership. Adding, changing or removing metadata cannot leave stale disk ownership active in that document.

The CLI accepts `pi`, `antigravity` (`agy`) and `grok-code` (`grok`). The config schema, VS Code selector/settings, language server configuration, WebAssembly tool list and editor path recognition include the new tools. All interfaces use the same core validators.

## Monitoring

Release tracking uses Pi's stable GitHub tags, the Antigravity installer's platform manifest and the official Grok Build RSS feed. Structured extractors ignore unrelated version numbers and fail when source markers are missing. HTTP failures do not produce partial baseline updates.

Pi schemas, including the `mcp.json` schema, join A-tier specification checks. Antigravity schemas/rules and Grok's reference join B-tier checks. A/B source checks run weekly on Wednesday; D-tier checks remain monthly. A detected change requires review before advancing the baseline.

Source freshness is separate from coverage. A release marker or a downloaded blog does not establish a new rule. Constraints in the catalog cite the particular schema, parser or documentation page that supports them.
