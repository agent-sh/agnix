# Tool-release triage, 2026-12-16

Reviewed issues #2021, #2022, #2023, #2024, #2025, #2026 and #2027. Version markers come from `UPDATE_BASELINES=true TOOL_FILTER=<id> bash scripts/check-tool-releases.sh`, one tool at a time. Spec hashes use the spec-drift recipe: `curl -fsSL --max-time 30 -A agnix-release-watch/1.0` with the workflow's default Accept header (`text/markdown, text/html, application/json;q=0.9, */*;q=0.8`), command substitution (trailing newlines stripped), `sed 's/\r$//'`, then `sha256sum`. Live pages win over the issue text.

Watcher snippets:

| Tool | Snippet |
| --- | --- |
| antigravity | `{"id":"antigravity","version":"1.5.32"}` |
| claude-code | `{"id":"claude-code","version":"v2.1.348"}` |
| cursor | `{"id":"cursor","version":"3.35.4"}` |
| kiro | `{"id":"kiro","version":"3.10.3"}` |
| copilot | `{"id":"copilot","version":"1.151.0"}` |
| kimi-code | `{"id":"kimi-code","version":"@moonshot-ai/kimi-code@2.10.1"}` |

## Claude Code v2.1.348 (#2022)

`releases?per_page` starts at v2.1.348 (published 2026-12-15T20:07:02Z). The baseline was v2.1.346, so v2.1.347 and v2.1.348 were both read. v2.1.348 adds `attachments` to the input of `UserPromptSubmit` hooks. The live hooks page says that on v2.1.348 or later those hooks receive an `attachments` array. That is hook input, not a settings or `hooks.json` field. Agnix does not validate hook input payloads. It stays out, the same way the v2.1.345 hook input fields stayed out.

