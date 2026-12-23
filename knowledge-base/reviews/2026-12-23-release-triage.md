# Tool-release triage, 2026-12-23

Reviewed issues #2043, #2044, #2046, #2047, #2048, #2049, #2050, #2051 and #2052, plus Cline and Gemini CLI, which had moved without an issue. Version markers come from `UPDATE_BASELINES=true TOOL_FILTER=<id> bash scripts/check-tool-releases.sh`, one tool at a time. Spec hashes use the spec-drift recipe described in the [2026-12-16 review](2026-12-16-release-triage.md). Live pages win over the issue text.

Watcher snippets:

| Tool | Snippet |
| --- | --- |
| antigravity | `{"id":"antigravity","version":"1.6.3"}` |
| claude-code | `{"id":"claude-code","version":"v2.1.357"}` |
| kiro | `{"id":"kiro","version":"3.13.0"}` |
| kimi-code | `{"id":"kimi-code","version":"@moonshot-ai/kimi-code@2.11.0"}` |
| pi | `{"id":"pi","version":"v1.11.0"}` |
| codex | `{"id":"codex","version":"rust-v0.180.0"}` |
| cursor | `{"id":"cursor","version":"3.36.4"}` |
| opencode-v2 | `{"id":"opencode-v2","version":"v2.6.7"}` |
| cline | `{"id":"cline","version":"v4.1.30"}` |
| gemini-cli | `{"id":"gemini-cli","version":"v0.74.1"}` |

Grok Code 2.0.13, GitHub Copilot 1.151.0 and OpenCode 1 v1.19.6 are unchanged.

## Claude Code v2.1.357 (#2044)

v2.1.353 to v2.1.357 were read. The settings index now has 265 keys. Two are new in the table of CC-SET-034:

- `allowMobileSimulatorToolsOutsideSandbox` is Managed.
- `showNotificationPreviews` is a global config key, so no settings file takes it.

`sandbox.filesystem.ask` (v2.1.354) has the scope "Any file", so it needs no entry.

The tools reference lists 60 names. Six are new: `CodeHost`, `ListConnectors`, `McpEvents`, `ReadNotifications`, `SearchMcpRegistry` and `SuggestConnectors`. CC-AG-009, CC-AG-010, CC-SK-008 and CC-SET-035 know them.

The changed hooks, memory, skills, plugins, subagents and best-practices pages add no field that agnix lacks. The hook event list is the same.

## Codex CLI rust-v0.180.0 (#2050)

The tagged `config.schema.json` and `config_requirements.rs` were compared with rust-v0.179.0.

- The features `mcp_direct_call_mixed_output` and `rollout_image_blobs` are new, and `incremental_tools_legacy_gcp` is gone. All three are gated on the pin (CDX-CFG-011).
- `workload_grants` is a new managed requirement (CDX-REQ-001), from 0.180.0.
- `otel.resource_attributes`, `tools.image_generation.storage` and new members of `permissions.<name>.credentials` are in tables whose keys agnix does not check. No change.

## Pi v1.11.0 (#2049)

The 2026-12-16 review held back the typed model schema because no release had it. v1.11.0 ships it, and the schema on main equals the tag. The vendored settings and models schemas now come from the tag.

- An entry in `models` is a chat, image or classifier model by its `type`. PI-MDL-001 reports the problems of the selected form only.
- `imageModelOverrides`, `classifierModelOverrides`, `compat.requiresToolCallId`, `compat.thinkingConfig` and `markdown.showLinkUrls` are checked.
- PI-MDL-002 counts the two override maps as a change to the provider.

A pin below 1.11.0 ignores all of these. The keybindings, MCP and theme schemas are unchanged.

## Antigravity CLI 1.6.3 (#2043)

The published settings schema changed after the 1.6.0 review. It takes any name as `colorScheme` and adds `sharedServer` and `agentViewOnStart`. AGY-CFG-002 follows it from 1.6.0, and an older pin keeps the built-in color scheme names. A pin of exactly `1.6.0` used to compare as older than a floor of 1.6.0. That is fixed.

The plugin schema is unchanged. The rules and discovery pages still match the validators: the four triggers, the 24,000-byte limit and the `rules.json` fields.

## Kiro CLI 3.13.0 (#2047)

The changelog pages for 3.11, 3.12 and 3.13 were read, then the settings, chat settings, themes, permissions, kmux, MCP and hook pages.

