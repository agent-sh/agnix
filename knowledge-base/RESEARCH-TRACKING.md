# Research Tracking

> Master document for tracking AI tool ecosystem changes, research updates, and community feedback.

**Last Updated**: 2026-12-09
**Review Cadence**: Monthly (1st week of each month)
**Related**: [MONTHLY-REVIEW.md](./MONTHLY-REVIEW.md) | [VALIDATION-RULES.md](./VALIDATION-RULES.md) | [INDEX.md](./INDEX.md)

---

## Tool Inventory

Tiers describe maintenance priority, separately from implemented validation coverage. The roster and release sources are recorded in [tool-release-baselines.json](../.github/tool-release-baselines.json). Definitions live in [CONTRIBUTING.md](../CONTRIBUTING.md#tool-tier-system).

Eleven tools on the active roster have validators. Muse Code and Kimi Code have assigned priorities but no tool-specific validators yet. Pi, Antigravity CLI and Grok Code contracts are documented in [NATIVE-TOOL-CONTRACTS.md](NATIVE-TOOL-CONTRACTS.md). Generic Markdown, Agent Skills or MCP rules can apply to recognized shared files; this is not full client support.

### S Tier (test always)

| Tool | Config Format | Documentation URL | Monitoring | Frequency | Last Reviewed | Rule Prefix |
|------|---------------|-------------------|------------|-----------|---------------|-------------|
| Claude Code | `CLAUDE.md`, `AGENTS.md` (fallback or combined project instructions in 2.1.277+), `.claude/settings.json`, `.claude/settings.local.json`, `.claude/managed-settings.json`, `.claude/agents/*.md`, `.claude/skills/*/SKILL.md`, `.claude/hooks configuration`, `.mcp.json`, `.claude-plugin/plugin.json`, `.claude/rules/**/*.md`, `.claude/output-styles/*.md`, `.claude/commands/**/*.md`, `.claude-plugin/marketplace.json`, `REVIEW.md` (root and subdirectories, read by the managed Code Review service) | https://code.claude.com/docs/en | Automated (spec-drift.yml + tool-release-watch.yml) | Weekly | 2026-12-09 (v2.1.340, covers v2.1.338 and v2.1.339) | AGM, XP, CC-SK, CC-HK, CC-MEM, CC-AG, CC-PL, CC-MP, CC-SET, CC-OS, CC-MCP, CC-RV, MCP |
| Codex CLI | `AGENTS.md`, `AGENTS.override.md`, `.codex/config.toml` (also `.codex/config.json`/`.yaml`/`.yml`, including `[mcp_servers.*]` and inline `[hooks]` blocks), `.codex/hooks.json`, `.codex/agents/*.toml`, `.codex/rules/*.rules`, `~/.codex/prompts/*.md`, `.mcp.json`, `codex/requirements.toml` (managed environments), `.codex/skills/*/SKILL.md`, `.agents/skills/*/SKILL.md` and `agents/openai.yaml`, `.codex-plugin/plugin.json`, plugin `hooks/hooks.json`, Agent Plugins root `plugin.json` | https://learn.chatgpt.com/docs | Automated (spec-drift.yml + tool-release-watch.yml) | Weekly | 2026-12-05 (rust-v0.174.0) | AGM, XP, MCP, CDX, CDX-AG, CDX-APP, CDX-CFG, CDX-DEP, CDX-HK, CDX-PL, CDX-REQ, CDX-RL, CDX-SUB, CX-SK |

### A Tier (test on major changes)

| Tool | Config Format | Documentation URL | Monitoring | Frequency | Last Reviewed | Rule Prefix |
|------|---------------|-------------------|------------|-----------|---------------|-------------|
| Kiro CLI | `.kiro/steering/*.md`, `.kiro/agents/**/*.{json,md}`, `.kiro/hooks/*.kiro.hook`, `.kiro/hooks/*.json` (V3 standalone since 2.8.0; `~/.kiro/hooks` since 2.13.0), `.kiro/settings/mcp.json`, `.kiro/settings/cli.json`, `.kiro/settings/permissions.{yaml,json}`, `~/.kiro/workspace-roots/<hash>/permissions.{yaml,json}`, `POWER.md` and power `plugin.json` / `mcp.json` / `steering/*.md`, `.kiro/skills/*/SKILL.md`, `.amazonq/cli-agents/*.json` (CLI 2.x fallback), `.kiro/workflows/*.workflow.{json,yaml,yml}` (V3), `.kiroignore`, `AGENTS.md` (nested, loaded as steering since 2.18.0), `REVIEW.md` and `REVIEW_RULES.yaml` (Kiro Reviewer preview) | https://kiro.dev/changelog/cli/ | Automated (tool-release-watch.yml via CLI release badges and canonical patch links) | Weekly | 2026-12-09 (3.10.0, covers 3.8.2 and 3.9.0) | AGM, KIRO, KR-AG, KR-HK, KR-MCP, KR-PW, KR-SK, KR-SET, KR-PM, KR-WF, KR-IGN, KR-RV |
| OpenCode | `AGENTS.md`, `CLAUDE.md` (fallback where no `AGENTS.md` exists: OpenCode 1, and OpenCode 2 from 2.3.1), `opencode.json`, `opencode.jsonc`, `.opencode/opencode.json(c)`, `.opencode/agents/**.md`, `.opencode/commands/**.md`, `.opencode/tools/*.ts`, `.opencode/plugins/*.ts`, `.mcp.json`, `.opencode/skills/*/SKILL.md` (OpenCode 1 `opencode-ai` and OpenCode 2 `@opencode/cli`) | https://opencode.ai/docs/ and https://opencode.ai/v2/docs/ | Automated (spec-drift.yml + tool-release-watch.yml) | Weekly | 2026-12-09 (V1 v1.19.6, V2 v2.4.6) | AGM, XP, MCP, OC, OC-AG, OC-AGM, OC-CFG, OC-CMD, OC-DEP, OC-LSP, OC-PM, OC-POL, OC-TOOL, OC-TUI, OC-SK |
| Pi | Global `~/.pi/agent/` or `$PI_CODING_AGENT_DIR`, project `.pi/`: settings, models, keybindings, MCP, packages, prompts, themes and skills | https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/configuration.md | Automated releases and schema drift | Weekly | 2026-12-05 (v1.8.0) | PI, AS, MCP |

### B Tier (test on significant changes)

| Tool | Config Format | Documentation URL | Monitoring | Frequency | Last Reviewed | Rule Prefix |
|------|---------------|-------------------|------------|-----------|---------------|-------------|
| Antigravity CLI | `~/.gemini/antigravity-cli/settings.json`, keybindings; `.agents/` and `~/.gemini/config/` MCP, hooks, rules and agents; plugin manifests and skills | https://antigravity.google/docs/getting-started?tab=cli | Automated installer manifest and schema/doc drift | Weekly | 2026-12-09 (1.5.26) | AGY, AS, MCP |
| Grok Code | `.grok/` and `$GROK_HOME`: config, sandbox, requirements, roles, personas, agents, hooks, plugins, workflows, skills and MCP | https://docs.grok.com/build/cli/reference | Automated Grok Build changelog RSS (grok.com) and reference drift | Weekly | 2026-12-09 (2.0.13) | GRK, AS, MCP |

### C Tier (community-reported maintenance)

| Tool | Config Format | Documentation URL | Monitoring | Frequency | Last Reviewed | Rule Prefix |
|------|---------------|-------------------|------------|-----------|---------------|-------------|
| Muse Code | ~/.config/muse/settings.json and project AGENTS.md (planned) | https://dev.meta.ai/docs/muse-code/configuration | Manual changelog review: https://dev.meta.ai/docs/muse-code/changelog; validator pending | Per tier | Not yet reviewed for validation | None |
| Kimi Code | Current Kimi Code CLI configuration, skills, hooks, subagents and MCP (planned) | https://moonshotai.github.io/kimi-code/ | Automated releases via MoonshotAI/kimi-code; validator pending | Per tier | 2026-12-09 (2.9.1; no validator yet) | None |

### D Tier (nice-to-have maintenance)

Existing validators and release tracking remain. Specification drift is checked monthly or on explicit dispatch; fixes follow reported needs.

| Tool | Config Format | Documentation URL | Monitoring | Frequency | Last Reviewed | Rule Prefix |
|------|---------------|-------------------|------------|-----------|---------------|-------------|
| GitHub Copilot | `.github/copilot-instructions.md`, `.github/instructions/*.instructions.md`, `.github/agents/*.agent.md`, `.github/prompts/*.prompt.md`, `.github/hooks/hooks.json`, `.github/workflows/copilot-setup-steps.yml`, `.github/skills/*/SKILL.md` | https://docs.github.com/en/copilot/customizing-copilot | Automated (monthly spec-drift.yml + tool-release-watch.yml via stable microsoft/vscode releases) | Monthly | 2026-12-05 (VS Code 1.149.0, where the release baseline restarts; its release notes change no validated Copilot file. Releases between v0.43.0 and 1.149.0 were not reviewed one by one) | COP, CP-SK |
| Cline | `.clinerules` (file or dir), `.cline/rules/**/*.md`, `.clinerules/workflows/*.md`, `.clinerules/hooks/*`, `.clinerules/skills/*/SKILL.md`, `.cline/skills/*/SKILL.md` | https://docs.cline.bot/customization/cline-rules | Automated (monthly spec-drift.yml + tool-release-watch.yml) | Monthly | 2026-12-05 (v4.1.28, still the latest) | CLN, CL-SK |
| Cursor | `.cursor/rules/**/*.mdc`, `.cursorrules` (legacy), `.cursor/hooks.json`, `.cursor/agents/**/*.md` (Cursor also reads `.claude/agents/**/*.md`, `.codex/agents/**/*.md`, and corresponding user-level agent directories for compatibility), `.cursor/environment.json`, `.cursor/mcp.json`, `.cursor/skills/*/SKILL.md`, `.cursor/cli.json` and `~/.cursor/cli-config.json`, `.cursor/permissions.json`, `.cursor-plugin/plugin.json` and `.cursor-plugin/marketplace.json`, `.cursorignore` | https://cursor.com/docs/rules | Automated (monthly spec-drift.yml + tool-release-watch.yml via api2.cursor.sh stable update endpoint) | Monthly | 2026-12-09 (3.33.34) | CUR, MCP, CR-SK |
| Gemini CLI | `GEMINI.md`, `.gemini/settings.json`, `.geminiignore`, `gemini-extension.json`, `.gemini/agents/*.md`, `.gemini/skills/*/SKILL.md`, `.agents/skills/*/SKILL.md` | https://github.com/google-gemini/gemini-cli | Automated (tool-release-watch.yml) | As reported | 2026-12-09 (v0.73.0) | GM, GM-AG, AS |

Gemini CLI is retained as legacy maintenance. Google moved free, Pro and Ultra users to Antigravity CLI on June 18, 2026, while enterprise, Google Cloud and paid API-key access remain supported. See [Google's transition announcement](https://github.com/google-gemini/gemini-cli/discussions/27274). Antigravity configuration must be researched independently.

### Dropped from active support

Continue, Aider, Amazon Q, Tabnine, Codeium, Devin, Windsurf and Amp were removed from the support roster on 2026-10-29 by owner decision. They receive no active release or specification monitoring. Existing Amp and Windsurf/Devin validators remain available as legacy compatibility; their old release records are archived under retired_tools and are never polled. Kiro's legacy .amazonq paths remain part of Kiro compatibility, not standalone Amazon Q support.

Roo Code remains dropped: discontinued 2026-05-15; its validators, file types and release tracking were removed in 0.59.0.

### Pi compatibility recognition

Pi also recognizes extension-provided subagent files to avoid applying Claude-only metadata rules. Extension executable behavior is outside static linting.

---

## Documentation Sources

Authoritative sources monitored for changes that may affect validation rules.

### Specifications (Primary)

| Source | URL | Watch Method | Rules Affected |
|--------|-----|-------------|----------------|
| Agent Skills Spec | https://agentskills.io/specification | spec-drift.yml (weekly) + tool-release-watch.yml (commit-path on agentskills/agentskills `docs/specification.mdx`) | AS-001 through AS-019 |
| MCP Spec | https://modelcontextprotocol.io/specification/2026-07-28 | spec-drift.yml (weekly; overview, schema, tools, resources, prompts, transports, security, versioning) | MCP-001 through MCP-024 |
| MCP GitHub Repo | https://github.com/modelcontextprotocol/modelcontextprotocol | mcp-release-watch.yml | MCP-001 through MCP-024 |

### Vendor Documentation (Secondary)

| Source | URL | Watch Method | Rules Affected |
|--------|-----|-------------|----------------|
| Claude Code - Memory and AGENTS.md | https://code.claude.com/docs/en/memory | spec-drift.yml (weekly) | AGM-001 through AGM-005, XP-001 through XP-008, CC-MEM-001 through CC-MEM-010 |
| Claude Code - Hooks | https://code.claude.com/docs/en/hooks | spec-drift.yml (weekly) | CC-HK-001 through CC-HK-028 |
| Claude Code - Skills | https://code.claude.com/docs/en/skills | spec-drift.yml (weekly) | CC-SK-001 through CC-SK-022 |
| Claude Code - Plugins | https://code.claude.com/docs/en/plugins-reference | spec-drift.yml (weekly) | CC-PL-001 through CC-PL-015 |
| Claude Code - Sub-agents | https://code.claude.com/docs/en/sub-agents | spec-drift.yml (weekly) | CC-AG-001 through CC-AG-020 |
| Claude Code - Best practices | https://code.claude.com/docs/en/best-practices | spec-drift.yml (weekly) | CC-MEM-010, CC-MEM-017, CC-MEM-021, PE-002, PE-005 |
| Codex CLI - AGENTS.md | https://learn.chatgpt.com/docs/agent-configuration/agents-md | spec-drift.yml (weekly) | AGM-001 through AGM-005, XP-001 through XP-006 |
| OpenCode - Rules | https://opencode.ai/docs/rules/ | spec-drift.yml (weekly) | XP-001 through XP-006 |
| Cursor - Rules | https://cursor.com/docs/rules | spec-drift.yml (monthly) | CUR-001 through CUR-009, CUR-020 |
| Cursor - Hooks | https://cursor.com/docs/hooks | spec-drift.yml (monthly) | CUR-010 through CUR-013, CUR-017 through CUR-019 |
| Cursor - Subagents | https://cursor.com/docs/subagents | spec-drift.yml (monthly) | CUR-014, CUR-015 |
| Cursor - Environment | https://cursor.com/docs/cloud-agent/setup | spec-drift.yml (monthly) | CUR-016 |
| Cursor - Environment Schema | https://cursor.com/schemas/environment.schema.json | spec-drift.yml (monthly) | CUR-016 |
| Cursor - MCP | https://cursor.com/docs/mcp | spec-drift.yml (monthly) | MCP-009 through MCP-012, MCP-017 through MCP-024 |
| GitHub Copilot | https://docs.github.com/en/copilot/customizing-copilot | spec-drift.yml (monthly) | COP-001 through COP-027, CP-SK-001 |
| Cline - Rules | https://docs.cline.bot/features/cline-rules/overview | spec-drift.yml (monthly) | -- |

### Community Sources

| Source | URL | What to Watch |
|--------|-----|---------------|
| agentsys | https://github.com/anthropics/agentsys | Pattern updates, new enhance plugins |
| MCP Servers Registry | https://github.com/modelcontextprotocol/servers | New server patterns, security advisories |
| Stack Overflow AI Survey | https://survey.stackoverflow.co/2025/ai | Developer pain points, tool adoption trends |

---

## Academic Research

Research papers that inform validation rules, particularly prompt engineering and instruction-following rules.

| Paper | Authors | Year | Key Finding | Rules Informed |
|-------|---------|------|-------------|----------------|
| Lost in the Middle: How Language Models Use Long Contexts | Liu et al. | 2023 | Critical content in the middle of long contexts loses recall; position at start or end for best results | PE-001 |
| Anthropic Long Context Research | Anthropic | 2023 | Single prompt change ("here is the most relevant sentence") improved retrieval accuracy from 27% to 98% | PE-001 |
| Positive Framing Studies | Multiple | 2023-2024 | "Do X" instructions outperform "Don't do Y" with measurable improvement in compliance rates | PE-006 |
| Constraint Strength Research | Instruction-following researchers | 2024 | MUST > imperatives > should > try to; weak language reduces compliance by significant margins | CC-MEM-007, PE-005 |
| Instruction-Following Reliability in LLMs | Multiple | 2024 | LLMs more reliably follow explicit, structured constraints than implicit or conversational ones | PE-005, PE-004 |
| Chain-of-Thought Prompting | Wei et al. | 2022 | CoT improves reasoning on complex tasks but adds overhead on simple tasks | PE-002 |

### Research Watch Areas

- Prompt injection defense mechanisms (currently unsolved, noted in MCP security)
- Multi-agent coordination patterns
- Config format convergence across tools
- Empirical studies on instruction-following in coding contexts

---

## Emerging Tools Watchlist

### 2026-10-04 spec sentinel reconciliation

Reviewed the current Claude hooks, skills, subagents, memory, plugin reference,
and MCP 2026-07-28 versioning sources for issue #1615. Existing-rule compatibility
fixes preserve DirectoryAdded filters, current lifecycle matcher forms and values,
event-specific timeout advice, documented agent settings/tools, and free-form
Claude skill metadata. Plugin versions are opaque runtime strings, so semver is
advisory. MCP initialize version checks accept modern and legacy revision strings;
modern per-request version metadata is not yet validated. Capability checks remain
advisory for the open extension set. Memory import paths and four-hop depth remain aligned.

Tracked gaps, not new rules in this maintenance patch: modern MCP per-request
version metadata, HTTP event restrictions, first-line agent delimiters and leading-dash
names, full multi-scope skill preload resolution, plugin reserved-name/directory
listing checks, and newer optional plugin components. These need deliberately
scoped validation rather than inferring requirements from content hash changes.

New developments that may require future rule additions or tool tier changes.

### Agent Protocol Standardization

- **Status**: Active development across multiple vendors
- **Watch**: Whether a universal agent config format emerges
- **Impact**: Could simplify cross-platform rules (XP-*) or require new universal rules
- **Sources**: Vendor announcements, community discussions

### New MCP Patterns

- **Status**: MCP ecosystem rapidly expanding
- **Watch**: New transport types, authentication patterns, tool annotation schemas
- **Impact**: May require updates to MCP-001 through MCP-008, new rules for auth/transport
- **Sources**: https://modelcontextprotocol.io, mcp-release-watch.yml workflow

### AGENTS.md Ecosystem

- **Status**: Adopted by Codex CLI, OpenCode; recognized by Claude Code
- **Watch**: Additional tools adopting AGENTS.md, format extensions
- **Impact**: AGM rules may need updates; XP rules may need to cover more tools
- **Sources**: https://learn.chatgpt.com/docs/agent-configuration/agents-md

### Sub-agent Patterns

- **Status**: Claude Code sub-agents gaining adoption
- **Watch**: How other tools implement sub-agent delegation
- **Impact**: CC-AG rules may need cross-platform equivalents
- **Sources**: https://code.claude.com/docs/en/sub-agents

---

## MCP Ecosystem Tracking

The Model Context Protocol ecosystem is tracked separately due to its rapid evolution and cross-tool impact.

### Current MCP Coverage

- **Protocol version monitored**: 2026-07-28
- **Rules implemented**: MCP-001 through MCP-024; Claude Code's own MCP rules are CC-MCP-001 through CC-MCP-005
- **Automated monitoring**: mcp-release-watch.yml plus spec-drift.yml for MCP-001 through MCP-024; Claude Code release tracking covers CC-MCP-001 through CC-MCP-005
- **Baseline hash**: See `.github/spec-baselines.json` for current hash

### MCP Areas to Watch

| Area | Current Status | Potential Rule Impact |
|------|---------------|---------------------|
| Authentication patterns | No standard yet | New MCP-009+ rules for auth validation |
| Remote transport (SSE/WebSocket) | Supported in spec | Transport-specific validation rules |
| Tool annotations | annotations field in spec | MCP-006 may need expansion |
| Resource subscriptions | In spec, limited adoption | New rules for subscription patterns |
| Sampling/completions | Spec-defined, vendor-specific | Cross-vendor compatibility rules |

---

## Community Feedback Log

Tracking community input that influences rule development, tool support decisions, and validation improvements.

### Addressed Items

| Date | Source | Feedback | Action Taken | Issue/PR |
|------|--------|----------|-------------|----------|
| 2026-12-09 | Claude Code v2.1.339/v2.1.340, OpenCode 2 v2.4.6, Kiro CLI 3.8.2/3.9.0/3.10.0, Antigravity CLI 1.5.26, Grok Code 2.0.13, Kimi Code 2.9.1, Cursor 3.33.34 and Gemini CLI v0.73.0 | Live markers re-read during the review (which advanced Claude, Kiro and Gemini beyond the original issues); Claude tag/type-declaration diffs and 2.1.340 artifact strings; OpenCode tag tarball config/schema diffs; canonical Kiro release pages and settings reference; full Antigravity notes and published schema hashes; Grok and Cursor live pages; Gemini tagged settings/extension/policy/MCP diffs | OC-POL-001 accepts `experimental.server.pair` from 2.4.6 and requires resource `*`; KR-SET-005 recognizes `chat.mouseCapture` from 3.10.0 with version and type tests. Claude, Antigravity, Grok, Kimi, Cursor and Gemini are baseline-only for existing rules. New-surface proposals and the independent Antigravity settings-schema drift are recorded in the [review](reviews/2026-12-09-release-triage.md). | #1979, #1980, #1981, #1982, #1983, #1984, #1985, #1987 |
| 2026-12-06 | Spec drift #1963 (five Claude Code pages: hooks, memory, plugins reference, skills, sub-agents) | The five pages fetched under the sentinel recipe (all five current hashes reproduce the issue), diffed against Wayback captures (memory, skills and sub-agents captures equal the 2026-11-29 baselines; hooks and plugins have no matching capture), and every quote of the 73 listed rules searched in the live text; then the 63 rules that cite those pages without being listed, and the best-practices page with the five rules that cite it | CC-HK-025 accepts the Notification matcher `auth_storage_failure`; CC-HK-002 reports an `mcp_tool` hook on `Setup`, runs on skill and subagent frontmatter hooks and is renamed "Hook Type on Unsupported Event"; CC-SK-005 accepts any name a subagent can have; CC-MEM-017 no longer advises emphasis for one line; 25 rule texts and the messages of five rules follow the live wording; the hooks reference still has no `Interrupt` section; `verified_on` moved for 133 rules, five spec baseline hashes refreshed, the best-practices page added as a tracked source and 66 rules added to the sentinel's lists. Details in the [December 6 review](reviews/2026-12-06-release-triage.md). | #1963 |
| 2026-12-05 | Owner decisions on the open items of the [December 5 review](reviews/2026-12-05-release-triage.md) | Go ahead on the rule proposals, the Copilot release source, the Cursor CLI rules, the vendored Pi license and the Cursor BOM case | 22 rules added from the proposals that had precise vendor evidence (CC-RV-001 to 004, KR-RV-001 to 006, CC-PL-024, CC-PL-025, CC-SET-041, CDX-CFG-036, OC-AGM-004, PI-MCP-006, PI-MCP-007, GRK-WF-001 to 004, GRK-HK-004). The Copilot watcher follows stable microsoft/vscode releases. The Cursor CLI rules stay: cursor.com/install still distributes a Cursor CLI that reads the files. Cursor rule files are read after a UTF-8 BOM, as Cursor does. PI-LICENSE carries both upstream copyright notices. Details in the follow-up section of the review. | - |
| 2026-12-05 | Claude Code v2.1.335 to v2.1.337, Codex CLI 0.174.0, OpenCode 2 v2.4.4 and v2.4.5, Kiro CLI 3.8.1, Pi v1.8.0, Antigravity CLI 1.5.23 to 1.5.25, Kimi Code 2.9.0, Cursor 3.33.23, Gemini CLI v0.72.0, and Grok Build 1.0.93 to 2.0.9 (no watcher issue: the feed had moved) | Tagged releases read in full; tagged config schemas and loaders diffed for Codex, OpenCode, Pi and Gemini CLI; the Claude Code type declarations, binaries and live reference pages; the Antigravity changelog and published schemas; the Grok feed, installer script and bundled guide; every tracked baseline compared with its live marker | Validators follow the new surfaces (the Claude Code `Interrupt` hook event, Codex 0.174.0 keys and MCP hook limit, OpenCode policy actions, the Pi `protocol` field and schema ID, Antigravity `colorScheme: "adaptive"`, the Grok `cli.channel` names) and older drift the earlier reviews missed (CC-SET-034 lists and tool names, Codex requirements keys, OC-AGM-003 after OpenCode 2.3.1, the Antigravity `title` setting and Agent Plugins hooks). The Grok release feed is readable again. Kiro, Kimi Code, Cursor and Gemini CLI are baseline-only. Rule proposals and three owner decisions are listed in the [review](reviews/2026-12-05-release-triage.md). | #1930, #1931, #1933, #1934, #1935, #1936, #1952, #1953, #1954 |
| 2026-12-02 | Codex CLI 0.173.0, Kiro CLI 3.7.0 through 3.8.0, Antigravity CLI 1.5.21 and 1.5.22 | Tagged Codex hook loader and config schemas, official Kiro release notes and live release cards, Antigravity CLI changelog and local resource discovery | [Release triage](reviews/2026-12-02-release-triage.md) | #1923, #1924, #1925 |
| 2026-12-02 | Claude Code v2.1.333 and v2.1.334, Cursor 3.32.24 and 3.32.25, spec drift #1919 (five Cursor pages, Antigravity settings schema, Grok CLI reference) | Live release feeds (both issue markers lagged: the live latest were v2.1.334 and 3.32.25), the tagged v2.1.333 and v2.1.334 notes, the live hooks, plugins, tools and permissions pages, the seven drifted sources fetched under the sentinel recipe (all seven current hashes reproduce the issue), a constraint-level diff of the Antigravity settings schema against the vendored bundle, and Wayback copies of the pre-baseline Cursor pages | CC-PL-017 accepts the plugin.json `network` object (manifest reference, v2.1.328 or later), CC-MP-005 accepts it on marketplace entries (the 2.1.333 binary's `claude plugin validate` does) and `network` classifies a root `plugin.json` as Claude Code's (test `claude_code_021328_accepts_plugin_network_field`). The `session.load`, `session.state` and `ui.key` events are plugin-mod events absent from the hooks page, so `VALID_EVENTS` is unchanged; REVIEW.md is a new convention with no rule (proposal in the review). All thirty Cursor rules hold against the live text and the Grok CLI reference documents no config field; the Antigravity settings drift is annotation-only (`agentMode` default `""` to `"auto"`). Baselines advance to the live markers, all seven spec hashes refresh, and `verified_on` moves to 2026-12-02 for the thirty Cursor rules and CC-PL-017. [Review](reviews/2026-12-02-release-triage.md) | #1920, #1921, #1919 |
| 2026-11-30 | [OpenCode 2 v2.4.3](https://github.com/anomalyco/opencode/releases/tag/v2.4.3) | The root, agent and MCP config schemas match v2.4.2. The Markdown loader now reads `name`. The normalizer accepts four snake_case OAuth aliases on flat `mcp` entries. | Resolve Markdown agent IDs in diagnostics and `default_agent` lookup. Validate the effective OAuth fields for the pinned release. The new experimental flags and model metadata pass existing checks. [Agent loader](https://github.com/anomalyco/opencode/blob/v2.4.3/packages/core/src/config/plugin/agent.ts), [MCP normalization](https://github.com/anomalyco/opencode/blob/v2.4.3/packages/core/src/config/normalize.ts) | #1915 |
| 2026-11-29 | [Release and spec review](reviews/2026-11-29-release-triage.md) | Pi v1.7.0 removes `enableInstallTelemetry` and types `supportsReasoningReplay` and `cost.imageOutput`; Antigravity CLI 1.5.19 and 1.5.20 leave the published schemas unchanged. Eleven drifted sources (five Claude Code pages, six MCP pages) re-verified against the live text. | Pi schemas bundled at v1.7.0 with regression tests; baselines advanced; eleven spec baseline hashes refreshed after review. | #1909, #1912, #1911 |
| 2026-11-26 | [Release and spec follow-up](reviews/2026-11-26-release-triage.md) | Seven release markers advanced. Qualify Pi v1.6.1 notice settings and distinguish the tagged model constraints from unreleased schema drift. | See the review for each issue and its affected rules. | #1885, #1886, #1887, #1888, #1890, #1891, #1892, #1893, #1894, #1895 |
| 2026-11-25 | Tool releases (Claude Code v2.1.331/v2.1.332, Codex CLI rust-v0.172.0, Kiro CLI 3.6.0, OpenCode 2 v2.4.0/v2.4.1, Grok Code 1.0.90-1.0.92, Antigravity CLI 1.5.16/1.5.17, Cursor 3.32.4, Gemini CLI v0.71.1, Kimi Code 2.7.3) and spec drift #1890 | Release poll reported new=9 errors=0; each marker verified against its live source. Validator changes: `PreSkillShellCommand` (CC-HK-001/003/021), `optionalDependencies` (CC-PL-017/019, CC-MP-005), `SubagentStop` (KR-HK-012), `chat.notificationSound` (KR-SET-005), per-tool `approvals_reviewer` (CDX-CFG-024), two feature flags (CDX-CFG-011), `automations` (OC-004), root `clone` (CUR-016), the closed `sandbox.toml` shape from CLI 1.0.90 and typed `workspace_write` (GRK-SBX-002). Sentinel refresh for the sources reviewed in knowledge-base/reviews/2026-11-25-release-triage.md | #1885, #1886, #1887, #1888, #1890 |
| 2026-11-23 | Tool release (Antigravity CLI 1.5.15, issue #1881) | Monday full-sweep release poll reported new=1 errors=0; the 1.5.15 marker was verified against the live auto-updater manifest and the full 1.5.15 notes fetched fresh with `agy changelog` | Baseline-only advance to 1.5.15: no validated config surface changes (the `AGY_CLI_AUTO_COMPACT_OVERRIDE` syntax extension is an environment variable, not a file agnix reads; the Orchestrator thinking-Effort default change leaves saved `orchestrator` choices in settings.json untouched; the remainder is Remote Control UX, `agy acp` protocol fixes and rendering); published settings and plugin schemas are byte-identical to the vendored bundles, whose sources.json verified_on refresh to 2026-11-23. [Review](reviews/2026-11-23-release-triage.md) | #1881 |
| 2026-11-22 | Tool releases (Claude Code v2.1.330, Cursor 3.31.15, Kimi Code 2.7.2, Pi v1.6.0, Antigravity CLI 1.5.14, Cline v4.1.27, OpenCode 2 v2.3.2) and spec drift #1878 | Release poll reported new=7; each marker verified against its live source (npm dist-tags, `agy changelog`, tagged schema compares, api2.cursor.sh, GitHub releases); all twelve drifted spec hashes reproduced under the sentinel recipe | CC-AG-019 fix: `autoCompactWindow` loses the undocumented 1,000,000 ceiling (validator, rule text, locales, tests); CC-PL-004 requirement reworded to an agnix heuristic; Pi vendored constraints re-derived at v1.6.0 (four stale `deprecated` markers recovered) and Antigravity settings constraints re-derived (`title` removed, deprecations tracked); baselines advance for all seven tools, all twelve spec hashes refresh, mcp-spec-security entry re-pointed at the canonical tutorial URL; verified_on bumps for CC-AG-019/MCP-012/MCP-018/MCP-021/CC-PL-004. [Review](reviews/2026-11-22-release-triage.md) | #1873, #1874, #1875, #1876, #1878 |
| 2026-11-20 | PR #1862 review round 2 (revuto) | Three P2 items: the round-1 Grok/Kiro additions were not gated on the pinned CLI version, and the OpenCode 1 v1.19.5...v1.19.6 tagged schema-tree comparison was missing | GRK-SBX-001 `minimal` reserved only on grok-code pins >= 1.0.82 (boundary tests); GRK-MCP-001 `headers_helper` typed only on pins >= 1.0.88 (unknown-field treatment below; boundary tests); GRK-CFG-003 `keys.vim = "all"` left ungated with the reasoning recorded (an added enum member only widens the accepted set - no pinned-older false positive is possible); KR-MCP-007 `oauth.mode` skipped on Kiro pins below 3.5.0 (pre-3.5.0 V3 strips the unknown field; pinned-older test added, 3.5.0 boundary kept). OpenCode v1.19.5/v1.19.6 complete trees fetched live and `packages/schema/src` compared blob by blob: 64 files, byte-identical - the v1.19.6 advance is baseline-only. VALIDATION-RULES.md detection text updated for the three gated rules; rules.json unchanged (floors and verified_on already correct). [Review](reviews/2026-11-20-release-triage.md) | #1862 |
| 2026-11-20 | PR #1862 review findings (revuto + Bugbot) | Stale RESEARCH-TRACKING header; Grok contract pins left at 1.0.77 while the baseline says 1.0.89; Codex 0.170/0.171 advanced without schema reconciliation; Kiro 3.5.0 `auth.portalUrl`/`auth_portal_url`/MCP `oauth.mode` claims; Claude Code v2.1.328 `onFailure: "block"` for `mcp_tool` hooks | Header set to 2026-11-20. Grok pins advanced to 1.0.89 after an item-by-item triage of every x.ai changelog entry from 1.0.78 through 1.0.89: `keys.vim = "all"` (1.0.79), the `minimal` sandbox builtin (GRK-SBX-001) and MCP `headers_helper` (GRK-MCP-001, GRK-CFG-003) land in the contract; everything else in range is runtime/UI-only, and `workspace_write` stays open-typed pending a documented type. Codex tagged config.schema.json diffs 0.169→0.170→0.171 add nine `[features]` flags and `tui.status_line_provider` (CDX-CFG-011/CDX-CFG-006, TOML/JSON/YAML regression). Kiro 3.5.0 verified live: `auth.portalUrl` joins the KR-SET-005 known-settings list (string) and `oauth.mode` joins KR-MCP-007's typed `oauth.*` fields (string, V3-only); `auth_portal_url`/`AuthPortalUrl` and the `identityProvider` block are documented as no-rule-change surfaces. CC-HK-029 accepts `onFailure` on `mcp_tool` hooks (v2.1.328, version-gated below it). [Review](reviews/2026-11-20-release-triage.md) | #1862 |
| 2026-11-20 | Grok Code 1.0.88, Kimi Code 2.6.3, Antigravity CLI 1.5.12, Claude Code v2.1.328, Codex CLI rust-v0.170.0, Cursor 3.31.10, Gemini CLI v0.69.0, Kiro CLI 3.5.0, OpenCode 1 v1.19.6 | Each marker verified against its live source (npm registry, GitHub releases/tags, vendor update endpoints and changelogs); the issue claims lagged the live feeds for eight of nine tools | Baseline-only advance to the live markers: Claude Code v2.1.329, Codex rust-v0.171.0, Cursor 3.31.11, Gemini CLI v0.70.0, Kiro 3.5.0, Antigravity 1.5.13, Grok Code 1.0.89, Kimi Code 2.7.1, OpenCode 1 v1.19.6; RESEARCH-TRACKING markers and CHANGELOG updated; no rule change (no rule pins these versions); OpenCode 2 v2.3.2 left for its own watcher issue. [Review](reviews/2026-11-20-release-triage.md) | #1852, #1853, #1855, #1856, #1857, #1858, #1859, #1860, #1861 |
| 2026-11-18 | Claude Code v2.1.326/v2.1.327, Kiro CLI 3.4.0, Antigravity CLI 1.5.10/1.5.11, spec drift (opencode-rules, pi-models, antigravity-plugin, antigravity-settings) | Live kiro.dev changelog and hooks types doc (fetched fresh; CDN-served copies were stale), the v2.1.326 and v2.1.327 tagged Claude release notes, the live manifest reference, the four drifted sources re-fetched under the sentinel recipe (all four live hashes reproduce the issue values), a constraint-level diff of the live Antigravity and Pi schemas against the vendored copies, and the pi commit history (one description word since the baseline) | New KR-HK-032 (info: the PermissionRequest trigger needs Kiro CLI 3.4.0 in a V3 session; older CLI skips the hook) and KR-HK-033 (info: a PreToolUse STDOUT decision with updatedInput rewrites inputs only on 3.4.0+); CC-PL-010 drops to MEDIUM/warning and CC-PL-009's note records that v2.1.326 ignores malformed display fields instead of refusing the plugin; opencode-rules, pi-models and both Antigravity schema drifts are prose/annotation-level (constraint-identical, no rule change); baselines advance to the live markers (Claude Code v2.1.327, Kiro 3.4.0, Antigravity 1.5.11) and all four drifted spec hashes refresh. [Review](reviews/2026-11-18-release-triage.md) | #1848, #1849, #1850, #1851 |
| 2026-11-15 | Claude Code v2.1.325, Codex CLI rust-v0.169.0, Kiro CLI 3.3.0, OpenCode 2 v2.3.0, Antigravity CLI 1.5.9, Kimi Code 2.6.2, Cursor 3.30.14, spec drift (claude-code hooks/memory/plugins-reference/skills/sub-agents, antigravity settings/plugin) | Tagged Claude releases and live docs fetched with the sentinel recipe (all five hashes reproduce the issue values); tagged codex config.schema.json compare rust-v0.167.2...rust-v0.169.0; Kiro 3.3.0 changelog and settings reference; tagged opencode v2.3.0 provider.ts; Antigravity installer manifest plus a constraint-level schema diff; kimi release notes; cursor stable marker | New KR-SET-013 (compaction.autoCompactionThreshold 0-100, at most two decimals) and the 3.1.0 chat.enableSessionRecap key; CC-PL-021 drops subagentStatusLine (removed in v2.1.323), CC-PL-017 accepts plugin.json engines, CC-MP-002 un-reserves npm/pip/uv/cargo/github/gh (v2.1.323 fix); twelve Codex feature flags and three tui keys accepted (CDX-CFG-011/006); OpenCode settings.tls needs no rule (open provider settings record); Antigravity settings/plugin schema drift is annotation-only; baselines advance to the live markers, all drifted spec hashes refreshed. [Review](reviews/2026-11-15-release-triage.md) | #1827, #1828, #1829, #1830, #1842, #1844, #1845, #1846 |
| 2026-11-13 | Antigravity CLI 1.5.6-1.5.8, Codex CLI rust-v0.167.2 | Live installer manifest for Antigravity (reports 1.5.8; the changelog page stays a version marker only) with all four published Antigravity schemas/docs re-fetched under the sentinel recipe (settings, plugin, rules, discovery all byte-identical to the 2026-11-11 baselines); rust-v0.167.2 release notes quote the `incremental_tools_legacy_gcp` opt-out and the tagged config.schema.json diffs rust-v0.167.1...rust-v0.167.2 add only that flat-bool flag; the same tagged-schema comparison against the known-flag set exposed eight more `[features]` names the 0.167.0/0.167.1 triage missed (schema additions never named in release notes), and rust-v0.168.0 (published 2026-11-13) adds nine further flags while removing both `incremental_tools_legacy*` names | Register all nine 0.167.x flags in the CDX-CFG-011 known set (TOML/JSON/YAML regression) and advance the Codex baseline to rust-v0.167.2 only, leaving rust-v0.168.0 for its own watcher issue and full triage; Antigravity advances baseline-only to the live 1.5.8 marker with `last_checked` refreshed on its four spec sources. [Review](reviews/2026-11-13-release-triage.md) | #1825, #1826 |
| 2026-11-11 | Antigravity CLI 1.5.4/1.5.5, Grok Code 1.0.71-1.0.77, Pi v1.5.1/v1.5.2, Claude Code v2.1.320-v2.1.322, Codex CLI rust-v0.167.1, Gemini CLI v0.68.0, Kimi Code 2.5.3, Kiro CLI 3.2.0, OpenCode 2 v2.2.7, spec drift (pi-models, pi-settings, antigravity-discovery, antigravity-settings, opencode-rules fetch failure) | Tagged Pi v1.5.1/v1.5.2 sources and schemas (main carries the same schema bytes as v1.5.2); sentinel-normalized live hashes for all four drifted sources; Grok Build changelog RSS; installer manifest for Antigravity (changelog page is a version marker only); codex compare rust-v0.167.0...rust-v0.167.1; Kiro /changelog/cli/ 3.2.0 entry; workflow GLM triage for the no-issue tools | Re-vendor the Pi settings/models constraints from v1.5.2 (models gains requiresNonNullAssistantContent, requiresToolsWithToolHistory, promptCacheKeyMode and supportsMessageThreads; settings changes only the cacheWarming default to idle, already project-ignored by PI-CFG-003); Pi rule evidence repinned to v1.5.2. Antigravity settings schema drift is annotation-only (constraint byte-identical) and the discovery doc still matches AGY-RL-004 registry semantics; baseline-only. Grok 1.0.71-1.0.77 are runtime/UI changes; hooks stay open-world so the new failClosed flag validates, contract comment reconciled through 1.0.77. opencode-rules content moved byte-identical to services/site/src/docs/v1/content/rules.mdx; URL and hash repointed. Codex, Claude Code, Gemini CLI, Kimi Code, Kiro and OpenCode 2 advance baseline-only. [Review](reviews/2026-11-11-release-triage.md) | #1815, #1816, #1817, #1818 |
| 2026-11-09 | Cursor 3.29.15 (was 3.29.9) | Live stable update endpoint (returns 3.29.15, version marker only); changelog dated entries - voice chat with agents 2026-11-06 (the only one after the reviewed 2026-11-05 Build Live Apps), Agent SDK 2026-10-20, cloud-agent canvases/environments 2026-10-16, Origin app marketplace 2026-10-13 (the last three predate Build Live Apps and were visible but untriaged on 2026-11-06) | Baseline-only advance. All four entries are hosted product features or an out-of-repo npm SDK; none of the validated Cursor config surfaces is mentioned. The row's config-format cell is brought to parity with the baselines `config_surfaces` list. [Review](reviews/2026-11-09-release-triage.md) | #1811 |
| 2026-11-08 | Claude Code v2.1.319, Codex CLI rust-v0.167.0, Kiro CLI 3.1.0, OpenCode 2 v2.2.6, Antigravity CLI 1.5.3 (1.5.2 superseded), Gemini CLI v0.67.0 (no issue), spec drift (claude-code-hooks, claude-code-skills) | Tagged upstream release notes and the v2.2.6 opencode schema source (`packages/schema/src/mcp.ts`); canonical Kiro changelog; Antigravity changelog is a version marker only; live hooks.md/skills.md fetched with sentinel normalization and diffed against the hook/skill schemas | New KR-HK-031 (info: `PreCompact`/`PostCompact` compaction hooks need Kiro CLI 3.1.0; older CLI skips the hook) and OC-CFG-023 (error: `pool` in an `mcp.servers` entry must be a boolean, v2.2.6 connection sharing; the issue's auto-triage suggested MCP-034, but client-specific server-entry facts live in the OC-CFG family per the MCP family's client-neutral scope). Codex, Claude Code, Antigravity and Gemini releases change no validated config surface (baseline-only); the two Claude Code doc drifts are prose-level: schemas already cover all 33 hook events, matchers, `once`, skill frontmatter hooks and all 20 frontmatter fields. [Review](reviews/2026-11-08-release-triage.md) | #1800, #1801, #1806, #1807, #1808, #1809 |
| 2026-11-06 | Cursor 3.29.9, Kimi Code @moonshot-ai/kimi-code@2.5.0 to 2.5.2 | Live stable update endpoint (returns 3.29.9, version marker only) and the changelog's 2026-11-05 Build Live Apps entry; tagged MoonshotAI/kimi-code 2.5.0, 2.5.1 and 2.5.2 release notes | Baseline-only advance for both markers. Build Live Apps is a hosted-app product feature with no change to the validated Cursor config surfaces; the Kimi releases change runtime, web UI and server WebSocket behavior and add settings agnix has no rules for (tool-specific validation remains pending). [Review](reviews/2026-11-06-release-triage.md) | #1798, #1799 |
| 2026-11-04 | Claude Code v2.1.316-v2.1.318, Kiro CLI 2.37.0 to 3.0.0, Pi v1.5.0, Antigravity CLI 1.5.0, Cursor 3.28.7, spec drift (Pi schemas, Antigravity rules/settings, four Claude Code pages, Cursor subagents) | Tagged Pi v1.5.0 sources and schemas; canonical Kiro changelog and current settings/permissions/upgrade-agent pages; installer manifest, `agy changelog` and Customization discovery; Claude release notes and archived-vs-live doc diffs; sentinel-normalized hashes for every tracked source | Accept Pi `clientRegistration: "auto"` and Kiro `evaluate`/`acp.agentEngine`; Antigravity registry paths follow the documented bases; re-vendor Pi settings/models; fix the sentinel Accept header that blocked every Cursor source. [Review](reviews/2026-11-04-release-triage.md) | #1789, #1790, #1791, #1792, #1793, #1794 |
| 2026-11-02 | Antigravity 1.4.12, Kiro 2.35.2 to 2.36.0, OpenCode 2 v2.2.5, spec drift (hooks/skills/sub-agents plus two MCP pages) | Live installer manifest and `agy changelog`; canonical Kiro changelog; tagged OpenCode v2.2.5 schema; sentinel-normalized hashes of all five changed spec sources | Accept Kiro `app.warnOnElevatedPrivileges` (KR-SET-005) and the Kiro-written `approve-for-me` preset (KR-PM-006); accept OpenCode 2 percentage `compaction.buffer` (OC-CFG-009); no Claude Code or MCP rule-bearing change, refresh CC-SK-028 reworded quote and all five spec baseline hashes. [Evidence and digests](reviews/2026-11-02-release-triage.md) | #1778, #1779, #1784, #1785 |
| 2026-10-29 | Antigravity CLI 1.4.10 and OpenCode 2.2.1 | Official CLI changelog, published Antigravity schemas, complete OpenCode tag trees and changed schema/normalization files | Recognize V2-only `timezone`; existing validation accepts image generation and schedules. Antigravity changes are runtime-only and both published schemas are byte-identical. Advance baselines and fix its changelog link. [Evidence and scope](reviews/2026-10-29-antigravity-opencode-release-triage.md) | #1747, #1748 |
| 2026-10-29 | All supported tool release markers | Review all twelve markers and tagged Codex, OpenCode, Cline and Gemini schema/source deltas; Kiro/Amp/Devin current primary references. Correct Kiro patch and Devin version detection; source failures now fail the watcher | Accept four Codex feature keys and Kiro workflow launch choices; parse Gemini delimiter whitespace and resolve Gemini skills. [Evidence and limits](reviews/2026-10-29-all-tool-release-triage.md) | #1740 |
| 2026-10-28 | Claude Code v2.1.310-v2.1.311, OpenCode 2 v2.2.0, Cursor 3.27.22 and spec drift | Tagged release/schema review and 18 current primary specification bodies; four skill-report reproductions | Fix AS-015, AS-024, CC-SK-027 and CC-SK-028; current OpenCode additions already accepted. [Review and limits](reviews/2026-10-28-tool-spec-triage.md) | #1733, #1734, #1736, #1737, #1738 |
| 2026-10-23 | Codex CLI rust-v0.164.0 tagged schema (#1706) | Tagged config.schema.json diff vs rust-v0.163.0: `[tui] presets` (the /presets input slots), `PreModelRequest`/`PostModelRequest` hook events (observation-only: matchers not compiled, additionalContext not interpreted), MCP OAuth `client_secret`/`token_endpoint_auth_method`, plugin `auto_provision`/`release_id`/`remote_plugin_id`, and permissions.network mitm v2 keys (version/ports/schemes/placeholder) | Added `presets` to the `[tui]` allowlist and both model-request events to the Codex hook event list, with tagged-schema regressions; the OAuth, plugin and mitm keys live one level below the surfaces agnix key-checks. Baseline rust-v0.164.0 | #1706 |
| 2026-10-23 | Gemini CLI v0.65.0 (#1702) | Fixes plus `telemetry` OTLP custom headers, nested under the already-known `telemetry` object (GM-009 checks top-level keys only); no `.gemini/settings.json` top-level additions | Baseline-only advance to v0.65.0 | #1702 |
| 2026-10-23 | Claude Code v2.1.309, Cline v4.1.25, Cursor 3.27.12, Kiro CLI 2.33.1, OpenCode v1.19.4/v2.1.4, Amp self-hosted-orbs | Claude/VSCode/Slack fixes with no settings, hook or plugin schema change; Cline Cloud sessions and model-catalog refresh; Cursor publishes a version marker only; Kiro 2.33.0 workspace trust stores per-workspace `workspaceTrusted` state under ~/.kiro/workspace-roots (the permissions files agnix validates are unchanged) and 2.33.1 changes workflow start behavior; OpenCode 1 ships a Bun runtime security bump and v2.1.0...v2.1.4 adds `experimental.background_compaction` and `experimental.location_idle_timeout`, both accepted by the open experimental object; Amp adds the `amp orb provider` self-hosting command | Baseline-only advances for all seven markers; no new validation constraints | -- |
| 2026-10-22 | Claude Code v2.1.304 tagged CHANGELOG and five current Claude references | Release delta is runtime/mod APIs and skill-hook budgets; live hooks reference documents `plugin_notification`. Model aliases were already corrected in #1692 | Fix CC-HK-025 false positive, refresh five reviewed spec hashes, advance release marker. [Review and limits](reviews/2026-10-22-tool-spec-triage.md) | #1696, #1691 |
| 2026-10-22 | OpenCode v2.0.32/v2.1.0 tagged schema trees | Only config schema delta is optional boolean `experimental.todo`, already accepted | Compatibility regression and baseline v2.1.0; no new validation constraints | #1697 |
| 2026-10-22 | Cursor stable endpoint, public changelog and current config references | Endpoint now says 3.27.6, not the issue's 3.26.13; no patch-specific notes. Rules and environment schema unchanged | Hook compatibility test and live marker 3.27.6; no new validation constraints or binary-diff claim | #1698 |
| 2026-10-22 | Kiro CLI 2.32.0 changelog and workflow authoring reference | Powers/MCP access comes from the selected agent, not a new workflow-step field | Reject unsupported KR-WF-010 candidate, test bundled agent selections, baseline 2.32.0. Later 2.33.0 workspace trust remains outside this review | #1699 |
| 2026-10-18 | Cursor stable update endpoint (#1688) | Endpoint returned 3.25.9 (issue opened at 3.25.6). Notes payload empty. Changelog since 3.24.18 is cloud agents, canvases, Environments API, and the Origin marketplace | Baseline-only advance to the live version. No rules, hooks, or MCP schema change | #1688 |
| 2026-10-18 | Claude Code sub-agents reference (spec drift #1691) | Model field row is `sonnet`, `opus`, `haiku`, `fable`, a full model ID, or `inherit`. Alias bullet is those four names. The "same values as `--model`" sentence is gone from this field | CC-AG-003 no longer shares the skill alias list. Skills unchanged. Spec hashes not refreshed: live pages moved again after the sentinel | #1691 |
| 2026-10-17 | Roo Code shutdown (docs.roocode.com, RooCodeInc/Roo-Code archived) | "The Roo Code Extension was shut down on May 15th."; last release v3.54.0 | Dropped Roo Code: removed ROO-001 through ROO-006, the Roo file types and detection, and the release baseline; `rules.roo_code` is a deprecated no-op | -- |
| 2026-10-16 | Codex CLI rust-v0.163.0 tagged schema (#1673) | Root `include_environment_context_time`, `js_repl_node_module_dirs`, `js_repl_node_path` and 67 new `[features]` flags (instant_interrupt, recommended_plugins, ultrafast_mode, write_stdin_approval etc.); retired patched zsh flags get a migration notice upstream | Extended the two key allowlists and added a tagged-schema regression | #1673 |
| 2026-10-16 | Claude Code v2.1.299 (#1666) | `idleCompaction` boolean settings key documented (added 2.1.290, surfaced 2.1.299) with `CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS` env knob | Added CC-SET-033 boolean check; env vars are not settings keys so no rule | #1666 |
| 2026-10-16 | Spec drift #1665: cline-rules, cursor rules/subagents/environment (#1665) | Cline keeps `paths` as the only conditional; Cursor keeps .mdc + frontmatter, subagent fields and the environment.json schema unchanged in validated surface | Re-read all five sources; rule behavior accurate, refreshed five sentinel hashes only | #1665 |
| 2026-10-16 | Cline v4.1.24 (#1667) | Rule-file symlinks now load and `.claude/skills` discovery added; both runtime behaviors, no schema change | Baseline-only advance; no new validation constraints | #1667 |
| 2026-10-16 | Cursor 3.24.18 (#1668) | Stable update endpoint returned 3.24.18; version marker only (no notes payload) | Baseline-only advance | #1668 |
| 2026-10-16 | Gemini CLI v0.64.0 (#1669) | a2a-server V1->V2 settings migration is server-internal; no `.gemini/settings.json` key renames published | Baseline-only advance; GM-011 candidate rejected - no documented key map | #1669 |
| 2026-10-16 | Kiro CLI 2.30.0 + V3 rollout (#1664) | V3 becomes default at end of October; standalone `.kiro/hooks/*.json`, Markdown agent profiles, `excludedTools`/`includePowers`, capability permissions incl. `power`/`sandbox_network`, and unconverted V2 profiles are skipped by V3 | Added KR-HK-011/012/013 (standalone hooks), KR-AG-015 (unconverted V2 trust config), accepted V3 agent fields and capabilities | #1664 |
| 2026-01-15 | GitHub Issues | Skills invoke at 0% without explicit trigger phrases | Added AS-010 rule for missing trigger phrase detection; sourced from Vercel research | #14 |
| 2026-01-20 | agentsys patterns | Enhance plugins identified 70 production-tested config patterns | Created PATTERNS-CATALOG.md; patterns informed CC-SK-007, CC-HK-009, PE-005 rules | #28 |
| 2026-02-01 | February 2026 monthly review | Coverage gap: no rules for Aider, Continue, Roo Code, Kiro CLI | Documented in tool inventory; awaiting community contributions via issue templates | #191 |
| 2026-02-01 | README pain points | "Almost-right configs" and "skills don't auto-trigger" as top developer frustrations | Prioritized auto-fix for AS-004 (kebab-case), AS-010 (trigger phrase), CC-HK-001 (event name) | #45, #46 |
| 2026-09-16 | Cursor hooks, rules, and cloud-agent setup doc revisions (spec drift) | Hooks per-script options table now types `matcher` as `string` ("Regex that filters when the hook runs"), resolving the 2026-08-27 object-vs-string inconsistency, and marks `version` as required ("Must be a positive integer (use 1)"); the rules page dropped its `.cursorrules` section in favor of the help center migration guide; the published environment schema carries `egressAllowlist`, `egressMode`, `chromeExecutablePath`, `enable_testing`, `image`, and `build.dockerfileContents` | CUR-017 validates `matcher` as a string; CUR-010 requires a positive integer `version`; CUR-006 cites cursor.com/help/customization/rules; CUR-016 accepts and type-checks the six schema fields it previously rejected as unknown | #1531 |
| 2026-09-30 | Cursor subagents spec drift (#1588) | Current source expands usage, built-in/cloud subagents, and project/user compatibility locations (`.cursor`, `.claude`, `.codex`); the `.cursor/agents` frontmatter fields and types, model-parameter syntax, and body guidance remain covered by CUR-014/015 | Re-reviewed current official docs; rule behavior remains accurate, so updated only the source baseline and verification dates | #1588 |
| 2026-09-30 | Codex CLI rust-v0.159.2 release triage | Official release says it suppresses Windows console flashes when launching background and sandboxed commands; no config schema changes were identified. The tagged backport commit says the exact candidate lacked native Windows validation and called for a focused smoke test. | Updated the tool-release baseline only; no validator/rule change or Windows/runtime support claim | #1589 |
| 2026-02-01 | Tool tier decisions | Community adoption data used to assign S/A/B/C/D/E tiers | Tier assignments documented in CLAUDE.md; spec-drift frequency matches tier priority | #107 |
| 2026-10-04 | Six primary spec sources in #1615: Claude Code hooks, memory, plugins, skills, subagents; MCP 2026-07-28 versioning | Read all six current Markdown sources and compared their configuration contracts to validators. Previous vendor source bodies were not retained, so this review does not claim a line-by-line historical diff. Memory imports still allow relative/absolute paths and four hops. Skill model aliases already match code. MCP documents modern per-request metadata and legacy fallback; existing extension keys remain covered. | Refreshed six exact sentinel hashes; accepted DirectoryAdded filtering and new Notification/StopFailure matchers; scoped once to skill hooks; accepted agent experimental map and HTTPS MCP bundles; changed semver rejection to optional advice; corrected skill and MCP scope docs. Modern MCP metadata/fallback and plugin optional LSP fields remain outside these checks. | #1615 |

| 2026-10-07 | Claude Code 2.1.290-292, Codex 0.160.1, OpenCode 1.18.35, Gemini CLI 0.63.0, Cursor 3.23.23 | Reviewed live releases and all 24 primary spec sentinels. Claude memory documents `cc-plugin-agents-md@builtin` with the earlier alias still accepted; hook, skill and subagent edits clarify existing runtime behavior. Codex fixes remote Windows MCP environment preservation; OpenCode changes stats and image results; Gemini fixes runtime policy and malformed MCP config reporting; Cursor retains existing rule and hook contracts. | Refreshed five release markers and four spec hashes. Existing validators accept both plugin identifiers through free-form plugin configuration; no rule behavior or IDs changed. | #1628 |

| 2026-10-08 | Codex CLI rust-v0.161.0 tagged schema | Root `daybreak` and `features.cli_daybreak` are new; Guardian classifier options, remote message board, microphone channel and agent fork key are in nested tables already accepted by agnix | Extended the two key allowlists and added a tagged-schema regression; voice/provider/model defaults do not change validation | #1637 |
| 2026-10-08 | Kiro CLI 2.28.0 changelog and V3 migration reference | Pre/post-tool hooks accept category and MCP matchers; existing CLI validation accepts matcher strings without imposing an internal tool ID allowlist | Regression covers shell/read/write, MCP pattern and legacy ID. No finite category rule invented: docs give examples, not an exhaustive vocabulary. V3 standalone hooks are a separately tracked schema gap | #1638 |
| 2026-10-08 | Claude Code v2.1.294, Cline v4.1.23, Amp many-many-pucks | Claude prompt/agent hook evaluation fixes, Cline model/catalog/runtime fixes and rule-aware commit messages, Amp multiple Puck conversations | No new config fields or validation constraints; refreshed reviewed release baselines |
| 2026-10-08 | Claude agent, skill and plugin references | Corrected upload cap and agent skip rules; unknown plugin keys are stripped; tool overlap is valid; missing skills are skipped; manifest is optional | Updated evidence and severities, added CC-PL-017, retired unsupported CC-SK-009/012 and redundant CC-HK-004 | #1642, #1643, #1644 |
| 2026-10-09 | Claude Code v2.1.295, Codex CLI rust-v0.162.0 tagged schema, Cursor 3.24.9 | Claude adds `onFailure: "block"` on command/HTTP hooks (accepted as a free-form hook field), gateway settings and plugin CLI messages. Codex 0.162.0 schema adds `[tui]` options (`mouse_scroll_speed`, `keymap`, `agents_overview_grouping` and others missing from the allowlist), root keys `goals`, `cloud`, `browser_use`, `computer_use`, `mcp_enterprise_managed_auth`, `mcp_optional_startup_grace_ms`, `model_post_turn_compact_threshold_percent`, `responses_api_metadata`, and provider `capabilities`. Cursor publishes only a version marker; the public changelog covers cloud agents and Origin hosting, no rules/hooks/MCP schema change | Extended the Codex `[tui]` and root allowlists from the tagged schema and added a regression; no rule IDs changed. Hook `onFailure` value validation not added: the docs give one value. Triage done by hand, GLM triage not used | #1648, #1650, #1651 |
| 2026-10-11 | Claude Code v2.1.296, Cursor 3.24.12, spec drift #1661 | Claude release adds `autoCompactWindow` to subagent frontmatter and `--agents` definitions. SDK 0.3.296 types `AgentDefinition.autoCompactWindow` as `number` and says it only lowers the inherited window. The live sub-agents frontmatter table does not list the field yet. Gateway `managed.policies[].code` is a `gateway.yaml` key, same settings document as `cli`, not a settings.json key. Cursor stable endpoint returned `3.24.12`; the public changelog HTML has no 3.24.x notes. Drifted hooks, memory, plugins, skills, and subagents pages: hook event names match `HooksSchema::VALID_EVENTS` exactly (33), skill table fields are already known, plugin headings are a subset of the CC-PL-017 allowlist, memory imports still allow relative and absolute paths with a four-hop limit | Accepted numeric `autoCompactWindow` so CC-AG-019 does not false-positive; non-numbers stay CC-AG-007. No CC-AG-021 range rule and no CC-SET-033. Refreshed release baselines and the five spec hashes. GLM triage was unset, so triage was by hand | #1659, #1660, #1661 |

### Pending Items

| Date | Source | Feedback | Status |
|------|--------|----------|--------|
| 2026-10-04 | Claude Code v2.1.288 and current plugin manifest reference | LSP `requestTimeout` is an optional positive integer in milliseconds, default 60000 | Existing plugin validation accepts the new field; optional LSP field type validation remains a future rule candidate |
| 2026-10-04 | Kiro CLI 2.27.0 current steering reference | CLI V3 supports file line selectors and folder references | Extended KIRO-009 without adding a rule ID. Workflows UI setting has no published JSON key in reviewed docs, so no key was invented |
| 2026-02-05 | Tool inventory audit | B/C/D tier tools lack rule coverage | Awaiting community contributions; issue templates now available |
| 2026-02-05 | Cross-tool compatibility | Users mixing Cursor + Claude Code + Copilot report silent failures | XP-004/005/006 rules address some cases; more patterns needed |
| 2026-08-27 | Claude Code v2.1.246 triage | Startup warning added upstream for `permissions` entries with a wildcard before the subcommand (e.g. `Bash(git * main)`), which also match options inserted before it | No agnix rule covers this pattern; candidate CC-SET rule |
| 2026-08-27 | Claude Code v2.1.246 triage | `keybindings.json` now skips bindings whose action name is unknown and warns under `--debug` | agnix does not validate `keybindings.json` at all; candidate new file type |
| 2026-08-27 | Cursor MCP doc revision | STDIO table now marks `type` as Required, and documents `envFile` as STDIO-only (remote HTTP/SSE servers do not support it) | agnix infers the transport when `type` is absent and has no rule for `envFile` on a remote server; candidate MCP rules |
| 2026-08-27 | Codex CLI rust-v0.150.0 triage | New `Interrupt` hook event runs commands or MCP handlers when a top-level turn is interrupted | agnix validates Codex hook shape (CDX-PL-013) but has no hook event-name allowlist, so nothing false-positives and nothing catches a typo either; candidate rule |
| 2026-08-27 | Claude Code v2.1.247 triage | `spinnerVerbs` takes an object with a `verbs` array and `mode` of `append` or `replace` | No rule covers it, same class as the new CC-SET-029; candidate CC-SET rule |
| 2026-08-30 | Claude Code v2.1.251 triage | Added `PreModelSwitch` and `PostModelSwitch` hook events with model-name matchers; both accept command, HTTP, and MCP-tool hooks, while `PreModelSwitch` can block a requested switch | Updated the existing CC-HK-001 event allowlist and regression coverage; no new rule ID required |

---

## Update Process

When this document needs updating:

1. **Tool changes**: Update the Tool Inventory table when tools change tiers, config formats, or documentation URLs
2. **New research**: Add papers to the Academic Research table when findings are actionable for rule development
3. **Spec changes**: spec-drift.yml creates issues automatically; update Documentation Sources after addressing drift
4. **Community feedback**: Log feedback in the Community Feedback Log; link to resulting issues/PRs
5. **Monthly reviews**: See [MONTHLY-REVIEW.md](./MONTHLY-REVIEW.md) for the structured review process
