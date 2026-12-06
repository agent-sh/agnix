# Release review - 2026-12-05

The release watcher had nine open issues: Claude Code (#1930), OpenCode 2 (#1931), Antigravity CLI (#1933), Codex CLI (#1934), Kimi Code (#1935), Pi (#1936), Cursor (#1952), Gemini CLI (#1953) and Kiro CLI (#1954). Every tracked entry in `.github/tool-release-baselines.json` was compared with its live source, not only the nine, and that found one tool the watcher had stopped seeing: Grok Build moved from 1.0.92 to 2.0.x on a feed the extractor could no longer read. For tools with public source the tagged config schema or loader was diffed between the baseline and the latest tag; release-note prose and the watcher's relevance guess were not trusted. Several findings below are older than this window and were missed by earlier reviews. They are marked as such.

| Issue | Reviewed marker | Finding |
| --- | --- | --- |
| #1930 | Claude Code v2.1.335, v2.1.336, v2.1.337 (was v2.1.334) | New `Interrupt` hook event (false CC-HK-001). Two new managed-only keys and one launch-only environment variable for CC-SET-034. Older drift in the CC-SET-034 lists and in three tool-name lists. |
| #1934 | Codex CLI 0.174.0 (was 0.173.0) | Seven feature flags, one `[tui]` key, one MCP server key and the `[gateway]` requirements table were reported as unknown. `additionalContextLimit` on `mcp_tool` handlers was unchecked. Older drift in `requirements.toml` keys, three root tables, `transparent_tcp` and `windows.sandbox = "mxc"`. |
| #1931 | OpenCode 2 v2.4.4, v2.4.5 (was v2.4.3) | Two new policy actions were reported as invalid (OC-POL-001). Older: `websearch.use` (2.2.6) was missing from the same list, and OC-AGM-003 has been wrong since 2.3.1 restored the CLAUDE.md fallback. |
| #1954 | Kiro CLI 3.8.1 (was 3.8.0) | Baseline only. |
| #1936 | Pi v1.8.0 (was v1.7.0) | New per-server `protocol` field was unchecked (PI-MCP-002). The new `mcp.json` schema ID was not recognized. |
| #1933 | Antigravity CLI 1.5.23, 1.5.24, 1.5.25 (was 1.5.22) | `colorScheme: "adaptive"` was reported as invalid (AGY-CFG-002). Older: the bundled settings constraints had lost `title`, and an Agent Plugins `hooks.json` inside a plugin was checked as native hooks. |
| #1935 | Kimi Code 2.9.0 (was 2.8.1) | Baseline only; no validator exists yet. |
| #1952 | Cursor 3.33.23 (was 3.32.25) | Baseline only. The Cursor CLI reference pages now redirect to Grok Build pages, so three rules cite archived copies. |
| #1953 | Gemini CLI v0.72.0 (was v0.71.1) | Baseline only. |
| none | Grok Build 2.0.9 (was 1.0.92) | The feed moved and the extractor returned no version. `cli.channel` written by the 2.0 installer was reported by GRK-CFG-003. |

OpenCode 1 (v1.19.6), Cline (v4.1.28), GitHub Copilot (v0.43.0) and the Agent Skills specification (`217be548739f`) have not moved. Muse Code is monitored by hand; its changelog's top entry is 1.4.25 and there is no validator.

## Claude Code: v2.1.334 to v2.1.337

All three releases were read in full from the releases API, and `CHANGELOG.md` matches them bullet for bullet. The tag diff changes only `CHANGELOG.md`, `feed.xml` and `mods/**`; the config-relevant file is `mods/types/claude-code.d.ts`.

### The Interrupt hook event

v2.1.335: "Added an `Interrupt` hook event that fires when a turn is interrupted and says whether a person, another session or the system stopped it". The type declarations (`mods/types/claude-code.d.ts`) declare `InterruptHookInput` with `source: 'user' | 'session' | 'system'` and "Its output is ignored", and list it in the 35-name `HookInput` union. They already did at v2.1.334, so they do not date the event. The binaries do: the 2.1.334 event list has 34 names and `claude plugin validate` on a `hooks/hooks.json` with `Interrupt` says "unknown hook event; entry ignored at runtime", while 2.1.336 and 2.1.337 list `Interrupt` and accept it. The live hooks reference still has 34 event headings, so the docs lag the binary.

`VALID_EVENTS` had 34 names, so CC-HK-001 reported a hook that is valid from 2.1.335. `Interrupt` joins `VALID_EVENTS` and `MATCHER_EVENTS`, with a version gate at 2.1.335 and the matcher values `user`, `session` and `system` for CC-HK-025. The matcher field is not documented yet: the 2.1.336 and 2.1.337 binaries select it with `case"SessionStart":case"Interrupt":return e.source`, and the value set is the `source` type in the declarations. The gate's existing message ("ignore it with a dialog at start") is only true for `PreSkillShellCommand`, so `Interrupt` has its own message: older versions do not know the event and the hook never runs there. `PROMPT_EVENTS` and `AGENT_EVENTS` are unchanged, because nothing documents prompt or agent hooks on this event; such a hook is a CC-HK-002 error. That rests on the "output is ignored" line only.

### CC-SET-034: settings scope and env lists

- `disableWindowsBashCommandSplit` (notes of v2.1.335 and v2.1.336) and `allowedAdminConsoleOrgUUIDs` (v2.1.336) are managed-only in the settings reference. Both join `SCOPED_KEYS`.
- `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR` (v2.1.337) is named among the variables "which Claude Code reads from the launch environment only". It joins `ENV_IGNORED_EVERYWHERE`.
- Older drift, found by parsing all 255 rows of the settings index: `attributionProjectPolicy`, `disableDirectMcpSkills`, `disableRemotePreviewScripts` and `enforceAnthropicSignIn` (managed); `axScreenReader`, `permissions.denyInsteadOfPrompting` and `sshHostCommands` (user or managed); `sandbox.allowNestedUserNamespaces`, where only `true` is ignored in repository files. Seven environment variables were missing from the ignored-everywhere list, and `OTEL_RESOURCE_INCLUDE_HOST`, the three `CLAUDE_CODE_OAUTH_*` variables and the `CLAUDE_AX_` prefix from the ignored-in-repository list. All are added. The settings reference has no archived copy after the last baseline, so the index could be compared with agnix's lists but not dated.

### Tool names

The tools reference (54 names on 2026-12-05) lists `ListPlugins`, `ListSkills`, `REPL`, `SearchPlugins`, `SearchSkills`, `SuggestPluginInstall`, `SuggestSkills` and `propose_skills`, and says its names "are the exact strings you use in permission rules, subagent tool lists, and hook matchers". The first seven rows are absent from the Wayback capture of 2026-11-19 and present on 2026-12-02. All eight were missing from the agent and skill tool lists (CC-AG-009, CC-AG-010, CC-SK-008), and the first seven from the permission-rule list (CC-SET-035, which exempts names with an underscore); the skill list also lacked `SendFeedback`. All are added, and the regression test carries the 54 names of the page. `BUILTIN_TOOLS` for the CC-HK-025 case check was not in scope and is unchanged.

### Checked and unchanged

Skill `background: false` (v2.1.337) is already a known field. The 19 documented agent fields, the plugin manifest fields and the settings enums behind the CC-SET rules match the live pages. New hook input fields, mod events and CLI additions are not config.

### Proposals (no rule added)

- A low-severity plugin rule for a top-level `bin/` folder with files: v2.1.336 added the `claude plugin validate` warning "claude.ai refuses a plugin with files in its bin/ folder, though Claude Code loads it".
- A managed-file check that `allowedAdminConsoleOrgUUIDs` is ignored "in a source that also sets `forceLoginOrgUUID`".
- The REVIEW.md proposal of 2026-12-02 stands, and now has a second reader: Kiro's reviewer preview reads `REVIEW.md` and `REVIEW_RULES.yaml`.
- Plugin hooks that reach outside the plugin with `../` (v2.1.335 says such a hook fails in cloud sessions).

## Codex CLI: 0.173.0 to 0.174.0

There is no release between the two tags. `codex-rs/core/config.schema.json` was diffed structurally, with the hooks, features, config, plugin and skills sources.

Added by 0.174.0, and gated at 0.174.0 so an older pin keeps the old behavior:

- Seven `[features]` keys: `code_mode_all_tools_schema`, `code_mode_mcp_result_dedup`, `compact_filesystem_context`, `defer_image_generation`, `guardian_native_action_framing`, `statsig_gates`, `web_search_indexed_default` (`codex-rs/features/src/lib.rs`). Each produced CDX-CFG-006 and CDX-CFG-011.
- `tui.default_cloud_environments` and `mcp_servers.<name>.http_headers_helper_env_vars` (CDX-CFG-006).
- `[gateway]` in `requirements.toml` (`codex-rs/config/src/config_requirements.rs`; CDX-REQ-001).
- `additionalContextLimit` on `mcp_tool` handlers (`codex-rs/protocol/src/hooks.rs`, schema range 1 to 10000). The loader ignores it on events that cannot emit additional context and clamps `0` or a value above 10000 to 10000 with a warning, so `0` does not turn spilling off for MCP hooks as it does for command hooks. agnix read the field only on command handlers. It is now checked on MCP handlers: wrong type is CDX-HK-000, the other two cases are CDX-HK-004, the clamp with a new message.

Older drift, ungated:

- CDX-REQ-001's key list was pinned to 0.146.0. Sixteen fields of `ConfigRequirementsToml` added between 0.146.0 and 0.173.0 are accepted.
- `network_proxy` is the documented table and `experimental_network` is its alias. CDX-REQ-004 read only the alias; it reads both.
- Root `[code_mode]`, `[responses]` and `[rollout_trace]` (in the schema from 0.171.0), `transparent_tcp` in a permission profile's network table, and `windows.sandbox = "mxc"`.

`features.send_message_to_user_async` now also takes a table; agnix type-checks only one feature value, so the table form already passes. Hook events, the plugin manifest, agent TOML, AGENTS.md handling and the rules grammar are unchanged. `tui.whimsy` is in agnix's list but in no sampled schema; whether Codex still parses it was not checked, so it stays.

Proposal: a rule for `http_headers_helper_env_vars`. `validate_http_headers_helper_grants` makes a non-empty list a config-load error when the entry lacks `url` or an absolute `http_headers_helper` path, or when a name is empty or contains `=` or NUL.

## OpenCode 2: v2.4.3 to v2.4.5

The tag tarballs were diffed (`packages/schema/src/**`, `packages/core/src/config/**`, the policy, permission and instruction sources and the English docs). OpenCode 1 has no release after v1.19.6.

- `experimental.tool.auto` and `experimental.permission.save` are in `packages/schema/src/config/policy.ts` from v2.4.4, with resources "as for `tool.use`". The enterprise page's version table gives 2.4.4 and says "Older clients ignore these statements." OC-POL-001 has a closed action list, so both were errors. They are accepted from 2.4.4, with the `tool.use` resource-form warning. A major.minor pin gates too when every release on that line is on one side: `2.3` rejects them, `2.4` and a bare `2` accept them.
- Older: `websearch.use` is in `policy.ts` from v2.2.6 and was never in the list, although the 2026-11-08 review says OC-POL covers `websearch.*` generically. It is accepted from 2.2.6.
- Older: v2.3.1 restored the CLAUDE.md fallback ("OpenCode again reads `CLAUDE.md` in any directory that has no `AGENTS.md`"; `packages/core/src/instruction-discovery.ts` has no CLAUDE.md handling at v2.3.0 and has it at v2.3.1). OC-AGM-003 still said OpenCode 2 ignores the file. It now fires only for a pin that names only 2.x releases below 2.3.1 (a full version, or `2.0`, `2.1` or `2.2`) and is renamed. It does not fire for a CLAUDE.md in the global or a system config directory: the global files are `<config>/AGENTS.md` and `~/.claude/CLAUDE.md` on both lines (`packages/core/src/config/plugin/instruction.ts` at v2.3.1), so no upgrade makes OpenCode read that file. The 2026-11-22 review covered v2.3.1 as baseline-only and missed this.

Experimental flags, `compatibility.requireSignature`, the global `.opencode` directory and the new `cancel` tool need no change.

Proposal: from v2.4.4 an instruction file over 512 KiB is skipped (`MAX_BYTES` in `packages/core/src/session/instructions.ts`). It is in neither the release notes nor the docs. A rule could report an AGENTS.md, fallback CLAUDE.md or `instructions` target over that size.

## Kiro CLI: 3.8.0 to 3.8.1

3.8.1 (2026-12-01) is the latest; the watcher read it correctly. It adds the `/review` reviewer preview, tightens V2 `aws` tool approvals and changes TUI and ACP behavior. All 80 keys on the settings reference are in agnix's table, and no hook, agent, MCP, permission, skill or steering page mentions 3.8.1 apart from the slash-command list. Baseline only.

Not verified: the `cli.json` key the reviewer toggle writes. It is not on the settings reference; if it exists and is committed, KR-SET-005 reports it at info level. `REVIEW_RULES.yaml` has a concrete shape in the public `kirodotdev/kiro-reviewer-action` README, which is enough for a small validator if wanted.

## Pi: v1.7.0 to v1.8.0

- `packages/mcp/src/config.ts` at v1.8.0 rejects a server whose `protocol` is neither `"auto"` nor `"2026-07-28"`; v1.7.0 ignored the field. PI-MCP-002 now reports other values. It is not version-gated, like the other Pi checks.
- `"$schema": "https://pi.dev/schemas/mcp.schema.json"` is the fifth Pi schema ID. A tagged file outside `.pi/` is now validated as Pi MCP configuration, unless it sits where another client reads its own MCP file.
- The spec sentinel tracks the published `mcp.json` schema as `pi-mcp`.

The settings, models, keybindings and theme schemas are byte-identical between the tags. Proposals: an info for a stdio `command` that contains whitespace (v1.8.0 quotes it as one command on Windows too), and a low rule for unknown keys in `mcp.json` entries, since the published schema is closed.

## Antigravity CLI: 1.5.22 to 1.5.25

Release notes are in the tagged releases and `CHANGELOG.md` of `google-antigravity/antigravity-cli`. The published plugin schema is byte-identical to the bundled one, and the settings schema has the same sentinel hash as on 2026-12-02.

- 1.5.23 added `colorScheme: "adaptive"`. The published schema still lists eight values, so AGY-CFG-002 reported it. It is accepted from 1.5.23. A pin that does not name one release is read as the current release when its line reaches the gate (`1.5`, `1`, `latest`), for this gate and for the 1.5.21 skill discovery gate, which had treated such pins as older than 1.5.21. A line that ended before the gate (`1.4`) stays older.
- Older: the bundled settings constraints lost `properties.title` and `$defs.title` on 2026-11-22. The live schema and the 2026-10-25 capture both carry them. They are restored, so an invalid `title` object is reported again. The reviews of 2026-11-22 and 2026-12-02 carry a correction.
- Older: a plugin `hooks.json` in the Agent Plugins format was checked as native hooks. 1.5.14 and 1.5.23 describe agy reading that format for plugins whose manifest declares an Agent Plugins `$schema`. A plugin whose `plugin.json` declares it is skipped; a manifest that does not declare it keeps the native checks, and the `hooks.json` schema counts only when no manifest can be read.

Not implemented: `server_url` as an alternative to `serverUrl` in `mcp_config.json`. The 1.5.24 note ("ignoring remote servers configured with `serverUrl` or `server_url`") is about the admin allowlist and does not establish that the key is read from that file. Proposals: a validator for the portable hooks format, and the MCP tool-name prefix limit that `agy plugin validate` checks from 1.5.25 (thresholds unpublished). The `antigravity-rules` spec source has drifted; the AGY-RL claims hold in the live text, and the sentinel will report it.

## Grok Build: 1.0.92 to 2.0.9

No issue existed. The changelog feed moved from `x.ai/changelog/build/rss.xml` to `grok.com/product/build/changelog/rss.xml` and its items link `#v<version>` without a date, so the `grok-build-rss` extractor found no version. The extractor accepts both forms now, and the baseline entry points at grok.com. The newest entry with published notes is 2.0.9 (2026-12-03); the installer pointers are ahead of the feed (unified 2.0.13, stable 1.0.104) and those versions have no notes.

Grok Build 2.0 "unifies the Grok Build terminal interface with Cursor's upgraded agent harness". Its installer writes `[cli] channel = "unified"` and a `[cli.channels.unified]` table into `~/.grok/config.toml`. The contract accepted only `stable`, `alpha` and `enterprise`, so GRK-CFG-003 reported every unified install. `cli.channel` is a string now; a name outside the public three is accepted when the same file defines its `[cli.channels.<name>]` table.

Hook events, sandbox profile keys, the plugin manifest and agent frontmatter are unchanged in the guide bundled with the binaries. New surfaces with no validator: `.grok/workflows/<name>.js` front matter and `keybindings.toml`. Both are proposals. The `grok-build-reference` spec baseline is refreshed; the page documents no config field.

## Cursor, Gemini CLI, Kimi Code

- Cursor 3.33.23: the changelog has no entry after 2026-11-06 and the six sentinel sources hash to their baselines. Every `cursor.com/docs/*` URL now redirects to `docs.grok.com/build/...`, and the two Cursor CLI reference pages no longer describe `.cursor/cli.json` or `~/.cursor/cli-config.json`. CUR-025, CUR-026 and CUR-039 cite Wayback captures (2026-10-08 and 2026-10-20) and are marked as describing the legacy Cursor CLI. Whether to keep them long-term is an owner decision.
- Gemini CLI v0.72.0: the settings schema, hook types, policy loader and the agent, skill, command and extension loaders have identical blobs at both tags. Runtime changes only.
- Kimi Code 2.9.0: a managed policy directory, root-only project `mcp.json`, `[auto_review]` removed, `[experimental]` split per host. No validator, so baseline only; the baseline notes record the surfaces.

## Owner decisions

- GitHub Copilot is tracked through `microsoft/vscode-copilot-chat`, which is archived (last push 2026-05-20). That source will not report another release. The entry needs a new source or `tracked: false`.
- The three legacy Cursor CLI rules, above.
- The rule proposals in each section.

## Baselines

Claude Code v2.1.337, Codex CLI rust-v0.174.0, OpenCode 2 v2.4.5, Kiro CLI 3.8.1, Pi v1.8.0, Antigravity CLI 1.5.25, Grok Build 2.0.9, Kimi Code 2.9.0, Cursor 3.33.23, Gemini CLI v0.72.0. The live markers were re-read on 2026-12-05 before the baselines moved.

## Follow-up: owner decisions (2026-12-05, after v0.63.1)

The owner said to go ahead on the open items above. What was done, and what was left out.

### Rules added from the proposals

Each proposal was re-checked against its source before a rule was written, and a check was dropped where the source did not state it precisely. 22 rules were added; the catalog is 786.

- Claude Code: CC-RV-001 to CC-RV-004 for `REVIEW.md` (skipped directories, the 150,000-byte budget and the 30,000-byte skill include, include lines that are not applied, more than 64 repository links), all from the [customization page](https://code.claude.com/docs/en/code-review-customize.md). CC-PL-024 for a plugin with files under a top-level `bin/` (manifest reference, and the 2.1.336 `claude plugin validate` warning). CC-PL-025 for a plugin hook that reaches above the plugin root (the loading reference says files outside the plugin directory are not copied; the v2.1.335 note says such a hook fails in cloud sessions). CC-SET-041 for `allowedAdminConsoleOrgUUIDs` beside `forceLoginOrgUUID` in one managed file (settings reference).
- Kiro Reviewer: KR-RV-001 for a root `REVIEW.md` over 131,072 bytes, and KR-RV-002 to KR-RV-006 for `REVIEW_RULES.yaml` (invalid YAML, rule `id` and `rule` text, the documented limits, unknown rule fields, a confidence threshold outside 1 to 10). The source is the public `kirodotdev/kiro-reviewer-action` README and its `src/limits.ts`; the feature is a preview with no docs page, so the `REVIEW_RULES.yaml` rules stay at MEDIUM or LOW although a failed review would justify HIGH.
- Codex: CDX-CFG-036 for a non-empty `http_headers_helper_env_vars` list that `validate_http_headers_helper_grants` rejects at 0.174.0.
- OpenCode: OC-AGM-004 for an instruction file over 524,288 bytes, which 2.4.4 and later skip whole and without a log line (`packages/core/src/session/instructions.ts`). The docs do not mention the limit; the evidence is the tagged source.
- Pi: PI-MCP-006 for a stdio `command` that holds arguments (docs: "`command` is one executable"; the transport spawns without a shell), and PI-MCP-007 for a field the published `mcp.json` schema does not list.
- Grok Build: GRK-WF-001 to GRK-WF-004 for the front-matter comment of `.grok/workflows/*.js`, and GRK-HK-004 for `failClosed` on an event other than `PreToolUse` and `UserPromptSubmit`. Several workflow checks (the exact comment shape, the size limits, the 64-phase limit) rest on the guide bundled in the 2.0.13 binary and its loader messages, not on the public page; `VALIDATION-RULES.md` marks each one.

Left out: the Antigravity portable hooks validator (Agent Plugins 1.1.0 is not published on agent-plugins.org) and the Antigravity MCP tool-name prefix limit (thresholds unpublished); Grok `keybindings.toml` (no documented schema); the Gemini CLI OAuth URL check (tier D, runtime behavior); a note about OpenCode's global `~/.claude/CLAUDE.md` fallback. Individual checks that the authors dropped for lack of a precise statement are listed in each rule's section of `VALIDATION-RULES.md`.

### The Copilot release source

`microsoft/vscode-copilot-chat` says the project "has been moved into the main VS Code repository". The watcher now follows stable `microsoft/vscode` releases (the first tag of each release, `X.Y.0` or the bare `X.Y` that 1.110 used; a tag filter keeps recovery builds such as `1.145.1` and the `v0.4x` Copilot tags in that repository out). The baseline starts at 1.149.0, the live marker on 2026-12-05. Releases between v0.43.0 and 1.149.0 were not reviewed one by one; the Copilot customization docs stay covered by the monthly spec-drift check, whose hash still matched. VS Code release bodies are a bare link, and the watcher used to send such a body to the LLM triage, which answers "None" and suppresses the issue; a link-only body now opens the issue with the link. VS Code ships about weekly, so this entry will open about one issue a week.

### The Cursor CLI rules stay

The statement above that the Cursor CLI rules describe a legacy tool was wrong. `cursor.com/install` still installs a Cursor CLI (build 2026.12.04-3564be9, commands `agent` and `cursor-agent`) whose JavaScript reads `cli-config.json` from the config directory and `.cursor/cli.json` from the git root down to the working directory. `cursor.com/cli` advertises Grok Build instead, and no evidence was found that the Grok Build binary reads those files. So the documentation moved, not the files: CUR-025, CUR-026 and CUR-039 stay, citing the archived pages for their quoted text and the current build for the fact that the files are read. The same read of the CLI corrected two rules; see the changelog.

### Cursor rule files with a UTF-8 BOM

Cursor reads the frontmatter after a BOM: the rule parser in the CLI and in the 3.33.23 desktop build starts with `trimStart()`, which removes U+FEFF. agnix now strips the BOM before reading `.mdc` frontmatter, and the CUR-002 fix no longer inserts a second frontmatter block.

### The vendored Pi license

Upstream replaced the copyright line of its LICENSE on 2026-11-26 ("Copyright (c) 2025 Mario Zechner" became "Copyright (c) 2026 Earendil Inc."). Four of the five vendored schemas were published before that (the fifth, `mcp.schema.json`, came on 2026-12-01 under the current notice), so `PI-LICENSE` carries both lines, upstream's current one first.

### Known gaps left for later

Two independent reviews of this work found more than was fixed. Left as they are, with the reason:

- Closed on 2026-12-06: CUR-039 now reports a project `.cursor/cli.json` whose `permissions` lacks `allow` or `deny`, one error per missing list, and stays quiet for `cli-config.json`, where the CLI fills a missing list from its defaults. See the 2026-12-06 review, "Follow-up: gaps closed (Grok and Cursor)".
- Closed on 2026-12-06: in GRK-WF-001 a warning about the shape of the comment no longer ends the check. After a `#!` line below line 1, an opening that is not exactly `/**`, a line without the ` *` prefix or a close that is not bare, the keys are still checked wherever the two `---` lines can be read. See the same section.
- Closed on 2026-12-06: PI-MCP-006 no longer reports `"command": "my tools/server"` (a relative path whose first directory has a space) where it cannot look the path up. With a `cwd` inside the project the folder is looked for in that directory; where the server's directory is not known, a command of the shape `name word/...` is reported only when its first word is a launcher (`node`, `npx` and the like) or a later word can only be an argument. See the 2026-12-06 review, "Follow-up: gaps closed (Kiro reviewer and Pi)".
- Closed on 2026-12-06: a `REVIEW_RULES.yaml` (and a `REVIEW.md`) at the root of a monorepo whose only `.kiro/` sits in a package directory is now checked, since Kiro reviewer reads both from the repository root; a `REVIEW_RULES.yaml` below the root, which it does not read, gets the new KR-RV-007. See the 2026-12-06 review, "Follow-up: gaps closed (Kiro reviewer and Pi)".

### Not done: the Zed upstream pull request

The branch `avifenesh/extensions:update-agnix-v0.63.1-upstream` is ready. Zed's AI policy does not allow autonomous agents to contribute and asks for the pull request text in the contributor's own words, so opening it is the owner's step.
