# Spec review - 2026-12-06

The spec sentinel reported five drifted Claude Code documentation pages in #1963, about a minute after v0.64.0 was published: the hooks reference, the memory page, the plugins reference, the skills page and the sub-agents page. No release marker moved, so `.github/tool-release-baselines.json` is unchanged.

| Issue | Reviewed sources | Finding |
| --- | --- | --- |
| #1963 | Five Claude Code pages: hooks, memory, plugins reference, skills, sub-agents | CC-HK-025 reported the documented Notification matcher `auth_storage_failure` as unknown (false positive, fixed). CC-HK-002 did not report a `type: "mcp_tool"` hook on `Setup`, which Claude Code always skips (now reported), and did not run on skill and subagent frontmatter hooks (now it does). No event, frontmatter field or manifest field was added or removed. |
| #1963, rules the sentinel did not list | The 63 rules that cite one of the five pages without being in the sentinel's lists | CC-SK-005 rejected subagent names the sub-agents page allows (false positive, fixed). The 63 rules are now in the sentinel's lists. |
| Best practices page (not a sentinel source until now) | `code.claude.com/docs/en/best-practices`, read in full | CC-MEM-017 told users to keep emphasis for the one line Claude keeps skipping, which the page now lists as advice to stop following (text and message changed). The page is now a tracked source. |

Across the three parts, 25 rule texts and the messages of five rules quoted or repeated sentences the pages no longer carry.

## #1963: reported sources

Each source was fetched with the sentinel's own request (user agent `agnix-release-watch/1.0`, the default Accept header, command substitution stripping trailing newlines, CRLF normalization) and the five current hashes reproduced the issue's twelve-character prefixes before the baselines moved: `claude-code-hooks` 4fa165622ff7, `claude-code-memory` f3990b7507cc, `claude-code-plugins` 914ddbd3b6a1, `claude-code-skills` 86935973c25c, `claude-code-subagents` 0b531f21b436.

The previous content comes from Wayback Machine captures. The memory capture of 2026-11-28, the skills capture of 2026-11-29 and the sub-agents capture of 2026-11-30 hash to the 2026-11-29 baselines (9fc4baa5ee20, 3a1af9b70036, 90d9474f12c1), so those three diffs are exact. No capture of the hooks page hashes to its baseline (the 2026-11-27 capture is 76bea60fea44 and the 2026-12-02 capture 7e8979930620), and the only capture of the plugins reference is from 2026-11-19 (7e3afec3734d). Those two diffs therefore include changes the 2026-11-29 and 2026-12-02 reviews already covered, and every rule claim was checked against the live text rather than against the diff alone.

- **claude-code-hooks** (CC-HK-001 to CC-HK-035 as listed): the page documents the same 34 events and still has no `Interrupt` section, so CC-HK-001 and CC-HK-025 keep the v2.1.335 release note and the binaries as evidence. The Notification matcher values include `auth_storage_failure` ("requires v2.1.288 or later"), which CC-HK-025 reported as unknown; it is now accepted. An explicit `claude_code` pin older than v2.1.288 still gets the finding, and the three `quota_auto_resume_*` values ("require Claude Code v2.1.234 or later") now follow the pin the same way. "Only `type: "command"` hooks run on `Setup`. A `type: "mcp_tool"` hook on `Setup` is always skipped", so CC-HK-002 now reports that combination; SessionStart is not reported, because its `mcp_tool` hooks run after `/clear` or a compaction. This is reported without a version pin, unlike `overloaded` below, because the page gives a structural reason and not a change in a release: "`SessionStart` at launch, including with `--continue` or `--resume`, and every `Setup` event fire before the session's MCP servers are available to hooks." CC-HK-002 now also runs on `hooks` in skill and subagent frontmatter, which is written "in the same configuration format as settings-based hooks"; the rule is renamed "Hook Type on Unsupported Event", since it covers prompt, agent, http and mcp_tool hooks. The StopFailure values no longer include `overloaded` ("For an HTTP `529` overloaded response, the value is `server_error`"); the page gives no version, so the value stays accepted and the rule text says why. The "MCP tool hook fields" table now has the `onFailure` row that CC-HK-029 said was missing. The other changes are wording (`timeout`, `if` and `shell` rows, "hook failed" notices), payload fields (`createdFiles`, `deletedFiles`) and examples.
- **claude-code-memory** (CC-MEM-001 to CC-MEM-021 as listed, CC-SET-040): three prose edits. Two quotes that predate the baseline were corrected: "Rules without `paths` frontmatter are loaded at launch with the same priority as `.claude/CLAUDE.md`." (CC-MEM-015) and "While auto memory is on, the first 200 lines or 25KB of `MEMORY.md`, whichever comes first, load at session start." (CC-MEM-016). The best-practices page no longer has the Exclude column CC-MEM-021 quoted; the rule and its message now cite "Describe your architecture and file layout in `CLAUDE.md`" from that page's list of retired advice.
- **claude-code-plugins** (CC-PL-002 to CC-PL-023 as listed): the `homepage` row is now "Documentation URL. Must parse as a URL", without "or the plugin fails to load", which matches what CC-PL-010 already does since v2.1.326; its text no longer says the table lags. `shutdownTimeout` "Defaults to `60000` on v2.1.333 or later"; agnix does not check the default. Quotes for CC-PL-002, CC-PL-004 and CC-PL-019 were brought to the live wording.
- **claude-code-skills** (AS-021, CC-SK-001 to CC-SK-028 as listed): the frontmatter table has the same 20 fields agnix knows. `paths` is now relative to the primary working directory, and synced skills' `!` commands can run in terminal sessions under permission checks; neither is a validated surface. Every quote is on the live page. The tools reference still lists the 54 names CC-SK-008 accepts.
- **claude-code-subagents** (CC-AG-001 to CC-AG-024 as listed, CC-MEM-016, CC-MEM-020): the frontmatter table has the same 19 fields. The `manual` alias no longer carries a minimum version on either page (CC-AG-004 text), the duplicate-name note is now "Keep `name` values unique across subfolders. If two files under the same `.claude/agents/` directory declare the same name, Claude Code loads only one of them." (CC-AG-023 text and message), and the heading CC-AG-019 cites is "Frontmatter reference".

`verified_on` moves to 2026-12-06 for the 73 listed rules and for CC-PL-010.

