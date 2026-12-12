# Tool-release triage, 2026-12-11

Reviewed the original eight tool-release issues against the validators on `5a586ddc` and the live sources named below. This is a current-contract comparison where a source publishes no per-patch notes.

## Codex CLI rust-v0.175.0 (#1993)

Compared `config.schema.json` blobs `fc3683c65bc1e12e532866a69e3557251f27b208` (rust-v0.174.0) and `427a0a814b744411ef17dd0310c7dda0da5d8354` (rust-v0.175.0). The property walk adds `features.pets`, `features.pets_creation`, `features.mcp_refresh_reason_telemetry`, `tui.max_conversation_width`, and the same feature leaves under `profiles.*`. `requirements.toml` adds top-level `allow_local` (`ConfigRequirementsToml`, #65353), absent at rust-v0.174.0.

CDX-CFG-006 now accepts the three feature flags and `tui.max_conversation_width` on TOML, JSON and YAML when the pin is missing or can name 0.175.0. A 0.174.0 pin still reports them. They are gated in the match arms, not added ungated to `KNOWN_FEATURE_KEYS` or `KNOWN_TUI_KEYS`. Agnix does not walk `[profiles]`, so the profile copies are not a separate diagnostic. `model_providers.*.usage_url` is a new schema field with no nested collector, so it is not flagged.

CDX-REQ-001 accepts `allow_local` on the same pin rule. Requirements validation is TOML-only.

Not config fields: plugin `hooks` in `plugin.json` is runtime discovery of a shape CDX-PL-013 already accepts. Restricting `-c`/`--config` to legacy keys is an argv rule, not a file agnix reads. Hook stdin fields are payload schema, not `hooks.json` keys.

## Claude Code v2.1.341 (#1996)

Live settings reference (requires v2.1.341) lists `customHeadersHelper` (string command, user or managed) and `sandbox.credentials.preset` (`standard` or `none`, user or managed). Claude settings have no closed unknown-key denylist, so these are not unknown-key errors. CC-SET-034 now reports them when a project or local settings file sets them, the same class as the 2026-12-05 scoped-key additions. A managed file does not.

`defaultMode` at the top level is a runtime bugfix, not a documented settings key. `permissions.defaultMode` is already covered. `sandbox.failIfUnavailable` is an existing any-file key. The v2.1.340...v2.1.341 tag diff changes CHANGELOG, feed and type comments, not hook events.

## OpenCode 2 v2.5.0 (#1995)

Tagged schema trees: only `config.ts`, `config/flag.ts` and `mcp.ts` differ from v2.4.6. `pool` has been a boolean on local and remote MCP server config since v2.2.6 and OC-CFG-023 already type-checks it. v2.5.0 only flips the remote default. `plugin.use` is already an OC-POL-001 action; #69172 tightens runtime matching of that resource and does not add a key. `experimental.mcp_apps` is a new boolean, and `experimental()` does not reject unknown experimental subkeys, so agnix would not flag it. No new validation constraint.

## Pi v1.9.0 (#1999)

Published settings, models, keybindings, MCP and theme schemas were compared with v1.8.0. The only settings difference is `codemode.inlineBudget` default 3000 to 0. Agnix strips `default`, and the vendored schema already matches. `label` and `rank` are extension `registerProvider()` fields, not `models.json` keys. No new user-config key agnix would flag.

## Kiro CLI 3.10.1 and 3.10.2 (#1998)

The live changelog (https://kiro.dev/changelog/cli/, fetched 2026-12-11) has 3.10.1 (Dec 9) and 3.10.2 (Dec 10). 3.10.1 takes an MCP OAuth client secret in `/mcp` and does not write it to the config file. 3.10.2 marks oversized steering files in `/context show` and changes installer and UI behavior. Neither names a new settings, hook or MCP config key. Baseline advances to 3.10.2, the live marker, so the watcher does not re-file 3.10.2.

## Antigravity CLI 1.5.27 (#1992)

The watcher supplied a version marker. The [1.5.27 release](https://github.com/google-antigravity/antigravity-cli/releases/tag/1.5.27) changes runtime behavior. The follow-up below compares the published schemas.

## Cursor 3.33.38 (#1994)

The stable update endpoint returned `{"name":"3.34.8"}` on 2026-12-11, not the issue's 3.33.38, and published no patch notes. This is not a schema diff. Baseline advances to the live marker 3.34.8.

## GitHub Copilot 1.150.0 (#1997)

VS Code 1.150 release notes add editor and agent-host settings (`sessions.workspaces.enabled`, `chat.agentHost.*`, inbox settings). Agnix's Copilot validators cover instruction files, agents, prompts and hooks, not VS Code `settings.json`. No validated Copilot file changes. Baseline advances to 1.150.0.

## Follow-up on 2026-12-12

- [Claude Code v2.1.345](https://github.com/anthropics/claude-code/releases/tag/v2.1.345) (#1996) adds two managed settings. CC-SET-034 reports `permissions.webFetchAllowRulesSkipAsk` and `sandbox.allowManagedExcludedCommandsOnly` outside managed files. The new hook input fields describe runtime payloads.
- [Pi v1.9.1 settings](https://github.com/earendil-works/pi/blob/v1.9.1/packages/coding-agent/schemas/settings.schema.json) (#1999) adds the boolean `radiusIntroShown`. PI-CFG-002 checks it unless pinned below 1.9.1. The other four schema blobs match v1.9.0.
- [Antigravity CLI 1.5.28](https://github.com/google-antigravity/antigravity-cli/releases/tag/1.5.28) (#1992) adds `usageIndicators`. The [settings schema](https://antigravity.google/schemas/v1/settings.json) requires a list of distinct values drawn from `context`, `quota` and `reset`. It also includes the light and dark choices introduced with adaptive colors in 1.5.23. AGY-CFG-002 applies each change from its release onward. The installer now reports [1.5.29](https://github.com/google-antigravity/antigravity-cli/releases/tag/1.5.29). Its plugin `auth.json` addition falls outside the plugin manifest validator. The published plugin schema hash matches the existing bundle's source hash.
- [Kimi Code 2.10.0](https://github.com/MoonshotAI/kimi-code/releases/tag/%40moonshot-ai%2Fkimi-code%402.10.0) (#2000) removes global full-text search configuration and reloads saved hooks in running sessions. Tracking advances to 2.10.0. Kimi-specific validation remains pending.

## Not changed

No new rule IDs. `rules.json` is unchanged. Locales are unchanged because no new diagnostic string was added. Spec hashes were not refreshed: this review did not re-fetch the sentinel sources.
