# Release and spec review - 2026-11-29

The release watcher reported two newer markers (Pi v1.7.0 and Antigravity CLI 1.5.20). The weekly S-tier spec sentinel reported eleven drifted sources: five Claude Code documentation pages and six MCP 2026-07-28 pages. Every marker and every page was re-read against the live source before any baseline moved.

| Issue | Reviewed marker | Finding |
| --- | --- | --- |
| #1909 | Pi v1.7.0 (was v1.6.1) | The [release](https://github.com/earendil-works/pi/releases/tag/v1.7.0) removes `enableInstallTelemetry` and types two new model fields. The bundled schemas move to the v1.7.0 tag. See the schema diff below. |
| #1912 | Antigravity CLI 1.5.20 (was 1.5.18) | The [changelog](https://antigravity.google/docs/cli/commands/changelog) covers 1.5.19 (conversation management commands, transcript rewind, MCP output fixes) and 1.5.20 (conversation compaction, `/config` sub-pages, `xhigh` and `max` reasoning efforts for custom models, ACP session fixes). Neither release changes the published schemas, and no rule enumerates effort values. Baseline only. |
| #1911 | Eleven S-tier sources | Every affected rule still holds against the live text. Baselines refreshed; see the source-by-source findings below. |

## Pi: v1.6.1 to v1.7.0

The tagged [settings schema](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/schemas/settings.schema.json) drops `enableInstallTelemetry`. The release notes list this under breaking changes: install telemetry reporting, the setting and the `PI_TELEMETRY` environment variable are removed. The bundled `pi-settings.json` follows, so a stale `enableInstallTelemetry` value is no longer type-checked (PI-CFG-002, test `pi_v1_7_0_dropped_install_telemetry_setting_is_not_type_checked`).

The tagged [models schema](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/schemas/models.schema.json) adds two typed fields: `compat.supportsReasoningReplay` (boolean, on providers and per-model overrides) and `cost.imageOutput` (number, on the cost object). The release ships image generation in codemode and GitHub Copilot prompt caching that survives thinking-level changes, which is what the two fields describe ([model-config.ts](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/src/core/model-config.ts)). PI-MDL-001 already requires model definitions to match the published schema, so the new fields are validated by the bundled schema without a new rule (test `pi_v1_7_0_models_validate_reasoning_replay_and_image_output`). The only other difference is an order-only move of `ant-ling` in `ProviderCompat.thinkingFormat`, a `const` list whose members are unchanged.

The keybindings and theme schemas are byte-identical between the two tags. The vendored files are the normalized constraint form of the tagged sources (descriptions, defaults and comments stripped), reproduced from the raw files with the same normalization that reproduces the v1.6.1 bundle. `sources.json` records the v1.7.0 raw and constraint digests.

The remaining release notes (terminal session resume through OSC 7577, `--agent-dir`, Radius image generation, Cloudflare and `ant-ling` default model changes) do not touch a validated settings, models, keybindings or theme field.

`pi/main` now serves the v1.7.0 `models.schema.json` byte for byte, so `.github/spec-baselines.json` also takes the new a-tier `pi-models` hash, recomputed with the sentinel's request. Without it the next spec-drift run would open an issue for content this review already covers.

## Antigravity CLI: 1.5.19 and 1.5.20