v2.1.347 adds `inferenceIdpOidc` in managed settings and says an admin can set `disableDirectMcpSkills` to `false`. The live settings reference (https://code.claude.com/docs/en/settings-reference.md, fetched 2026-12-16), index of 262 keys:

- `inferenceIdpOidc` is Managed. Requires Claude Code v2.1.347 or later. The body says it is read from machine `managed-settings.json`, the macOS plist, or HKLM, and ignored in a per-user registry policy, in server-managed settings, and in policy-helper output.
- `disableDirectMcpSkills` is already Managed in CC-SET-034 (v2.1.331). The v2.1.347 note changes what `false` does on a cloud provider. The scope line is unchanged.
- `allowNestedModelAccessUnderForceLogin` is Managed. Requires Claude Code v2.1.327 or later. It was not in the 260-key index read on 2026-12-13. The body also ignores it in server-managed settings and the HKCU registry.

CC-SET-034 now reports both new keys in project, local, and user settings files. A managed settings file does not. The scope table is not version-gated, matching the v2.1.341 and v2.1.346 additions. Agnix does not separate server-managed settings, policy-helper output, or HKCU from other managed files, so those extra ignores are not a new scope.

The index was compared with `SCOPED_KEYS`. Still left out, for the same reasons as on 2026-12-13:

- `autoContinueAtUsageLimit`: a project or local value turns the feature off rather than being ignored.
- `bashEditDiffEnabled` and `sandbox.allowNestedUserNamespaces`: only `true` is ignored in repository files.
- `desktopMcpServersListScope`: "Requires Claude Desktop v6.28899.2 or later" and "Set it, with the same value, in each source that holds your lists, apart from a Claude apps gateway policy, and nowhere else."

`permissions.webFetchAllowRulesSkipAsk` and `sandbox.allowManagedExcludedCommandsOnly` are still in `SCOPED_KEYS` and are not in the live index. This sweep did not re-validate the notes that added them, so both stay.

## Antigravity CLI 1.5.32 (#2021)

The installer manifest reports 1.5.32. GitHub releases 1.5.31 (2026-12-15T01:51:04Z) and 1.5.32 (2026-12-16T06:48:42Z) were read. The local `agy` binary is 1.5.31; `agy changelog` still starts at 1.5.32 and matches the tagged notes.

The published settings schema raw SHA-256 is `42542a4b84fd38bd21f90f68d2ba067c7c45c16912c4c9595d327849c09be568`, the digest in `sources.json` from 2026-12-14. After dropping descriptions, titles, examples and defaults, no property was added or removed and no constraint changed. The published plugin schema raw SHA-256 is still `0eea5e483af6f03fa099f32b065d2924a323f1a616ed0323cfa0b7a74ff9543c`.

1.5.32 adds `agentControls`, `browserControls`, `mcpControls` and `featureControls` on an MDM `admin_settings.json`. That file is not the published settings schema, and agnix has no `admin_settings.json` path. It stays out. The rest of 1.5.31 and 1.5.32 is runtime: include-path blocking, media handling, Remote Control, permissions prompts. No new field in a file agnix already validates.

## Cursor 3.35.4 (#2023)

The stable endpoint returned `{"name":"3.35.4"}` on 2026-12-16. It publishes no patch notes. https://cursor.com/changelog (HTML, fetched 2026-12-16) has no `3.35` string. Its newest dated entry is still Dec 7, 2026, "Multiplayer Agents Everywhere you Work", which names Slack, Teams, GitHub, Linear and Jira, not `.cursor/rules`, hooks, environment, MCP, permissions or CLI config. No validated config surface. Baseline only.

## Kiro CLI 3.10.3 (#2024)

The live changelog (https://kiro.dev/changelog/cli/, fetched 2026-12-16) has 3.10.3 (Dec 14, 2026), "Hook Findings for the Model and Parallel Subagents". In a V3 session, a `postToolUse` hook can report a finding on stdout. The hooks types page says the same for Kiro CLI 3.10.3: exit 2 sends STDERR, or exit 0 with one JSON object on STDOUT. The hook file schema on https://kiro.dev/docs/hooks.md is unchanged: `version`, `hooks`, `name`, `description`, `trigger`, `matcher`, `action.type`, `action.command`, `action.prompt`, `timeout`, `enabled`, `confirm`. Those are the fields agnix already validates. Stdout findings are not a file field. KR-HK-034 was not added, the same bar as the 2026-12-14 Antigravity hook-stdout note.

## Spec drift #2025

Hashes, re-fetched 2026-12-16:

| Source | Previous | Current |
| --- | --- | --- |
| pi-models | `68c82dc30bc9...` | `f5b252a0be2b961b181a7e1b9f3d55e305c3625ec4d9f968c70521f96ae2966f` |
| pi-settings | `fa6758876795...` | `9bd3b09c223d68a926a4ed4175d1da199670f7378d7e64bc827ae225a4119489` |
| antigravity-discovery | `0de33b78a4d1...` | `53427039aa1474caace66c2803f270156b1548e6b933acdad249d0f72288ce28` |
| antigravity-rules | `f535ad4a1305...` | `2fe999e4b36c87f3542f14fe2e74e2b26dd5eaf0a8c5df38b30bf0bda91a6810` |
| antigravity-settings | `64814a20c5aa...` | `2daa250584519b765fb2d4f264aa6c9c83f7c2f2afb685d8b4a7a0c42818a34d` |

The issue's current prefix matched four of the five. `antigravity-discovery` had moved again: the issue said `265008c2cae3...`, and the re-fetch is `53427039aa14...`. The stored hash is the re-fetch.

Antigravity settings: the sentinel hash moved because the 2026-12-14 schema was never written into this baseline (`last_checked` was still 2026-12-09). The raw bytes match `sources.json`. No vendored schema or AGY-CFG change.

Antigravity rules and discovery, compared with the validators rather than a retained previous body: triggers are still `always_on`, `model_decision`, `glob` and `manual`; `model_decision` still requires `description`; `glob` still requires `globs` or `glob`; the per-file limit is still 24,000 bytes; `rules.json` entries still keep `trigger`, `path`, `include_only` and `exclude`. The rules page now also describes a 20,000-token aggregate budget that demotes the largest `always_on` rules at runtime. That is not a per-file byte check, and AGY-RL-003's 24,000-byte threshold stays. No rule rewrite.

Pi main, not the v1.10.0 tag (latest release, published 2026-12-11T22:48:19Z; tagged settings and models blobs differ from main):

- `settings.schema.json` adds `markdown.showLinkUrls`, a boolean, default false. `additionalProperties` on settings stays true.
- `models.schema.json` changes `providers.*.models.items` from one object (required `id`) to `anyOf` chat, image and classifier entries, and adds `classifierModelOverrides` and `imageModelOverrides`.

Those keywords are not in v1.10.0, so there is no released version to gate them on. The vendored constraints stay at the released schemas. A chat model without `type` would still match the new chat branch, but applying the unreleased `anyOf` would also start rejecting a `type` value v1.10.0 ignores. That change was not shipped.

The plugin schema was re-fetched for the 1.5.32 comparison. Its sentinel hash is still `c54359a306b651bec8536ddeda580997f9da93c53e686952ad287f2be6fabb63`. It was not in #2025, so that baseline was not rewritten.

## GitHub Copilot 1.151.0 (#2026)

https://code.visualstudio.com/updates/v1_151 (fetched 2026-12-16) names 13 settings, all editor or chat settings (`chat.agentHost.*`, `chat.automations.*`, `chat.copilot.imageGeneration.*`, `chat.copilot.programmaticToolCalling.enabled`, diff and markdown editor settings). It does not mention `.github/copilot-instructions.md`, instruction files, agent files, prompt files, `hooks.json` or skill frontmatter. Custom agent handoffs are an Agent Host session feature behind `chat.agentHost.handoffs.enabled`. No validated Copilot config field. Baseline only.

## Kimi Code 2.10.1 (#2027)

The tagged notes are runtime: hook display, task logs, image upload budget, compaction, MCP reload. Two config keys are named and are not validated, because Kimi still has no tool-specific validator: `[[skills.config]]` (`enabled = false`) and `[mcp] max_stdio_message_bytes`. `[image] read_byte_budget` and `[image] max_edge_px` are existing knobs whose runtime meaning changed. Baseline only.

## Not changed

No new rule IDs. CC-SET-034 recommends machine `managed-settings.json` because both new keys ignore server-managed settings. Vendored Pi and Antigravity schemas are unchanged. `VALIDATION-RULES.md` names the two managed keys and the 2026-12-16 index size.
