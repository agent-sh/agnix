# Tool-release triage, 2026-12-30

Reviewed issues #2085, #2086, #2087, #2088 and #2089, plus Claude Code, Kiro CLI, OpenCode 2 and Pi, which moved since the 2026-12-23 review. Version markers come from `UPDATE_BASELINES=true bash scripts/check-tool-releases.sh`. Spec hashes use the sentinel recipe (`curl -A agnix-release-watch/1.0` with CRLF normalization and SHA-256). Live pages win over the issue text.

Watcher markers (2026-12-30):

| Tool | Previous baseline | Current baseline |
| --- | --- | --- |
| antigravity | `1.6.4` | `1.6.6` |
| claude-code | `v2.1.357` | `v2.1.358` |
| cursor | `3.36.4` | `3.37.7` |
| grok-code | `2.0.13` | `2.0.31` |
| kimi-code | `@moonshot-ai/kimi-code@2.11.0` | `@moonshot-ai/kimi-code@2.11.1` |
| kiro | `3.13.0` | `3.14.0` |
| opencode-v2 | `v2.6.7` | `v2.7.0` |
| pi | `v1.11.0` | `v1.12.0` |

Agent Skills (`217be548739f`), Cline (`v4.1.30`), Codex CLI (`rust-v0.180.0`), GitHub Copilot (`1.151.0`), Gemini CLI (`v0.74.1`) and OpenCode 1 (`v1.19.6`) are unchanged.

## Antigravity CLI 1.6.6 (#2087) and spec drift #2089

The `google-antigravity/antigravity-cli` `CHANGELOG.md` entries through `1.6.6` cover terminal notification timing, unauthenticated print-mode errors, startup sandbox checks, Remote Control responsiveness, symlink workspace handling, citation deduplication, and TUI/editor bug fixes. No new configuration schema constraints were introduced.

Live sources fetched 2026-12-30:

| Source | Hash | Compared with |
| --- | --- | --- |
| settings schema | `35c8bc18683aadbb227ddcc1678e5f1dcefd9e286982e8ca219074f8a4fe1eb3` | Same as `source_sha256` of vendored copy |
| plugin schema | `0eea5e483af6f03fa099f32b065d2924a323f1a616ed0323cfa0b7a74ff9543c` | Same as `source_sha256` of vendored copy |
| discovery page | `8a17d3f985801e7b2659fcfd7117c7e32055f5e111443931abafd539ec34b3bf` | Same as spec baseline |
| antigravity-rules (#2089) | `863b05237b6647bda91b74034670eec523bebba094123b4333ddcd00a30fa517` | Updated from `be625cba264f...` |

All four `AGY-RL` rules (`AGY-RL-001` through `AGY-RL-004`) still match the live `antigravity.google/docs/rules.md`: the four triggers (`always_on`, `model_decision`, `glob`, `manual`), required `description` for `model_decision` and `globs` (or `glob`) for `glob`, the `24,000`-byte expanded per-file truncation limit, and `rules.json` entry arrays. Baseline and spec hash refresh only.

## OpenCode 2 v2.7.0

Release notes for `v2.7.0` were read:

- Adds the `opencode_api` permission for Code Mode `fetch("opencode:///api/...")` calls. `check_permissions_v2` does not reject new V2 action names, so `opencode_api` is accepted with no false positive.
- Replaces the standalone `webfetch` tool with Code Mode `fetch()`, still gated by the `webfetch` permission. `webfetch` remains valid in `V1_PERMISSION_KEYS` and `BUILTIN_TOOLS` (which covers both OpenCode 1 and 2).
- Graduates and removes six experimental flags (`subagent_join`, `codemode_shell_timeout`, `opencode_api`, `compaction_jobs`, `litellm_gateways`, `no_project`) from 2.7.0 onward; they remain active on OpenCode 2.0 to 2.6, so `OC-DEP-009` keeps its V1-only experimental list without an unpinned false positive.

Baseline only.

## Grok Code 2.0.31 (#2088)

Grok Build changelog entries from `2.0.14` through `2.0.31` cover subagent TUI views, `--fork`, `/sessions`, skill symlink retention under `[skills] paths` and `~/.agents/skills`, non-blocking `subagent_start` hooks (already recognized in `grok.rs`), OAuth scope step-up for SSE MCP servers, and runtime bug fixes. No new validated config keys or hook events. Baseline only.

## Kiro CLI 3.14.0

The `3.14.0` changelog adds `kiro-cli kmux` tab/pane layout commands, cross-session messaging prompts, Windows home privacy checks for `kmux`, mouse/keyboard shortcuts, faster TUI startup, and a December theme. No new documented settings keys for `KR-SET-005`. Baseline only.

## Pi v1.12.0

Release notes cover a Radius MCP install description tweak, Google AI Ultra sign-in wording, `semver` `7.8.6`, and a `bash` timeout message fix. All five tagged schemas at `v1.12.0` (`models`, `settings`, `keybindings`, `mcp`, `theme`) match the vendored `v1.11.0`/`v1.8.0` `source_sha256` hashes byte-for-byte. Baseline only.

## Claude Code v2.1.358, Kimi Code 2.11.1 (#2086), Cursor 3.37.7 (#2085)

- Claude Code `v2.1.358` improves Windows auto-mode `rm` handling in Git Bash only.
- Kimi Code `@moonshot-ai/kimi-code@2.11.1` optimizes prompts only; Kimi Code still has no validator.
- Cursor `3.37.7` is a stable update marker only, with no new config schema rules.

Baseline only.

## Not changed

No new rule IDs and no validator code changes.