The published [settings schema](https://antigravity.google/schemas/v1/settings.json) and [plugin schema](https://antigravity.google/schemas/v1/plugin.json) are byte-identical to the digests in `sources.json`, so the bundled files and the AGY-CFG, AGY-PL and AGY-MCP rules are unchanged. 1.5.20 accepts `xhigh` and `max` reasoning efforts for custom models (`customModels` entries and model URLs). No Antigravity rule enumerates effort or `thinkingLevel` values and the settings schema does not constrain them, so no rule text changes. The conversation management commands (`agy conversations list`, `clean`, `compact`) are new CLI surface with no configuration contract.

## #1911: reported sources

Each source was fetched with the sentinel's own request (user agent and Accept header from `.github/spec-baselines.json`) and normalized the way the workflow does it. The eleven current hashes matched the issue before the baselines moved.

- **claude-code-hooks:** the event list still matches `VALID_EVENTS` in `crates/agnix-core/src/schemas/hooks.rs`, including `StopFailure`, `WorktreeCreate`, `WorktreeRemove`, `CwdChanged`, `DirectoryAdded`, `FileChanged`, `ConfigChange`, `InstructionsLoaded` and `PostCompact`. The SessionEnd 1.5 second budget, the exec form, the matcher table, `mcp__plugin_<plugin-name>_<server-name>__<tool>` naming, the PowerShell `$CLAUDE_PROJECT_DIR` spelling and the case-sensitivity note (2.1.331) are still in the page. The nineteen hook rules the baseline lists for this page hold (CC-HK-001 to CC-HK-035).
- **claude-code-memory:** the four hops, the 200 line and 25 KB limits, paths with spaces, `CLAUDE.local.md`, the `Exclude` column and imports are unchanged. CC-MEM-001 to CC-MEM-021 and CC-SET-040 hold.
- **claude-code-plugins:** the required `name`, `description` and `version` keys, the semantic-version range wording (CC-PL-021), strict objects, the dependency table, the standard layout and the `monitors` section are unchanged. The ten plugin rules the baseline lists for this page hold (CC-PL-002 to CC-PL-023). The standard layout now lists a `bin/` directory that CC-PL-002 does not check; this is a coverage gap for the owner, not a stale claim.
- **claude-code-skills:** the 500 line and 5,000 token budgets, the frontmatter fields, the `model`, `context` and `agent` rows, the listing budget, the inline `!` command form and the effort tokens are unchanged. The twelve rules the baseline lists for this page hold (CC-SK-001 to CC-SK-028 and AS-021).
- **claude-code-subagents:** the 32 name limit, the 15,000 token budget, the `disallowedTools` precedence, unique names, the frontmatter rows and the v2.1.267 `bypassPermissions` exception note are unchanged. The page no longer states a 2.1.200 version, which the CC-AG rule text still cites (owner finding, not a stale claim). The twenty-two rules the baseline lists for this page hold (CC-AG-001 to CC-AG-024, CC-MEM-016 and CC-MEM-020).
- **mcp-spec:** the JSON-RPC 2.0 requirement and the parse-error rule still hold (MCP-001, MCP-007).
- **mcp-spec-tools:** the required `name` and `description` fields, the name format rules (1 to 128 characters, no spaces or commas, unique within a server), the valid JSON Schema requirement for `inputSchema` and `outputSchema`, the `x-mcp-header` transport header and the empty-properties rule for no-parameter tools are unchanged (MCP-002, MCP-003, MCP-004, MCP-013, MCP-014, MCP-030, MCP-031, MCP-033). The page no longer lists the four `ToolAnnotations` hints; they are still defined in the [tagged schema](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/2026-07-28/schema.ts) (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`), which is the source MCP-006 cites.
- **mcp-spec-prompts:** the required `name` field and the `arguments` rules are unchanged (MCP-016).
- **mcp-spec-resources:** the required `uri` and `name` fields are unchanged (MCP-015).
- **mcp-spec-security:** the plaintext-secret warning and the dangerous-command guidance are unchanged (MCP-018, MCP-019). The wildcard-bind sentence MCP-021 cites is on the transports page, which is not in the reported set.
- **mcp-spec-versioning:** the protocol version negotiation rules are unchanged (MCP-008, MCP-020).

No rule text, evidence quote or test needed to change for these sources. Their `hash` values (and `last_checked` where the entry carries one) are refreshed in `.github/spec-baselines.json`.

## Verification

| Read-only check | Before | After |
| --- | --- | --- |
| Release watcher (`UPDATE_BASELINES=true scripts/check-tool-releases.sh`) | 12 matches, 2 new, 1 skipped, 0 errors | 14 matches, 0 new, 1 skipped, 0 errors |
| Spec sentinel reproduction (eleven reported sources) | 11 changed, 0 fetch failures | 11 match, 0 fetch failures |
| `cargo test -p agnix-core --test new_tool_onboarding` | 73 passed, 0 failed, 2 ignored | 75 passed, 0 failed, 2 ignored |
| `python3 scripts/tool-support-policy.test.py` | 9 passed | 9 passed |

`node scripts/sync-rule-bookkeeping.js --check` passed after regeneration. The rule count is unchanged (no rule added or removed), so AGENTS.md and CLAUDE.md are untouched.
