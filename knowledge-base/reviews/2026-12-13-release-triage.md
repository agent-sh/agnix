# Tool-release triage, 2026-12-13

Reviewed issues #2013, #2014, #2015 and the three Claude Code pages named for #2016. Version markers come from `UPDATE_BASELINES=true bash scripts/check-tool-releases.sh` (one tool at a time). Spec hashes use the spec-drift recipe: `curl -fsSL --max-time 30 -A agnix-release-watch/1.0` with the default Accept header, command substitution (trailing newlines stripped), `sed 's/\r$//'`, then `sha256sum`.

## Claude Code v2.1.346 (#2013)

`releases?per_page=8` and `tags?per_page=15` both start at v2.1.346 (published 2026-12-11T19:54:56Z). No newer stable tag. The watcher snippet is `{"id":"claude-code","version":"v2.1.346"}`.

The notes add one settings key, `sandbox.allowNewRepositories`. The live settings reference (https://code.claude.com/docs/en/settings-reference.md, fetched 2026-12-13) says:

> Scope: User or managed. Type: Boolean. Requires Claude Code v2.1.346 or later. Turning this key on weakens the sandbox.

The index row is the same scope. Claude settings have no closed unknown-key denylist, so the key was not rejected. CC-SET-034 did not list it, so a project or local file that set it was not reported. It is now a user-or-managed key, same as `sandbox.allowAppleEvents`. A managed file does not report it. The scope table is not version-gated, matching the v2.1.341 and v2.1.345 additions. A non-boolean value is not type-checked; there is no shared boolean walker, and the last two scoped-key additions did not add a type rule either.

The rest of the notes are runtime, UI, telemetry, sandbox binary lookup, or hook payload behavior. `sandbox.bwrapPath` and `sandbox.socatPath` were already managed-only. No new hook event.

The settings index (260 keys) was compared with `SCOPED_KEYS`. The only restricted-scope key missing from that table, besides `autoContinueAtUsageLimit` (left out on purpose: a project value turns the feature off rather than being ignored), is `desktopMcpServersListScope`. Its entry says "Requires Claude Desktop v6.28899.2 or later" and "Set it, with the same value, in each source that holds your lists, apart from a Claude apps gateway policy, and nowhere else." That is not established as a Claude Code settings.json key this sweep reads, so it was not added. `permissions.webFetchAllowRulesSkipAsk` is still in `SCOPED_KEYS` and is not in the live index; the v2.1.345 review added it from the release notes, and this sweep did not re-validate that note, so the key stays.

## Cursor 3.34.14 (#2014)

The stable endpoint returned `{"name":"3.34.14"}` on 2026-12-13. It has not moved past the issue. The watcher snippet is `{"id":"cursor","version":"3.34.14"}`. The endpoint publishes no patch notes. https://cursor.com/changelog (HTML, fetched 2026-12-13) has no `3.34` string. Its newest dated entry is Dec 7, 2026, "Multiplayer Agents Everywhere you Work", which names Slack, Teams, GitHub, Linear and Jira, not `.cursor/rules`, hooks, environment, MCP, permissions or CLI config. No validated config surface. Baseline only.

## Pi v1.10.0 (#2015)

Releases and the tag regex both stop at v1.10.0 (published 2026-12-11T22:48:19Z). The watcher snippet is `{"id":"pi","version":"v1.10.0"}`.

Recursive trees for v1.9.1 and v1.10.0 are not truncated. All five `packages/coding-agent/schemas/*.json` blobs are identical. The v1.10.0 settings schema raw SHA-256 is `09acfac16ad770e47cb2cfe907c555499a48df77ca7db25b934f5a86784d874e`, the digest in `sources.json` for the vendored v1.9.1 constraints. The other four schema blobs equal the v1.8.0 blobs those vendored files were taken from. `additionalProperties` on settings stays `true`.

`docs/mcp.md` changes how a connecting `codemode` or `deferred` server is waited for. It does not add an `mcp.json` key, and `mcp.schema.json` is unchanged. `resource-loader.ts` dedupes a context file reached through a symlink or different Windows casing. That is not a new settings field. The breaking change is the extension API: `codemode` `reachesTools` returns no tools, and callers use `pi.registerPendingNamespace()`. That is not a file agnix validates. No rule or vendored schema change.

## Spec drift #2016 (three Claude Code pages)

Hashes reproduced the issue's current values:

| Source | Previous | Current |
| --- | --- | --- |
| claude-code-best-practices | `0882b3458385...` | `191b2248d57e327820dd7b7b55c5127e9b3d7d5f36ffe2d2521fad948c6095fd` |
| claude-code-hooks | `4fa165622ff7...` | `34351b733b75501219e284aff7a29078cb52f48448e264508ebf656a9a978b8b` |
| claude-code-memory | `f3990b7507cc...` | `5430629810e833eff7dec01f9caf21c21dc25c15ee1fcd7156de6ec3081221c1` |

The other sources in #2016 (plugins, skills, sub-agents, MCP pages) were not re-fetched. Their hashes were not refreshed.

Hook event headings on the live page are the 35 names in `VALID_EVENTS`, plus Limitations and Disclaimer. Hook types remain `command`, `http`, `mcp_tool`, `prompt` and `agent`. No new config field the unknown-type check would reject. The page now has an `Interrupt` section that says "Requires Claude Code v2.1.335 or later." CC-HK-001 already accepts `Interrupt` and already uses that floor. The rule text no longer says the section is missing. Validator behavior is unchanged.

Best-practices claims that the listed rules quote still appear: "the file works best when it only holds what Claude couldn't work out from the code itself", "Only write down what Claude can't find by reading the repo, or what it would otherwise spend time rediscovering every session", "Add IMPORTANT or ALL CAPS to instructions Claude keeps missing", and the `think step by step` sentence. Memory still says `/doctor` "cuts content Claude can derive from the codebase, such as directory layouts, dependency lists, and architecture overviews", "`paths` is the only field Claude Code reads from a rule", "Rules without `paths` frontmatter are loaded at launch with the same priority as `.claude/CLAUDE.md`", the 200-line or 25KB `MEMORY.md` load, and "Write instructions that are concrete enough to verify" with the 2-space example. The combined-limit sentence is now "files under that size add up past a combined limit" rather than "files that are each within that length". The limit is still undocumented, and CC-MEM-015's 400-line threshold stays an agnix heuristic. No rule rewrite.

`verified_on` is 2026-12-13 for the 61 rules listed on these three sources, and for CC-SET-034. Rules that also cite pages this sweep did not fetch (the Anthropic prompting guide, Cursor, Windsurf, Copilot, the settings page for CC-MEM-020) were not re-checked on those other pages.

## Not changed

No new rule IDs. Locales are unchanged: CC-SET-034's message already names the key it is given. Vendored Pi schemas are unchanged. Issue #2016's other sources were not triaged.