## Rules the sentinel did not list

63 rules cite one of the five pages in their evidence URLs without being in the `rules` arrays of `.github/spec-baselines.json` (counted over `knowledge-base/rules.json`: hooks 14, memory 13, plugins manifest reference 15, skills 20, sub-agents 2, with CC-SK-010 on two pages). Each was read against the live page, and every quote was searched in the live text of the page it comes from. Pages of other vendors that these rules also cite were fetched for the search, and are otherwise outside this review.

- **CC-SK-005** required a skill's `agent` to be a built-in agent or a kebab-case name of at most 64 characters. The skills page: "Options include built-in agents (`Explore`, `Plan`, `general-purpose`) or any custom subagent from `.claude/agents/`." The sub-agents page: `name` is a "Unique identifier of at most 256 characters, such as `code-reviewer` or `reviewer-v2`", and Claude Code skips an agent file with "A `name` that starts with `-`, contains `:`, or is longer than 256 characters". So `agent: CodeReviewer` was an error with an unsafe fix although a subagent can carry that name. The rule now reports only an empty value, a leading `-`, or more than 256 characters, per `:`-separated part (a plugin's agents carry a scoped name such as `my-plugin:code-reviewer`).
- **Stale quotes and section names**, corrected to the live wording: CC-MEM-014 ("Imports help you organize a long file but don't reduce its context cost, because imported files load together with the CLAUDE.md that imports them."), CC-SK-007 (the sentence "Workspace trust doesn't gate this field." is gone; the rest is unchanged), CC-PL-015 (the section is "How each key combines with its default location"), CC-PL-017 (the manifest reference table now has the `engines` row; `optionalDependencies` is still not on the page), CC-MP-002 and CC-MP-004 (marketplace reference wording), AS-003 ("If omitted, uses the first non-empty line of the markdown content.").
- **No change needed** for the other rules: their quotes are on the live pages and their detection matches them. For the hooks rules this includes "This field is only available on `type: "command"` hooks." (CC-HK-013), the `once` row ("Only honored for hooks declared in skill frontmatter; ignored in settings files and agent frontmatter", CC-HK-014), the ten events without matcher support (CC-HK-018) and the required `url`, `server` and `tool` fields (CC-HK-020, CC-HK-026, CC-HK-027).

`verified_on` moves to 2026-12-06 for 57 of them (CC-PL-010 moved in the first part). It does not move for five rules whose quotes from another vendor's page were not found on the fetched page: REF-001 (Gemini CLI memport), XP-004 and XP-006 (VS Code custom instructions), AS-004 and AS-008 (Claude platform skills guide). All 63 are now in the matching `rules` arrays (CC-SK-010 under two pages, and CC-SK-005 also under the sub-agents page, which it now cites), together with CC-AG-011 (hooks) and CC-HK-030 (plugins), which were listed under another page only, and PE-005 (memory), which now cites that page.

## Best practices page

`code.claude.com/docs/en/best-practices` was not a sentinel source. The page was rewritten by its 2026-10-27 capture, the earliest one since September: it has no Include and Exclude table any more, and it ends with "What you can stop doing", a table of advice that current models have made unnecessary. Five rules cite it, and each was read against the live page.

- **CC-MEM-017** quoted "If Claude keeps skipping one instruction, add emphasis such as "IMPORTANT" to that line alone." That sentence is on neither the best-practices page nor the memory page: not in the live text, not in the best-practices captures of 2026-10-27, 2026-11-19 and 2026-11-29, and not in the memory captures of 2026-10-21 and 2026-11-12. The live page lists "Add IMPORTANT or ALL CAPS to instructions Claude keeps missing" as advice to stop following: "Older models sometimes needed the emphasis. Current ones follow a plainly worded line, and piling on emphasis mostly makes Claude over-apply the rule. If it's a rule that can't bend, turn it into a hook or a deny rule. If the line is getting lost in a long file, the file needs to be shorter." The rule text, its message, its suggestion and its Fix line now say that, and no longer tell users to keep emphasis for one line. Detection is unchanged: the page's harm is "piling on emphasis", so the agnix threshold of more than five emphasized lines still stands for that, and a single emphasized line is unnecessary per the page but not reported.
- **PE-005** quoted "Self-evident practices like "write clean code"" and **CC-MEM-010** quoted "Anything Claude can figure out by reading code", both from the removed Exclude column. PE-005 now cites the memory page ("Write instructions that are concrete enough to verify") and "Only write down what Claude can't find by reading the repo, or what it would otherwise spend time rediscovering every session."; CC-MEM-010 cites "the file works best when it only holds what Claude couldn't work out from the code itself". CC-MEM-021 was corrected in the first part.
- **PE-002**: its suggestion recommended "a general instruction such as 'think thoroughly'". The page lists "`think hard`, `think harder`, `be thorough` in the prompt" as advice to stop following, and says "Phrases like `think step by step` or `be thorough` are ordinary prompt text rather than keywords. The main control for how hard Claude thinks is the effort level". The suggestion now points at the effort level, and the rule cites the page.
- **Other rows of the table** (context window management, subagents to protect the context window or for a better answer, "keep going" prompts): no agnix rule for Claude Code files recommends any of them. "Describe your architecture and file layout in `CLAUDE.md`" agrees with CC-MEM-010 and CC-MEM-021.

