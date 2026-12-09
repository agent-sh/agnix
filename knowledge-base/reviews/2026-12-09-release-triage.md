# Release review - 2026-12-09

The original watcher batch contained seven tool issues: Claude Code (#1980), OpenCode 2 (#1985), Kiro CLI (#1984), Antigravity CLI (#1979), Grok Code (#1982), Kimi Code (#1983) and Cursor (#1981). The live poll during this review opened Gemini CLI #1987, bringing the batch to eight. It also advanced the Claude Code marker from v2.1.339 to v2.1.340 and the Kiro marker from 3.8.2 to 3.10.0. The baselines below use the live markers, not the older issue titles.

| Issue | Reviewed marker | Finding |
| --- | --- | --- |
| #1980 | Claude Code v2.1.339 and v2.1.340 (was v2.1.337) | Baseline only for existing rules. New managed `lockedEffortLevel` and a 64 KB frontmatter limit are follow-up proposals, not changes to an existing closed schema or size check. |
| #1984 | Kiro CLI 3.8.2, 3.9.0 and 3.10.0 (was 3.8.1) | `chat.mouseCapture` was reported by KR-SET-005. Power-provided Agent Plugins 1.1 hooks are a new surface. |
| #1985 | OpenCode 2 v2.4.6 (was v2.4.5) | `experimental.server.pair` was rejected by OC-POL-001. |
| #1979 | Antigravity CLI 1.5.26 (was 1.5.25) | Baseline only for the release. ACP and remote-session changes do not alter the static files agnix reads. The separately published settings schema has drifted as described below. |
| #1982 | Grok Code 2.0.13 (was 2.0.9) | Baseline only for existing GRK rules. Grok now reads frontmatter in `.cursor/rules/*.mdc`, a new shared-reader surface. |
| #1983 | Kimi Code 2.9.1 (was 2.9.0) | Baseline only; tool-call and provider fixes, and no tool-specific validator exists yet. |
| #1981 | Cursor 3.33.34 (was 3.33.23) | Baseline only. The endpoint supplies a marker, not per-patch notes. |
| #1987 | Gemini CLI v0.73.0 (was v0.72.0) | Baseline only after the tagged settings, extension, hook, policy and MCP changes were inspected. |

## Claude Code: v2.1.337 to v2.1.340

Both tagged releases were read in full. The v2.1.337...v2.1.339 and v2.1.339...v2.1.340 tag comparisons change `CHANGELOG.md`, `feed.xml`, mod implementation files and `mods/types/claude-code.d.ts`. The declaration diffs concern mod completion requests, policy hooks and permission decisions; they add no file-based hook event, agent field, skill field or settings shape checked by the current rules.

The v2.1.339 `CLAUDE.md` punctuation fix matches the existing import scanner, which already excludes trailing `.`, `,`, `;` and `:` from import paths. Remote Control, proxy, plugin-install and permission-prompt behavior changes do not rename a validated file field.

Two v2.1.340 items are recorded as proposals rather than guessed into rules:

- `lockedEffortLevel` is added to managed settings. Neither the release notes nor the live settings pages fetched during this review give its accepted value set. agnix has no closed top-level settings allowlist, so the new key does not currently produce a false positive. A type/value check should wait for a precise reference.
- Project and plugin skills, commands and agents do not load when frontmatter exceeds 64 KB. The 2.1.340 linux-x64 npm artifact was downloaded and searched as data, not executed; its string table contains "its frontmatter is over 64 KB or has too many YAML aliases". Existing rules do not enforce this limit, so this is new coverage across several file types, not a one-line amendment.

## Kiro CLI: 3.8.1 to 3.10.0

The canonical release pages for 3.8, 3.9 and 3.10 were read. The 3.8.2 page does not publish detailed patch notes beyond the 3.8.1 reviewer material already covered. Kiro 3.9 adds background jobs and Agent Plugins 1.1 hooks supplied by powers. Kiro 3.10 adds live terminal cards, broader permission evaluation, per-server sign-in and `chat.mouseCapture`.

`chat.mouseCapture` is now in the KR-SET-005 table as a string setting from 3.10.0. The release says "Set `chat.mouseCapture` to `off`"; the settings reference has no row yet, so no enum beyond string typing and no global-only restriction is inferred. An older pin treats the key as unknown, matching the other version-gated settings. Tests cover the default, 3.9 and 3.10 pins and a non-string value.

Power hooks use a `hooks.json` file in a power built on Agent Plugins 1.1. That is a new reader/layout surface, not evidence that the existing native `.kiro/hooks` schemas changed. A follow-up should establish the portable hook schema before applying either native Kiro or generic Agent Plugins rules to it.

## OpenCode 2: v2.4.5 to v2.4.6

The two tag tarballs were downloaded. `packages/core/src/config/**` and `packages/core/src/session/instructions.ts` are unchanged. The schema diff adds runtime SDK types plus three config-relevant changes:

- `experimental.server.pair` joins `ConfigPolicy.Action` in v2.4.6. Its source comment says "resource is `*`" and that `deny` disables pairing, paired devices, non-local connections and the remote tunnel. OC-POL-001 accepts the action from 2.4.6, rejects it on older pins and warns for any resource other than `*`. Tests cover unpinned, 2.4.5, 2.4.6, major.minor and invalid-resource cases, and the action-list messages.
- `experimental.machine_relays` is added to an open experimental configuration object. Existing validation does not close that object, so no allowlist change is needed.
- The flag registry replaces `model_speeds` with `codemode_repl` and adds `rich_media`. agnix does not validate that registry as a closed config field list.

## Antigravity CLI: 1.5.25 to 1.5.26

The full 1.5.26 notes were fetched fresh with `agy changelog`. They concern ACP MCP behavior, remote credentials and conversations, workflow result metadata, Remote Control and rendering. `mcpCapabilities.http` and the `_meta` eager-loading controls are ACP session inputs, not fields added to the static `mcp_config.json`, plugin or settings files validated by agnix. No AGY rule change follows from the release.

The published plugin schema remains byte-identical (SHA-256 `0eea5e483af6f03fa099f32b065d2924a323f1a616ed0323cfa0b7a74ff9543c`). The settings schema has changed independently of the release: it adds documentation/default annotations, the already-supported `colorScheme: "adaptive"`, and `lightColorScheme`/`darkColorScheme` string enums. AGY-CFG-002 already handles adaptive with its 1.5.23 gate, and unknown top-level settings remain open-world, so this drift creates no current false positive. Its sentinel review is included in #1988 below; no vendored-schema refresh is claimed.

## Grok Code: 2.0.9 to 2.0.13

The live Grok Build changelog publishes 2.0.13. The only file-contract addition is that `.cursor/rules/*.mdc` now load by `alwaysApply`, `globs` and `description`. The remaining entries are UI, session, installer, plugin-error and MCP-inspection changes. Existing GRK config, hook, sandbox, plugin and agent schemas are not renamed.

A follow-up can make the existing CUR rule checks available for Grok-selected shared rule files. Treating this as a change to GRK's native `.grok` validators would be incorrect, so the release baseline advances without such a change.

## Cursor, Kimi Code and Gemini CLI

- Cursor's stable endpoint returns `3.33.34` (`https://downloads.cursor.com/production/da7d658efea8dca5259143d66fbb2bbf4d289fc2/darwin/x64/Cursor-darwin-x64.zip`). The prose changelog's multiplayer/cloud-agent changes do not alter a validated file schema. Baseline only.
- Kimi Code 2.9.1 contains three tool-call/provider patches. It has no tool-specific agnix validator. Baseline only; the managed-policy and root-MCP notes from 2.9.0 remain the future-validator starting point.
- Gemini CLI v0.72.0...v0.73.0 was compared at the tags. `settings.ts` adds the `GOOGLE_CLOUD_PROJECT_ID` fallback in process/`.env` handling; extension changes implement update consent and content summaries; policy changes inspect wrapped shell commands; MCP changes concern OAuth. No settings key, hook event, policy-file grammar, extension manifest field or agent/skill/command schema changes. Baseline only.

## Spec drift #1988

The four current hashes reproduce the issue under the workflow's exact fetch and CRLF-only normalization recipe:

- Pi models `68c82dc30bc9450f1921e2df03c15c390c8a0e11a23fe63db8b47d980e797be2`.
- Pi settings `fa6758876795d17a81c4803602e3eac77bbb1977c9ac66637deb0ce32de5e740`.
- Antigravity rules `f535ad4a1305e7fbe2d022c7f5a71fe83bd78b52d7cb3330e1cbb35dc3c07a02`.
- Antigravity settings `64814a20c5aa54d91e398b020122cf589cf98311ef46af04e7b7b0dd208cc9b9`.

Pi `main` adds `$comment`, descriptions, examples, defaults and deprecation annotations. A recursive comparison that retained JSON Schema validation keywords plus `default` and `deprecated` found zero differences from the vendored v1.8.0 models and settings constraints. PI-CFG-001/002/003 and PI-MDL-001/002 therefore need no change, and the vendored release schemas stay pinned to v1.8.0.

The live Antigravity rules page supports the same four trigger values, required `description` for `model_decision`, non-empty `globs` or `glob` for `glob`, the 24,000-byte post-include truncation limit, and the `inherits`/`entries` registry shape with `include_only` and `exclude`. AGY-RL-001 through AGY-RL-004 hold without edits.

The Antigravity settings changes are described in the release section above. They add new constraints but do not make an existing valid setting fail. Re-vendoring the light/dark enums can improve type coverage later; it is not presented as completed in this baseline-only review. All four `last_checked` values and hashes advance in `.github/spec-baselines.json`.

## Baselines

Claude Code v2.1.340, OpenCode 2 v2.4.6, Kiro CLI 3.10.0, Antigravity CLI 1.5.26, Grok Code 2.0.13, Kimi Code 2.9.1, Cursor 3.33.34 and Gemini CLI v0.73.0. No `SpecRevisions` change is implied by these release markers. The OpenCode and Kiro validator changes have regression tests; the other six releases are baseline-only for existing rules.