- KR-SET-005 reported 22 documented settings as unknown. They join the settings table with their type, scope and values. The list, with the first version of each, is under KR-SET-005 in [VALIDATION-RULES.md](../VALIDATION-RULES.md).
- From 3.12.0 a `SessionStart` or `SessionEnd` hook takes `{"session_type": ...}` as its matcher. KR-HK-017 and KR-HK-006 reported that as a wrong type. They now accept it and report a session type outside `main`, `subagent` and `workflow_step`, because Kiro then skips every hook in the file.

Not added:

- `oauth.resource` in `mcp.json` (3.13.0) is a string or `false`. The page does not say what another value does.
- A matcher object without `session_type` has no documented behavior, so it is not reported.

## OpenCode 2 v2.6.7 (#2052), Kimi Code 2.11.0 (#2048), Cursor 3.36.4 (#2051), Cline v4.1.30, Gemini CLI v0.74.1

- OpenCode v2.6.4 to v2.6.7, Cline v4.1.29 and v4.1.30, and Gemini CLI v0.74.0 and v0.74.1 change no config file that agnix validates.
- Kimi Code still has no validator.
- Cursor publishes no patch notes, and its changelog page has no 3.36 entry.

Baseline only.

## Spec drift #2046

Hashes, fetched 2026-12-23:

| Source | Previous | Current |
| --- | --- | --- |
| mcp-spec | `3367805038b4...` | `c249d50a265b3680bae13d302c3f4aa88aedba25487bcda94b778d4f73337ebc` |
| mcp-spec-tools | `e4fcffe26325...` | `a1a459e753bc50ad10742c5cccddddfc509ba86878f7a7fe2a5b8d8b85797af6` |
| mcp-spec-resources | `94844c5515ec...` | `87eb78eaa92aee80a38b4dad13dcedfd53248f64adc0e9c62f8ea05b003834e2` |
| mcp-spec-prompts | `223591230519...` | `b01b00f238bebf8de9d9f8ec8a3be929f7b7ae15a2e8c857e291b8abacc69c49` |
| mcp-spec-transports | `128f18978b8a...` | `c146222ea437e5ff273b1952ec2d57d79022bfbcf2153b068656f644bdbb9ac2` |
| mcp-spec-security | `65dfe1b8774e...` | `db5b5c8a9dc6b5f6893cbce0acd114e2fe120732cde1f131609e9bfccea09742` |
| mcp-spec-versioning | `db86ee144346...` | `18e60ce30ecd3f3b20d170dfc7bc4b0b60bd5baadb99b614f7ce85da5a9c6bbb` |
| claude-code-memory | `5430629810e8...` | `4a79291a29669fe9c6e79c35bd9cfb53928f3ba11e8b53bfb7b5209589a39006` |
| claude-code-best-practices | `191b2248d57e...` | `c838497aa89d5b71db73e90e3f8407fa48aa39674bf3079a62a5242c786be008` |
| claude-code-hooks | `34351b733b75...` | `3f1b4add5ee107015d8b0ccdf5f117724c10c9828bc981b8d9d9cae816d55655` |
| claude-code-skills | `86935973c25c...` | `2f925a6ff7f785030409d3bfd8d172ebe17a5be675fc0ff6f355e80ff69de755` |
| claude-code-plugins | `914ddbd3b6a1...` | `1b50ca7a411f46cc9858b4db0c58759053999c746ff93c2b303fdfb1be7bbfe6` |
| claude-code-subagents | `0b531f21b436...` | `82fabd4153e25d3505d0da7b7df7743c136691da3390990d0a82740f42f79af9` |
| pi-models | `f5b252a0be2b...` | `80fde1a48469002ff973454908e5396e758c1142b3a945ded6f61cc9b2ddcc18` |
| antigravity-settings | `2daa25058451...` | `090619cda3dce6c04def519fecd41a3e99ee949b0f1ec61385e2a9576346ef5c` |
| antigravity-rules | `2fe999e4b36c...` | `be625cba264f6f86bcf14ea9fbc31dc33f8205b3a8ecbedf6db1f1169b0e0341` |
| antigravity-discovery | `53427039aa14...` | `8a17d3f985801e7b2659fcfd7117c7e32055f5e111443931abafd539ec34b3bf` |

The seven MCP pages gained a front matter block and nothing else. With that block removed, each page gives its old hash.

## Not changed

No new rule IDs. The monthly Cursor pages (rules, hooks, subagents, environment and MCP) have also moved, but they are not in #2046 and stay for the monthly check.