The page is now tracked as `claude-code-best-practices` in the S tier (hash 0882b3458385, computed with the sentinel's request), with the five rules that cite it. `verified_on` moves for CC-MEM-010, CC-MEM-017 and PE-002. PE-005 keeps its date: the VS Code sentence it quotes was not found on the fetched page.

## Follow-up: gaps closed (Claude Code and cross-vendor quotes)

Evidence read on 2026-12-06: the live pages, the Claude Code changelog on `main` and at the tags v2.1.170, v2.1.250, v2.1.300 and v2.1.325, and the shipped program. The program was read from the npm registry: `cli.js` of `@anthropic-ai/claude-code` 2.1.78 and 2.1.100, and the `@anthropic-ai/claude-code-linux-x64` builds 2.1.110, 2.1.150, 2.1.170, 2.1.200, 2.1.220, 2.1.240, 2.1.250, 2.1.270, 2.1.300, 2.1.318, 2.1.325 and 2.1.337. Each was downloaded into an empty directory and searched as text; nothing was run. The 2.1.337 tarball has SHA-256 707ad7e061a871d06bb8bc6ef2d0b8ea9b75402b106bfc31fae0b3e0806740e9, and `knowledge-base/rules.json` carries the quoted lines under `binary_probes` for CC-HK-025, CC-SK-005 and CC-AG-019.

- **StopFailure `overloaded` (CC-HK-025).** There is no version where a 529 stopped producing `overloaded`, because no shipped build produced it. StopFailure passes on the `error` of the failed assistant message (`g=e.error??"unknown"` then `hook_event_name:"StopFailure",error:g`). No build from 2.1.78, where the event arrived, to 2.1.337 holds an `error:"overloaded"` assignment, and from 2.1.150 on the message for "Repeated 529 Overloaded errors" is built with `error:"server_error"`. The value was only listed: in the `/hooks` menu from 2.1.170 on (not in 2.1.150), in the `SDKAssistantMessageError` type that retry events also use, and in the hooks reference until November (the 2026-11-09 capture has it, the 2026-11-25 capture does not). The changelog has one StopFailure entry, at 2.1.78, on `main` and at all four tags. CC-HK-025 now reports the matcher on every release, with a message that names `server_error`; the hooks reference says the same: "For an HTTP `529` overloaded response, the value is `server_error`". The same search showed a value the page lacks: `verification_required` is assigned in the 2.1.270 and 2.1.337 builds, listed in their `/hooks` menu and present in the v2.1.337 type declarations, so CC-HK-025 accepts it.
- **Inline hooks in `plugin.json`.** The plugins reference: "`hooks` takes a `.json` file path, an inline hooks object in the same shape as `hooks` in `settings.json`, or an array mixing both" and "An inline object is the event map itself, with no wrapper." The hook validator's document check is now a function that the plugin validator calls for an inline object in `.claude-plugin/plugin.json`, with plugin origin, so every CC-HK rule runs there as on the plugin's `hooks/hooks.json` (CC-HK-001 event names, CC-HK-002, the handler schema rules, and CC-HK-010, CC-HK-034 and CC-PL-025 in their plugin form). A finding in an object written directly as `hooks` points at its own line. An object inside an array is not at `hooks.<event>` in the file, so its findings point at the array element and carry no fix. Path entries stay with CC-PL-007, and CC-PL-025 is reported once.
- **Skill `agent` value (CC-SK-005).** The 2.1.337 build matches the value exactly: `function bRt(e,t){return e.find((n)=>n.agentType===t)??e.find((n)=>n.prefixedType===t)}`. When nothing matches, the skill still runs, on another agent: `Wt=Z??R.find((Ut)=>Ut.agentType==="general-purpose")??R[0]`, with the log line "agent '...' is not available as a fork base, running on '...'". So `EXPLORE`, `General-Purpose` or `general_purpose` do not select the built-in agent. CC-SK-005 now reports such a variant as a warning with the built-in name as an unsafe fix, unless a subagent under a `.claude/agents/` directory at or above the skill, or in the `agents/` directory of the skill's plugin, declares exactly that name. It is a warning because user-level subagents are not visible to a project lint.
- **`mode` in agent frontmatter (CC-AG-019).** Claude Code does not read it. The 2.1.337 build validates agent frontmatter with a strict schema (`agent:f(()=>uRa().strict())`) that has no `mode` key, and it names `mode` in the table of keys it reports as "frontmatter keys Claude Code does not recognize or apply" (`["mode",null]`: reported, with no suggested spelling). The 2.1.100 loader read no `mode` key either, and the changelog entries on agent frontmatter do not mention one. agnix stops accepting it: CC-AG-019 reports `mode` like any other unknown key.
- **`knowledge-base/agent-config-optional-fields.md`.** The whole hook event table follows the live hooks reference now: 34 events, with the matcher column from "Matcher patterns", "Can Block?" from "Exit code 2 behavior per event" and "Supports Prompt?" from "Prompt-based hooks". The rows were checked against the page by script.
- **Other vendors' quotes.** Each page was fetched again and the rule re-quoted from it:
  - WS-008 and the Windsurf sentence in PE-005: `docs.devin.ai/desktop/cascade/memories` and `.../cascade/agents-md` both redirect to "Devin Local Customizations" (`docs.devin.ai/desktop/devin-local/customizations`). Its "Best practices" list has "Skip generic rules such as "write good code"." and "Keep rules short and specific. Rules are in the context of every session, so they cost tokens on every message." The "Less Effective Example" of the old AGENTS.md page is not published any more, on that page or on the Devin CLI rules page it links to; the phrases it listed stay in WS-008 as an agnix heuristic. The vendor still supports the rule, so detection is unchanged; the message no longer says the rules are "baked into Cascade's training data".
  - PE-005, VS Code: "Name real paths, commands, and conventions instead of generic advice." replaces "Avoid generic advice that applies to any project."
  - XP-004 and XP-006, VS Code custom instructions ("Resolve conflicting instructions"): "Keep shared requirements consistent across personal, repository, and organization guidance. Don't rely on a universal precedence order: combination rules differ by harness."
  - REF-001, Gemini CLI memport: "The import processor supports both relative and absolute paths"; the `@../shared/style-guide.md` example is gone, and the path formats still include `@../file.md` and `@/absolute/path/to/file.md`.
  - AS-004 and AS-008, Claude API skills guide: "`name`: Maximum 64 characters, lowercase letters/numbers/hyphens only, no XML tags, no reserved words (`anthropic`, `claude`)" and "`description`: Maximum 1,024 characters, non-empty, no XML tags". CC-SK-030 and CC-SK-031 quote the same two lines and were corrected with them.
  Every vendor still supports its rule as written, so no behavior changed. `verified_on` moves to 2026-12-06 for WS-008, PE-005, REF-001, XP-004, XP-006, AS-004, AS-008, CC-SK-030 and CC-SK-031: every evidence URL of each was fetched.

Seen on the way and left as they are:

- The 2.1.337 agent schema also has `observer`, `observerMessage`, `observeToolResults` and `observeSubagents`. No page or release note documents them, and no earlier build was checked for them, so CC-AG-019 still reports them as unknown.
- Eight other WS rules (WS-001, WS-002, WS-004 to WS-007, WS-010 and WS-011) cite `docs.devin.ai/desktop/cascade/memories`, which now redirects to the Devin Local customizations page (rules live in `.devin/rules/` there, with the `.windsurf` files as legacy imports). Those rules were not re-read here.

## Not done

- **StopFailure `overloaded`.** Closed in the follow-up above: no shipped build produces the value, so CC-HK-025 reports it on every release.
- **Inline hooks in `plugin.json`.** Closed in the follow-up above: the CC-HK rules run on an inline `hooks` object in a Claude Code plugin manifest.
- **Other vendors' quotes.** Closed in the follow-up above: WS-008, PE-005, REF-001, XP-004, XP-006, AS-004 and AS-008 quote the current pages, and their `verified_on` moved.
- **Near misses of built-in agent names.** Closed in the follow-up above: the shipped program matches the value exactly, so CC-SK-005 reports a case or separator variant of a built-in name.
- **CC-MEM-017 threshold.** The best-practices page says adding IMPORTANT to a line "probably won't fix it", which would support reporting a single emphasized line. The rule keeps its threshold of more than five lines, because the harm the page names is "piling on emphasis" and all-caps MUST or NEVER on a few lines is common in instruction files.
- **AGM-004 for Claude Code only projects.** AGM-004 asks for a project overview in the root AGENTS.md, from agents.md and Copilot. The best-practices page lists "Describe your architecture and file layout in `CLAUDE.md`" as advice to stop following. AGENTS.md is read by many tools, so the rule is unchanged; skipping it when a project selects only Claude Code is a proposal.
- **`knowledge-base/agent-config-optional-fields.md`.** Closed in the follow-up above: the whole hook event table follows the live hooks reference.
- **`mode` in the agent frontmatter.** Closed in the follow-up above: Claude Code does not read the key, and agnix no longer accepts it.
- **Binaries.** The Claude Code binaries were not probed again for `Interrupt`; the December 5 review did that for v2.1.335 to v2.1.337.

## Verification

Run on Linux on the reviewed tree: `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, the workspace tests, `scripts/check-locale-sync.sh`, `node scripts/sync-rule-bookkeeping.js --check`, `python3 scripts/check-rule-counts.py`, `python3 scripts/tool-support-policy.test.py`, the eval suite and the self-lint. New and changed tests cover the behavior changes: `auth_storage_failure` on Notification, `mcp_tool` on `Setup`, `mcp_tool` on `SessionStart` staying clean, CC-HK-002 on skill and subagent frontmatter hooks (including an event newer than the pinned release, which stays with CC-SK-010), and the names CC-SK-005 accepts and rejects.

A release build of the reviewed tree was also run over 131 local repositories (17,034 checked files) and compared with agnix 0.62.1 on the same files. The only difference is six CC-PL-024 notes, a rule added in 0.64.0; CC-HK-002, CC-HK-025, CC-SK-005, CC-MEM-017 and PE-002 report nothing in those repositories with either build.

## Follow-up: gaps closed (Grok and Cursor)

Two items from "Known gaps left for later" of the 2026-12-05 review. The evidence was fetched again on 2026-12-06: `cursor.com/install` still installs Cursor CLI 2026.12.04-3564be9 (`agent-cli-package.tar.gz`, sha256 `9a4e9409f1c7505827289229a8c8327c2ab5796226402f094e1a8cc8e9c5d91d`, the same digest as on 2026-12-05), `storage.googleapis.com/grok-build-public-artifacts/cli/unified/latest` still answers 2.0.13 (`agent-host-2.0.13-macos-aarch64`, sha256 `f32e573dfcc432013d72bfba2f185999040760ca2a1609bbae72a63f599921aa`, equal to the published `.sha256`), and the Grok workflows guide, the Grok changelog and the two archived Cursor CLI reference pages were fetched. Both programs were read as text and not run.

- **CUR-039, a project `.cursor/cli.json` without `allow` or `deny`.** In `dist-package/index.js` the project file is checked with `a=l.r0.partial().safeParse(e)`. `r0` is `J=i.rej(E.shape)`, with `E=i.Ikc({permissions:c})` and `c=i.Ikc({allow:i.YOg(i.YjP()),deny:i.YOg(i.YjP())})`: an object whose two keys are arrays of strings, neither optional. `partial()` wraps only the keys of the outer object (`new t({type:"optional",innerType:e})` for each key of its shape), so `permissions` may be absent, and when it is present both lists are required. A failure is passed to `r.onError(1,t)` with "Invalid project config at ${o}: schema validation failed.", and the entry point sets `onError:(t,e)=>{(0,J.p2)(e),process.exit(t)}`. The archived configuration reference agrees: `permissions.allow` and `permissions.deny` are rows of its "Required fields" table. CUR-039 now reports each missing list as an error on the `permissions` key of a project file. The global `cli-config.json` is not reported: it goes through `n=l.Kr.safeParse(r.config);if(n.success)return{config:n.data,repaired:r.repaired};const s=g(d,r.config),o=l.Kr.strip().safeParse(s)`, where `g` merges the file over the defaults `d`, which hold `permissions:{allow:["Shell(ls)"],deny:[]}`, so a missing list is filled in. Tests cover a missing `deny`, a missing `allow`, an empty `permissions`, a list of the wrong type (reported as that, not as missing), and the clean cases: both lists, no `permissions`, and the same three shapes in the global file.
- **GRK-WF-001, shape warnings that ended the check.** What Grok does after each shape problem is not in the public guide; the 2.0.13 binary only shows that its loader has one message per problem and that `/workflow list` "lists each file it left out and why". So no claim about Grok changed, and no message changed. What changed is what agnix reads after a warning: the two cases the gap names (a `#!` line below line 1, an opening that is not exactly `/**`), and also a line without the ` *` prefix and a close that is not bare, no longer end the check. The keys are read wherever the two `---` lines can be found, so the errors the public guide states ("Any other key, or a key other than `phase` given twice, stops the file from loading", the required `name` and `description`) are reported in the same run. The check still stops where the keys cannot be read without guessing: a comment that ends on its first line, a comment cut off before its closing `---` by a value that holds `*/`, and fewer than two `---` lines. Each shape problem is reported once per file. A comment with no close is reported on the line where it breaks off, with the close message. Tests cover each shape problem followed by an unknown key (warning and error both reported), a missing `name` and a repeated phase title after a shape warning, the once-per-file rule, the two cases where the check stops, and each shape problem on an otherwise valid file (the warning alone).

Not verified: whether Grok Build reads a key line that lacks the ` *` prefix or continues after a `#!` line below line 1. The program was not run, and the binary's strings do not show the loader's control flow. This does not affect the findings, which are reported for the file as written.

`verified_on` moves to 2026-12-06 for CUR-039 and GRK-WF-001, whose evidence URLs were all fetched. WS-008 is assigned to another review and was not touched.

## Follow-up: gaps closed (Kiro reviewer and Pi)

The December 5 review listed two gaps under "Known gaps left for later" for these two tools. Both are closed here. All evidence below was fetched or run again on 2026-12-06; Pi's latest release is still v1.8.0 and the latest Kiro CLI is still 3.8.1.

### PI-MCP-006 and a relative path with a space

The gap: `"command": "my tools/server"` was reported whenever agnix could not look the path up (the server sets `cwd`, or no project root is known).

Evidence:

- Pi docs, `packages/coding-agent/docs/mcp.md` at v1.8.0: "`command` is one executable and `args` contains its arguments. It is not a shell command string." and "Stdio servers use `command`, `args`, `env`, and `cwd`. Relative `cwd` values resolve against the session directory. A leading `~/` in `command`, an argument, or `cwd` names the home directory."
- `packages/coding-agent/src/extensions/mcp/runtime.ts` at v1.8.0, lines 133 and 135: `command: expandHome(config.command),` and `cwd: resolve(cwd, expandHome(config.cwd ?? ".")),`.
- `packages/coding-agent/src/extensions/mcp/config.ts` at v1.8.0, line 141: `const projectConfig = options.projectTrusted ? join(options.cwd, CONFIG_DIR_NAME, "mcp.json") : undefined;`. For a project file the session directory is the folder that holds `.pi`.
- `packages/mcp/src/transports/stdio.ts` at v1.8.0: `crossSpawn(this.options.command, this.options.args ?? [], {` with `cwd: this.options.cwd`, and no shell.
- The shipped transport, run on Linux (`@earendil-works/pi-mcp` 1.8.0, cross-spawn 7.1.2, Node 26.12.0), with `new StdioTransport({command, cwd}).start()`:

| `command` | `cwd` | Result |
|-----------|-------|--------|
| `my tools/server` | the folder that holds `my tools/` | started |
| `my tools/server` | a subfolder that holds `my tools/` | started |
| `my tools/server` | a folder without it | `spawn my tools/server ENOENT` |
| `node dist/index.js` | a folder where `dist/index.js` exists | `ENOENT` |
| `npx -y example-mcp` | any | `ENOENT` |
| `bin/server --stdio` | a folder where `bin/server` exists | `ENOENT` |
| `bin/server` | the same folder | started |

So a command with a path separator is one path, resolved in the server's working directory and never split at a space.

What changed:

- For a project `.pi/mcp.json` inside the lint root, agnix now resolves a relative command in the server's directory: the folder that holds `.pi`, or the server's `cwd` when it stays inside the project. Before, it resolved in the lint root and did not look at all when `cwd` was set.
- A command of the shape `name word/...` is a path when a folder up to some separator exists there (`my tools/`), and is reported when none does (`node dist/index.js`).
- Where the directory is not known (the user-level file, a `cwd` outside the project or under `~`, a path with `..`, no project root), a command of that shape is no longer reported, unless a later word can only be an argument: an option, or a path that starts at a root, at `~`, at `./` or `../`, or at a Windows drive. `npx -y @scope/pkg` and `node /srv/server.js` are still reported everywhere.
- A command with no separator in any later word (`npx -y foo`) and a leading part that is an existing file (`bin/server --stdio`) are reported as before. The messages and the pin gate are unchanged.

Left as it is, with the reason:

- `node dist/index.js` is not reported where the server's directory is not known. It fails in Pi, but there it cannot be told apart from `my tools/server`, and a wrong error on a working file is worse than a missed one.
- Windows was not probed. The release notes say such a command "is now quoted as one command and fails, as it already did on Linux"; only the Linux transport was run.
- Only the transport class of the shipped package was run, not a whole Pi session with a trusted project.

### REVIEW_RULES.yaml in a monorepo

The gap: a `REVIEW_RULES.yaml` at the root of a monorepo whose only `.kiro/` sits in a package directory was not checked unless `kiro` was in `tools` or a workflow ran the reviewer action.

Evidence:

- kiro-reviewer-action README (main is still 38343df463d6795ee92c5dd62e5be6299b925e33): "For rules Kiro must enforce, add a `REVIEW_RULES.yaml` file at the repository root. Like `REVIEW.md`, it is read from the common ancestor, redacted before it is sent, and limited to 128 KB."
- The same README, "Review one service in a monorepo": "Add `paths` to the existing `pull_request` trigger." and "A matching PR is reviewed in full, not just the files under `services/payments/`." It names no per-project rule file. A rule is limited to a project in the root file: "A rule with `file-patterns` applies only when the PR touches a matching file".
- `src/collect/git.ts` at that commit: `throw new ToolError('NOT_A_GIT_REPO', 'repoPath must be the repository root (git rev-parse --show-toplevel).')`, and both files are read with `git show <merge-base>:<name>` at that root (`showRuleFile(top, mergeBase, 'REVIEW_RULES.yaml', ...)` and `showRuleFile(top, mergeBase, 'REVIEW.md', ...)`).
- Kiro CLI changelog, "Introducing Kiro reviewer (preview)": "Add a `REVIEW.md` file at the root of your repository with guidance in your own words, and a `REVIEW_RULES.yaml` file for specific checks. Kiro reads both from the point where your branch split off from its base, so changes to these files apply after they merge."

So in a repository with several projects the reviewer reads one `REVIEW_RULES.yaml` and one `REVIEW.md`, at the repository root, and nothing below it.

What changed:

- A `.kiro/` directory in a project below the root now shows Kiro use for the root files, so KR-RV-001 to KR-RV-006 check the root `REVIEW.md` and `REVIEW_RULES.yaml` of such a monorepo. The search goes four levels below the root (`services/payments/api/.kiro`), reads at most 2,000 directories, and does not enter hidden directories, symbolic links or directories of test data, examples and other people's code, so a fixture's `.kiro/` does not count. A selected tool other than Kiro still turns the rules off.
- New rule KR-RV-007 (LOW, info): a `REVIEW_RULES.yaml` below the root of a repository that uses Kiro is not read. The message names the folder and the suggestion says to move the rules to the root file and limit them with `file-patterns`. It is not reported in a directory of test data, examples or other people's code, or in a folder that is another repository (it, or a folder above it below the root, has a `.git` entry). The content rules do not run on such a copy.
- The gate is shared with KR-RV-001, so the root `REVIEW.md` of such a monorepo is now typed as review instructions. A `REVIEW.md` below the root stays generic Markdown when only Kiro is in use, as before.

Left as it is, with the reason:

- What `/review` in the Kiro CLI reads when it is started in a subdirectory was not run. The changelog sentence above and the action's code are the evidence; kiro.dev has no reviewer page besides the changelog entry.
- A `.kiro/` deeper than four levels, or behind a directory name on the skipped list, does not show Kiro use. `tools = ["kiro"]` or a reviewer workflow does.
- `verified_on` moved to 2026-12-06 for PI-MCP-006 and the new KR-RV-007 only. The other KR-RV rules did not change and their limits were not read again today, so their dates stay.

## Follow-up: gaps closed (editor integrations)

The 0.64.0 notes said the JetBrains plugin does not open `REVIEW.md`, `REVIEW_RULES.yaml` or Grok Build workflow files for agnix-lsp, so CC-RV-001 to CC-RV-004, KR-RV-001 to KR-RV-006 and GRK-WF-001 to GRK-WF-004 never showed in the IDE. This follow-up compared what agnix-core detects (`detect_file_type` in `crates/agnix-core/src/file_types/detection.rs`, the Pi, Antigravity and Grok paths in `file_types/native.rs`, and the refinements the pipeline adds) with what each editor integration sends to the server.

How the three files are detected: `REVIEW_RULES.yaml` is `KiroReviewRules` by name in any directory, and the validator reports only on the file at the repository root of a project that uses Kiro (a `.kiro/` directory between the file and the root, a workflow that names `kirodotdev/kiro-reviewer-action`, or Kiro as the selected tool; a Kiro CLI pin below 3.8.1 turns it off). `REVIEW.md` is generic Markdown by path; the pipeline types it `ReviewMd` where the repository shows Claude Code (`.claude/` or `CLAUDE.md` between the file and the root, or the tool selected), and the root file where only Kiro shows. A `REVIEW.md` that a tool directory claims (`.kiro/steering/`, `.claude/rules/`, `agents/`) keeps that type, and one under `docs/` or `.github/` stays skipped. A Grok workflow is a `.js` file directly in `.grok/workflows/` (project, `~/.grok/`, `$GROK_HOME` or `/etc/grok/`). All three conditions are decided by the server, so an editor only has to send the file.

State before this change. "yes" means the integration sent the file to agnix-lsp, "no" that it did not. A row is "no" when the group as a whole was not sent: `plugin.json`, `mcp.json` and, in Neovim, `agents/*.md` were sent wherever they sit, also inside the tool directories of the later rows (`.kiro/settings/mcp.json`, `.codex-plugin/plugin.json`, `.cursor/agents/*.md`).

| Detected files (FileType) | VS Code | JetBrains | Neovim | Zed |
|---|---|---|---|---|
| `SKILL.md`, `CLAUDE.md` and `AGENTS.md` variants, `.claude/settings.json`, `plugin.json`, `mcp.json`, `*.mcp.json`, `.github/copilot-instructions.md`, `*.instructions.md` | yes | yes | yes | yes |
| `REVIEW.md` (ReviewMd) | yes | no | no | yes |
| `REVIEW_RULES.yaml` (KiroReviewRules) | yes | no | no | no |
| `.grok/workflows/*.js` (GrokWorkflow) | yes | no | no | no |
| `mcp-*.json` (Mcp) | yes | no | yes | yes |
| `agents/*.md` (Agent, GeminiAgent) | yes | no | yes | yes |
| Claude Code managed settings, `hooks/hooks.json`, `.claude-plugin/marketplace.json`, `.claude/rules/`, `.claude/commands/`, `.claude/output-styles/`, `MEMORY.md` indexes | yes | no | no | yes |
| Ignore files: `.claudeignore`, `.cursorignore`, `.clineignore`, `.geminiignore`, `.kiroignore` | yes | no | no | no |
| Copilot agents (`.github/agents/`, `*.agent.md`), `*.prompt.md`, `.github/hooks/*.json`, `.github/copilot/settings.json` | yes | no | no (agents: yes) | yes |
| `.github/workflows/copilot-setup-steps.yml` (CopilotHooks) | yes | no | no | no |
| Cursor `.cursor/rules/*.mdc`, `.cursorrules` | yes | yes | yes | only if Zed opens them as Markdown |
| Cursor `.cursor/rules/**/*.md`, `.cursor/agents/`, `hooks.json`, `environment.json`, `cli.json`, `permissions.json`, `.cursor-plugin/marketplace.json`, `.cursorrules.md` | yes | no | no | yes |
| Cline `.clinerules` (file, folder `.md` and `.txt`), `.cline/rules/`, `.cline/workflows/`, `cline_mcp_settings.json` | yes | no | no | Markdown and JSON only |
| Cline hook scripts (`.clinerules/hooks/`, `.cline/hooks/`, any extension or none) | yes | no | no | no |
| OpenCode `opencode.json`, agents and commands (`.md`) | yes | no | no | yes |
| OpenCode `opencode.jsonc`, tools and plugins (`.ts`, `.js`, `.mts`, `.mjs`, `.cts`, `.cjs`) | yes | no | no | no |
| Gemini CLI `GEMINI.md`, `.gemini/settings.json`, `gemini-extension.json`, extension `hooks/hooks.json` | yes | no | no | yes |
| Gemini CLI `.gemini/commands/**/*.toml`, `.gemini/policies/*.toml`, admin policies, and those of an extension in `.gemini/extensions/` | yes | no | no | no |
| Gemini CLI extension `commands/` and `policies/` outside `.gemini/extensions/` (needs the sibling `gemini-extension.json`) | yes | no | no | no |
| Amp `.agents/checks/`, `.amp/settings.json`, managed settings | yes | no (`.agents/checks/`: yes) | no (`.agents/checks/`: yes) | yes |
| Amp `settings.jsonc` | yes | no | no | no |
| Codex CLI `.codex/hooks.json`, `.codex/config.json`, `.codex/prompts/*.md` | yes | no | no | yes |
| Codex CLI `.codex/config.toml` (`.yaml`, `.yml`), `.codex/agents/*.toml`, `.codex/rules/*.rules`, `codex/requirements.toml`, `skills/<skill>/agents/openai.yaml` | yes | no | no | no |
| Windsurf rules, workflows, global rules, `hooks.json` | yes | no | no | yes |
| `.windsurfrules` | yes | no | no | no |
| Kiro steering, agents, hooks (`.json`), `.kiro/settings/*.json`, `permissions.json`, `*.workflow.json`, `POWER.md`, power files, `.amazonq/cli-agents/` | yes | no | no | yes |
| Kiro `*.kiro.hook`, `permissions.yaml`, `*.workflow.yaml` (`.yml`), `kiroignore`, and the near misses of KIRO-026 in `.jsonc`, `.json5`, `.yaml`, `.yml` | yes | no | no | no |
| Pi `.pi/` Markdown and JSON | yes | yes | yes | yes |
| Pi package `package.json` (decided from its content) | yes | no | no | yes |
| Antigravity `.agents/`, `.agent/`, `~/.gemini/config/`, `~/.gemini/antigravity-cli/` | yes | yes | yes | yes |
| Antigravity project folders named `_agents/` or `_agent/` | sent, but the extension did not start for or watch them | no | no | yes |
| Grok `.grok/` Markdown, JSON and TOML | yes | yes | yes | Markdown and JSON only |
| Grok `/etc/grok/` config files, `.grok-plugin/marketplace.json` | yes | no | no | JSON only |
| Grok `/etc/grok/` personas, roles (`.toml`) and workflows (`.js`) | no | no | no | no |
| Any other `settings.json` (`Hooks` in agnix-core) | yes when its language mode is JSON | no, by design | no, by design | yes |
| Markdown typed by `[files]` globs in `.agnix.toml` | yes | no | no | yes |

What changed:

- **JetBrains** (`editors/jetbrains`). `AgnixFileTypes.isAgnixFilePath` now matches the VS Code extension's `AGNIX_FILE_PATTERNS` list instead of five name sets, for the file names `plugin.xml` maps to the server. The mappings stay `*.md`, `*.mdc`, `*.json` and `*.toml`, as released, plus names that say agent file by themselves: `REVIEW_RULES.yaml`, `openai.yaml`, `copilot-setup-steps.yml` (`.yaml`), `opencode.jsonc`, `*.kiro.hook`, the ignore files, `kiroignore`, `.clinerules` and `.windsurfrules`; every mapping goes through `AgnixDocumentMatcher`. That closes `REVIEW.md`, `REVIEW_RULES.yaml` and every Markdown, JSON and TOML row of the JetBrains column. The unit tests check a sample path for every detected file type, on either side of the "sent" line, paths that must stay out, and that `plugin.xml` and `AgnixFileTypes` list the same file names.
- **Neovim** (`editors/neovim`). `util.is_agnix_file` matches the same pattern list. The plugin already attached on `BufReadPost` for any filetype, so no autocommand changed. Every "no" in the Neovim column is closed except the rows under "Left open".
- **VS Code** (`editors/vscode`). The pattern list was complete for the three files of 0.64.0. Two patterns now include the Antigravity folder names `_agents` and `_agent`, and the Grok personas, roles and workflow patterns include `/etc/grok/`; the activation events in `package.json` follow.
- **Zed** (`editors/zed`). No code change; the README now says which files Zed sends.
- Common names stay narrow in all of them: `settings.json` only in a tool's directory, `hooks.json`, `config.toml` or `requirements.toml` only where the tool reads them. In JetBrains and Neovim `*.instructions.md` now matches only under `.github/instructions/`, where agnix-core detects it; elsewhere the server skipped the file already.

### Why the JetBrains plugin maps no `*.yaml`, `*.js`, `*.ts` or `*.txt`

The first version of this change mapped every `.yaml`, `.yml`, `.js`, `.mjs`, `.cjs`, `.ts`, `.mts`, `.cts`, `.txt`, `.rules`, `.jsonc` and `.json5` file name to the server and left the path decision to `AgnixDocumentMatcher`. That covered Grok Build workflows and the other path-detected files, and it was withdrawn after reading LSP4IJ 0.14.0 and a check in a real IDE.

What LSP4IJ 0.14.0 does with a file whose name has a mapping and whose document matcher returns false:

- The server is not started for it and gets no `didOpen`. `LanguageServiceAccessor.getMatchedLanguageServerDefinitions` adds a server definition only when "`if (match(file, project, mapping))`" holds (or the asynchronous `matchAsync` resolves to true), and `getMatchedLanguageServersWrappers` returns an empty list on "`// There are no mapping for the given file`".
- The file still counts as supported by a language server. `LanguageServersRegistry.isFileSupported` reads "`if (fileAssociations.stream().anyMatch(mapping -> mapping.match(language, fileType, filename)))`" and then "`return true;`" for a local file: language, file type and file name only, with no call to the document matcher.
- `isFileSupported` gates LSP4IJ features on the file. `LanguageServerSuggestionEditorNotificationProvider`: "`// File is already supported by an existing language server, don't show the LSP4IJ editor notification`", so LSP4IJ's "Install TypeScript Language Server" banner disappears. `LSPSemanticTokensFileViewProviderFactory`, registered for the `TEXT` and `textmate` languages: "`// Only create a semantic tokens-based view provider for files supported by a configured language server`", so plain text and TextMate files (JavaScript and TypeScript in IntelliJ Community, PyCharm Community and other IDEs without those languages) get LSP4IJ's view provider instead of the platform's. `LSPIJEditorUtils.isSupportedTextMateFile` is "`isTextMateFile(file) && LanguageServersRegistry.getInstance().isFileSupported(file)`", the gate of LSP4IJ's typed, Enter and Backspace handlers for those files; they then ask the matched servers, of which there are none.

Real-IDE check, IntelliJ IDEA Community 2023.3 (IC-233.11799.241, the plugin's platform) under Xvfb on Linux, LSP4IJ 0.14.0, agnix-lsp 0.64.1 from the GitHub release behind a wrapper that records its standard input and output. Three plugin builds in the same fresh profile: the released 0.64.1 from JetBrains Marketplace, the first version of this change, and the narrowed one. Two projects: ordinary files only (`src/app.ts`, `src/util.js`, `config/app.yaml`, `notes.txt`, `README.md`, `package.json`), and the same plus `REVIEW_RULES.yaml` next to `.kiro/`, `.grok/workflows/build.js`, `SKILL.md` and `.claude/settings.json`, each with a deliberate mistake.

| Observation | Released 0.64.1 | First version (`*.yaml`, `*.js`, `*.ts`, `*.txt` mapped) | Narrowed |
|---|---|---|---|
| Server started in the project with ordinary files only | no | no | no |
| `didOpen` received by the server, second project | `SKILL.md`, `.claude/settings.json` | `REVIEW_RULES.yaml`, `.grok/workflows/build.js`, `SKILL.md`, `.claude/settings.json` | `REVIEW_RULES.yaml`, `SKILL.md`, `.claude/settings.json` |
| `didOpen` for `app.ts`, `util.js`, `app.yaml`, `notes.txt`, `README.md`, `package.json` | none | none | none |
| LSP4IJ banner "... files are supported by language servers (LSP4IJ)" with "Install TypeScript Language Server" on `app.ts` and `util.js`, and with "Install Camel Language Server" on `app.yaml` | shown | gone | shown |
| Editor area of the ordinary files against the released plugin, pixel by pixel | - | differs on `app.ts`, `util.js`, `app.yaml` (the banner) | identical apart from the caret |
| YAML duplicate-key errors, anchor navigation (Ctrl+B), spell checking in `notes.txt`, typing quotes and brackets in `app.ts`, Markdown preview | work | work | work |

So the extension-wide mappings did not send ordinary files to the server and did not start it, but they changed what LSP4IJ shows on every TypeScript, JavaScript and YAML file, and by the source they also swap the view provider of every `.txt`, `.js` and `.ts` file in IDEs where those are plain text or TextMate. This plugin broke Markdown preview for everybody once (#1700) by taking files off their native handling, so the mappings were narrowed to names that are agent files by themselves.

Left open:

- **JetBrains, agent files whose names cannot be mapped narrowly.** The table says what stays uncovered and why.

  | Files | FileType | Why not mapped |
  |---|---|---|
  | `.grok/workflows/*.js` | GrokWorkflow (GRK-WF-001 to GRK-WF-004) | Any file name with `.js`; needs `*.js` |
  | `.opencode/tools/`, `.opencode/plugins/` modules | OpenCodeTool, OpenCodePlugin | Any name with `.ts`, `.js`, `.mts`, `.mjs`, `.cts`, `.cjs` |
  | `.codex/rules/*.rules` | CodexRules | Any name with `.rules` |
  | `.codex/config.yaml` (`.yml`) | CodexConfig | `config.yaml` is a common name; `config.toml` and `config.json` are sent |
  | `permissions.yaml` in `.kiro/settings/` and workspace roots | KiroPermissions | A common name; `permissions.json` is sent |
  | `.kiro/workflows/*.workflow.yaml` (`.yml`) | KiroWorkflow | Not a Kiro-only suffix; `*.workflow.json` is sent |
  | Misnamed Kiro files in `.yaml`, `.yml`, `.jsonc`, `.json5` | KiroNotLoaded (KIRO-026) | Any name with those extensions |
  | `.amp/settings.jsonc` | AmpSettings | A common name; `settings.json` is sent |
  | `.clinerules/**/*.txt`, Cline hook scripts | ClineRulesFolder | Any `.txt` name; hook scripts have any extension or none |

  Covering them needs LSP4IJ to ask the document matcher before it treats a file as supported, or a path-aware mapping; neither exists in 0.14.0. An exact-name mapping for `permissions.yaml`, `config.yaml` or `settings.jsonc` is possible and would hide the LSP4IJ banner on every file of that name; it was left out and is the owner's call.
- **Zed, every file that is not Markdown or JSON** (`REVIEW_RULES.yaml`, Grok workflows, TOML, JSONC, `.rules`, ignore files). A Zed extension attaches a language server by language, with no path filter, so sending them means attaching agnix-lsp to every YAML, TOML, JavaScript and TypeScript buffer. That is the opposite of keeping the matcher narrow, so it is a decision for the owner, not a matcher change.
- **JetBrains and Neovim, Gemini CLI extension `commands/` and `policies/` outside `.gemini/extensions/`, and a Pi package's `package.json`.** agnix-core decides these from a sibling `gemini-extension.json` or from the file's content. A path matcher would have to send every `commands/**/*.toml` and every `package.json`; a lookup on disk in the matcher is a different kind of change.
- **JetBrains and Neovim, Markdown typed by `[files]` globs in `.agnix.toml`** (`include_as_memory`, `include_as_generic`), and any `settings.json` outside a tool directory. Both need every Markdown or JSON file sent, which these two integrations avoid by design.
- **Locations moved by an environment variable** (`GROK_HOME`, `PI_CODING_AGENT_DIR`) are matched by no integration's path patterns; Markdown and JSON files there still reach the server in VS Code and Zed.
- **The released plugin's `*.md`, `*.json` and `*.toml` mappings** have the same LSP4IJ side effect on ordinary files of those types. They are as released and were not changed here.

Verification, on Linux on the pushed branch: `./gradlew test verifyPluginProjectConfiguration verifyPlugin` in `editors/jetbrains` with JDK 17 (the release workflow's command; the plugin verifier ran against ten IDE builds from 2023.3 to 2026.3); `npm ci`, `npm run lint`, `npm run compile -- --production`, `npm run test:unit` and `xvfb-run -a npm test` in `editors/vscode`; `nvim --headless -u tests/minimal_init.lua -c "lua run_tests()"` in `editors/neovim`; and the real-IDE check above for the JetBrains plugin. No workflow runs the editor tests on a pull request: the JetBrains command is in `release.yml`, and the VS Code job there compiles and packages only. The real-IDE check used IntelliJ IDEA Community only; WebStorm and IntelliJ IDEA Ultimate, where JavaScript and TypeScript have their own language support, were not run.
