# agnix Validation Rules - Master Reference

> Consolidated from 320KB knowledge base, 75+ sources, 5 research agents

**Last Updated**: 2026-02-27
**Coverage**: Agent Skills • MCP • Claude Code • Cursor • Multi-Platform • Prompt Engineering

---

## Rule Format

```
[RULE-ID] [CERTAINTY] Rule description
  ├─ Detection: How to detect
  ├─ Fix: Auto-fix if available
  └─ Source: Citation
```

**Certainty Levels**:
- **HIGH**: >95% true positive, always report, auto-fix safe
- **MEDIUM**: 75-95% true positive, report in default mode
- **LOW**: <75% true positive, verbose mode only

---

## Evidence Metadata Schema

Each rule in `knowledge-base/rules.json` includes an `evidence` object that documents the authoritative source, applicability, and test coverage. This metadata enables:

- **Traceability**: Link rules to their source specifications or research
- **Filtering**: Apply rules only to relevant tools/versions
- **Quality assurance**: Track test coverage for each rule

### Evidence Fields

| Field | Type | Description |
|-------|------|-------------|
| `source_type` | enum | Classification: `spec`, `vendor_docs`, `vendor_code`, `paper`, `community` |
| `source_urls` | string[] | URLs to authoritative documentation or specifications |
| `verified_on` | string | ISO 8601 date when the source was last verified (YYYY-MM-DD) |
| `applies_to` | object | Tool/version/spec constraints for when the rule applies |
| `normative_level` | enum | RFC 2119 level: `MUST`, `SHOULD`, `BEST_PRACTICE` |
| `tests` | object | Test coverage: `{ unit: bool, fixtures: bool, e2e: bool }` |

### Source Types

| Type | Description | Examples |
|------|-------------|----------|
| `spec` | Official specification | agentskills.io/specification, modelcontextprotocol.io/specification |
| `vendor_docs` | Vendor documentation | code.claude.com/docs, docs.github.com/copilot, docs.cursor.com |
| `vendor_code` | Vendor source code | Reference implementations |
| `paper` | Academic research | Liu et al. (2023) TACL, Wei et al. (2022) |
| `community` | Community research | agentsys, multi-platform patterns |

### Applicability Constraints

The `applies_to` object specifies when a rule is relevant:

```json
{
  "applies_to": {
    "tool": "claude-code",       // Optional: specific tool
    "version_range": ">=1.0.0", // Optional: semver range
    "spec_revision": "2025-11-25" // Optional: spec version
  }
}
```

Rules with an empty `applies_to` object (`{}`) apply universally.

### Security Metadata

Security-relevant rules may include a `security` object in `knowledge-base/rules.json`. These fields feed SARIF rule properties and run taxonomies:

| Field | Type | Description |
|-------|------|-------------|
| `cwe` | string[] | CWE IDs such as CWE ID 798 |
| `owasp` | string[] | OWASP Top 10 IDs such as `A07:2021` |
| `vulnerability_class` | string | Short class such as `hardcoded-secret` or `command-injection` |
| `subcategory` | enum | `vuln`, `audit`, or `secure-default` |
| `confidence` | enum | `HIGH`, `MEDIUM`, or `LOW` |
| `likelihood` | enum | `HIGH`, `MEDIUM`, or `LOW` |
| `impact` | enum | `HIGH`, `MEDIUM`, or `LOW` |

### Lifecycle Metadata

Rules are active by default. Deprecated rules should include `status`, `deprecated_since`, `replaced_by`, and `reason` fields in `rules.json`. Removed rule IDs are tracked in `knowledge-base/removed-rules.json` so `.agnix.toml` validation can warn on stale suppressions and point users at replacement rules.

`CC-SK-009`, `CC-SK-012`, and `CC-HK-004` were retired in 0.57.0. There is no documented three-injection cap, arguments are appended when no placeholder receives them, and CC-HK-018 covers ignored matchers.

`AGM-003` was retired in 0.59.0: Windsurf's 12,000-character limit belongs to the Windsurf family, and WS-011 reports the same AGENTS.md files in projects that use Devin Desktop.

`CC-SK-011` was retired in 0.56.5. A user-typed inline `/skill-name` mention can authorize Claude to invoke a skill with both `user-invocable: false` and `disable-model-invocation: true`. The flags still restrict direct slash invocation and automatic model invocation, respectively. No reachability diagnostic or permission-changing auto-fix is emitted. See [Claude Code skill invocation](https://code.claude.com/docs/en/skills#where-you-write-the-skills-name).

### Example Evidence Block

```json
{
  "id": "MCP-001",
  "name": "Invalid JSON-RPC Version",
  "severity": "HIGH",
  "category": "mcp",
  "evidence": {
    "source_type": "spec",
    "source_urls": ["https://modelcontextprotocol.io/specification"],
    "verified_on": "2026-02-13",
    "applies_to": { "spec_revision": "2025-11-25" },
    "normative_level": "MUST",
    "tests": { "unit": true, "fixtures": true, "e2e": false }
  }
}
```

---

## AGENT SKILLS RULES

<a id="as-001"></a>
### AS-001 [HIGH] Missing Frontmatter
**Requirement**: SKILL.md MUST have YAML frontmatter between `---` delimiters ("The `SKILL.md` file must contain YAML frontmatter followed by Markdown content.")
**Detection**: `!content.starts_with("---")` or no closing `---`
**Fix**: [AUTO-FIX, unsafe] Add template frontmatter
**Source**: agentskills.io/specification

<a id="as-002"></a>
### AS-002 [HIGH] Missing Required Field: name
**Requirement**: `name` field REQUIRED in Agent Skills frontmatter; Claude Code skills may omit it and derive the name from the skill location
**Detection**: For non-Claude skills, parse YAML and check for `name` key
**Fix**: [AUTO-FIX, unsafe] Add `name: directory-name` as the first line of the frontmatter. The line gets the indentation of the keys already there, and is offered only when re-parsing the edited frontmatter shows it with `name` added: not next to an empty `name:` key
**Source**: agentskills.io/specification, code.claude.com/docs/en/skills

<a id="as-003"></a>
### AS-003 [HIGH] Missing Required Field: description
**Requirement**: `description` field REQUIRED in Agent Skills frontmatter ("Max 1024 characters. Non-empty. Describes what the skill does and when to use it."); Claude Code skills may omit it ("If omitted, uses the first non-empty line of the markdown content.")
**Detection**: For non-Claude skills, parse YAML and check for `description` key
**Fix**: [AUTO-FIX, unsafe] Add a `description: TODO - add skill description` placeholder as the first line of the frontmatter. The line gets the indentation of the keys already there, and is offered only when re-parsing the edited frontmatter shows it with `description` added: not next to an empty `description:` key
**Source**: agentskills.io/specification, code.claude.com/docs/en/skills

<a id="as-004"></a>
### AS-004 [HIGH] Invalid Name Format
**Requirement**: name MUST be 1-64 characters of lowercase letters, digits and hyphens ("May only contain unicode lowercase alphanumeric characters (`a-z`, `0-9`) and hyphens (`-`)"). Claude Code is laxer and the rule follows it: Claude Code "refuses a command name or a frontmatter `name` that contains characters such as" zero-width or control characters, private-use characters, characters that change text direction, blanks other than one plain space between words, and `<` or `>` (an error); any other non-kebab name loads in Claude Code but is rejected by Claude API and claude.ai uploads ("lowercase letters/numbers/hyphens only"), a warning. The `<plugin>:<skill-name>` form is a Claude Code plugin convention, accepted only where the skill may be Claude Code's (Claude skills and unscoped skills).
**Detection**: Other clients: `!is_valid_name_segment(name)` (regex `^[a-z0-9]+(-[a-z0-9]+)*$`, at most 64 characters). Claude Code: refused characters, then the kebab-case check with the plugin form allowed. OpenCode skills with `[tool_versions] opencode` 2.x or later: warning, since OpenCode 2 takes the skill ID from the file path and "does not enforce this pattern".
**Fix**: [AUTO-FIX] Convert each name segment to kebab-case (lowercase, replace `_` with `-`, remove invalid chars, collapse consecutive hyphens, truncate to 64 chars); safe only for case-only changes. A `plugin:skill` name outside Claude Code needs a manual rename. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `name` changed: not for a value on several lines. A nested `name` or a `name:` line inside a block scalar is not what gets edited. A result that YAML would read as a number or a boolean is written in quotes (`name: 1.2.3` becomes `name: "123"`)
**Source**: agentskills.io/specification, code.claude.com/docs/en/skills, platform.claude.com/docs/en/build-with-claude/skills-guide, opencode.ai/v2/docs/skills

<a id="as-005"></a>
### AS-005 [HIGH] Name Starts/Ends with Hyphen
**Requirement**: name MUST NOT start or end with `-` ("Must not start or end with a hyphen (`-`)"). A warning for Claude Code skills, which load such names.
**Detection**: `name.starts_with('-') || name.ends_with('-')`. Warning for Claude Code skills, and for OpenCode skills with OpenCode 2 pinned.
**Fix**: Remove leading/trailing hyphens. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `name` changed: not for a value on several lines. A nested `name` or a `name:` line inside a block scalar is not what gets edited
**Source**: agentskills.io/specification, opencode.ai/v2/docs/skills

<a id="as-006"></a>
### AS-006 [HIGH] Consecutive Hyphens in Name
**Requirement**: name MUST NOT contain `--` ("Must not contain consecutive hyphens (`--`)"). A warning for Claude Code skills, which load such names.
**Detection**: `name.contains("--")`. Warning for Claude Code skills, and for OpenCode skills with OpenCode 2 pinned.
**Fix**: Replace `--` with `-`. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `name` changed: not for a value on several lines. A nested `name` or a `name:` line inside a block scalar is not what gets edited
**Source**: agentskills.io/specification, opencode.ai/v2/docs/skills

<a id="as-008"></a>
### AS-008 [HIGH] Description Too Short
**Requirement**: description MUST be 1-1024 characters (agentskills.io: "Must be 1-1024 characters"; Codex's sample validator quick_validate.py applies the same cap, the Codex runtime keeps longer text). **Claude Code skills**: "the combined `description` and `when_to_use` text is truncated at 1,536 characters in the skill listing"; the cap is `skillListingMaxDescChars` (default 1536, "Scope: Any file"). Longer text is cut, not rejected, so this is a warning; a description over 1,024 characters is also noted, since Claude API and claude.ai uploads accept "Maximum 1,024 characters, non-empty".
**Detection**: Other clients: `description.chars().count()` outside 1..=1024 (error). Claude Code: `description` plus `when_to_use` characters above the cap read from the nearest `.claude/settings.local.json` or `.claude/settings.json` (warning), else a description over 1024 characters (info). An empty description is not reported for Claude Code, which treats the field as optional. OpenCode skills with OpenCode 2 pinned: a description over 1024 characters is a warning (OpenCode 2 enforces no "maximum description length").
**Fix**: Add a description, or trim it and put the key use case first
**Source**: agentskills.io/specification, code.claude.com/docs/en/skills, code.claude.com/docs/en/settings-reference, platform.claude.com/docs/en/build-with-claude/skills-guide, opencode.ai/v2/docs/skills

<a id="as-009"></a>
### AS-009 [HIGH] Description Contains Angle Brackets (Codex)
**Requirement**: Codex skill descriptions MUST NOT contain `<` or `>`. **Codex-only** - agentskills.io and Claude Code impose no such restriction, so this fires only for Codex skills (`.codex/skills/`, or `.agents/skills/` when Codex is the one selected tool that reads it).
**Detection**: skill client is Codex AND `description` contains any `<` or `>` (matches Codex's `if "<" in description or ">" in description`)
**Fix**: [AUTO-FIX, unsafe] Strip all `<` and `>` characters. Offered only for a description the edit can rewrite whole, as re-parsing the edited frontmatter confirms: not for a block scalar (`|`, `>`), a value that continues on the next lines, or a quoted value with escapes
**Source**: openai/codex codex-rs/skills/.../quick_validate.py

<a id="as-011"></a>
### AS-011 [HIGH] Invalid Compatibility Length
**Requirement**: compatibility field MUST be 1-500 characters if present ("Must be 1-500 characters if provided")
**Detection**: `compatibility.chars().count() == 0 || > 500`
**Fix**: Add compatibility text or truncate to 500 chars
**Source**: agentskills.io/specification

<a id="as-012"></a>
### AS-012 [MEDIUM] Content Exceeds 500 Lines
**Requirement**: SKILL.md SHOULD be under 500 lines ("Keep your main `SKILL.md` under 500 lines. Move detailed reference material to separate files."); Claude Code states the same figure.
**Detection**: `body.lines().count() > 500`
**Fix**: Suggest moving to references/
**Source**: agentskills.io/specification, code.claude.com/docs/en/skills

<a id="as-013"></a>
### AS-013 [MEDIUM] Reference Chain Too Deep
**Requirement**: File references SHOULD be one level deep from SKILL.md ("Keep file references one level deep from `SKILL.md`. Avoid deeply nested reference chains."); Anthropic: "All reference files should link directly from SKILL.md". A direct link into a subdirectory (`references/api/errors.md`) is one level of reference.
**Detection**: For each bundled Markdown file SKILL.md references (`references/`, `scripts/`, `assets/` paths, `./` and `${CLAUDE_SKILL_DIR}/` prefixes accepted), read the file and collect the bundled files it references (skill-root paths and relative Markdown links). Warn at the SKILL.md reference when the file links a bundled document (Markdown or plain text) that exists and that SKILL.md does not reference. A script the file runs and a link back to SKILL.md are not chains.
**Fix**: Link the deeper file directly from SKILL.md and say when to read it
**Source**: agentskills.io/specification, platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices

<a id="as-015"></a>
### AS-015 [MEDIUM] Claude API Upload Size Exceeds 30MB
**Requirement**: Claude API skill uploads MUST be under 30 MB uncompressed ("Total upload size must be under 30 MB (uncompressed)"). Local Claude Code skill directories have no documented size cap; this rule emits an upload-readiness warning.
**Detection**: `directory_size > 30 * 1024 * 1024`; honor top-level `exclude`, `[files].exclude`, parent/nested `.ignore` files, repository `.gitignore` files and Git global excludes. Like project traversal, ignore `.git/info/exclude`. Skip symlinks, hidden subdirectories and `node_modules` at every depth, matching bundled-skill scans. Without the filesystem feature, configured exclusions and directory skips still apply, but Git ignore matching is unavailable.
**Fix**: Remove large assets before uploading to the Claude API.
**Source**: platform.claude.com/docs/en/build-with-claude/skills-guide

<a id="as-016"></a>
### AS-016 [HIGH] Skill Parse Error
**Requirement**: SKILL.md frontmatter MUST be valid YAML and match the Agent Skills field types ("The most common issue is unquoted values containing colons"). `metadata` is "A map from string keys to string values" in the spec. Claude Code takes "Free-form YAML map" metadata, and the Kiro V3 engine checks only that `metadata` is an object, so non-string metadata values are not reported for Claude Code and Kiro skills.
**Detection**: YAML syntax or typed-frontmatter parse error, including non-string `metadata` keys or values for clients other than Claude Code and Kiro. Gemini CLI 0.66 skill delimiters may carry trailing spaces or tabs; preserve source offsets when extracting that frontmatter. Other clients retain their existing delimiter parsing.
Kiro CLI 3.7.1 and later can load a skill with invalid YAML frontmatter. Agnix reports that syntax error as a warning for Kiro. Invalid typed metadata, earlier Kiro pins and other clients keep their existing severity.
Claude Code quotes one-line values when the YAML does not parse, then parses again, so `description: Use when: asked`, `argument-hint: [file] [format]` and `paths: **/*.ts` load with every field set (checked with 2.1.358). It does this for an unindented `key: value` line whose key has only letters, `_` and `-` and whose value holds `: ` or one of ``{}[]*&#!|>%@` `` and is not in quotes. A value that is a list by itself (`[Read, Grep]`), or a quoted value with a comment after it, keeps its meaning next to such a line. For a Claude Code skill that recovers this way AS-016 is a warning, because other clients reject the file, and the other checks run. List items, nested values and wrapped lines are not recovered and stay errors. One case is not reported: in a skill or agent file with CRLF line endings Claude Code does not recover a value that needs quotes for its special character, such as `description: [beta] x`, and drops the frontmatter. agnix reads every file with LF line endings.
**Fix**: Fix YAML syntax errors and use string keys and values in `metadata`
**Source**: agentskills.io/specification, agentskills.io/client-implementation/adding-skills-support, code.claude.com/docs/en/skills, kiro.dev/docs/skills

<a id="as-017"></a>
### AS-017 [HIGH] Name Must Match Parent Directory
**Requirement**: Skill name MUST match parent directory name ("Must match the parent directory name"). **agentskills.io baseline only** - Claude Code decouples the two ("In a personal or project skill directory, `name` sets the command that the `/` menu shows and that you type"), and a plugin skill's `name` deliberately replaces the last command segment, so the rule is scoped out for Claude Code skills.
**Detection**: owning client is not Claude Code AND name field does not match directory containing SKILL.md. Warning for OpenCode skills with `[tool_versions] opencode` 2.x or later ("The frontmatter name is only a display label").
**Fix**: Manual fix required - rename directory or update name field
**Source**: agentskills.io/specification, code.claude.com/docs/en/skills, opencode.ai/v2/docs/skills

<a id="as-020"></a>
### AS-020 [LOW] Skill Description Lacks a When-to-Use Trigger
**Requirement**: A skill description SHOULD say what the skill does and when to use it (agentskills.io: "Should describe both what the skill does and when to use it"; "Use imperative phrasing. Frame the description as an instruction to the agent: 'Use this skill when...'"). Anthropic, Codex, Cursor, VS Code, Cline, Devin Desktop and Gemini say the same.
**Detection**: The trimmed `description` (Claude Code: skipped when `when_to_use` is set) contains no trigger phrase (`use when`, `use this`, `use for`, `use as`, `load for`, `when`, `whenever`, `if the user`, `trigger`, `invoke`, `asks for`, `mentions`, ...). Skipped for `disable-model-invocation: true` and for text that is mostly not ASCII letters (the phrase list is English). When the body has a "When to use" heading, the suggestion says to move that guidance into the description, since agents choose skills from the description. An agnix heuristic; info level.
**Fix**: No auto-fix - add a trigger such as "Use when ..."
**Source**: agentskills.io/specification, agentskills.io/skill-creation/optimizing-descriptions

<a id="as-021"></a>
### AS-021 [MEDIUM] SKILL.md Body Exceeds 5,000 Tokens
**Requirement**: The SKILL.md body SHOULD stay under 5,000 tokens ("**Instructions** (< 5000 tokens recommended)"; "recommends keeping `SKILL.md` under 500 lines and 5,000 tokens"). Cline: "Keep SKILL.md under 5k tokens." Claude Code keeps only "the first 5,000 tokens of each" invoked skill after compaction.
**Detection**: Body characters / 4 (an agnix estimate) above 5,000. Not reported when AS-012 already reports the file (over 500 lines). For Claude Code skills the suggestion adds the compaction limit.
**Fix**: No auto-fix - move detail into references/ files and say when to read each one
**Source**: agentskills.io/specification, agentskills.io/skill-creation/best-practices

<a id="as-022"></a>
### AS-022 [MEDIUM] Bundled Script Prompts for Interactive Input
**Requirement**: Bundled scripts SHOULD NOT prompt for interactive input: "This is a hard requirement of the agent execution environment." "A script that blocks on interactive input will hang indefinitely." "Accept all input via command-line flags, environment variables, or stdin".
**Detection**: Script files under the skill's `scripts/` directory (by extension or shebang): shell `read -p`, `read` from `/dev/tty`, `select`; Python `input("...")`, `getpass.getpass(`, `click.prompt(`/`click.confirm(`, `questionary`; Node `.question(`, `inquirer`/`prompts`/`enquirer` imports; PowerShell `Read-Host`. A line guarded by a terminal check (`-t 0`, `isatty`, `isTTY`) on the same or previous line is skipped. Reported on the script line.
**Fix**: No auto-fix - read input from flags, environment variables or stdin
**Source**: agentskills.io/skill-creation/using-scripts

<a id="as-023"></a>
### AS-023 [LOW] Bundled File Not Mentioned in the Skill
**Requirement**: Bundled scripts and references SHOULD be listed so the agent knows they exist: "List available scripts in your `SKILL.md` so the agent knows they exist"; VS Code: "If a file isn't referenced in the instructions, it won't be loaded."; Codex skill-creator: "Link each reference from `SKILL.md` or another relevant resource and explain when it should be read."
**Detection**: Each file at any depth under `scripts/` or `references/` (names starting with `_` or `.`, and README.md, skipped) whose file name, or file stem of three or more characters, appears in no other skill file (SKILL.md, bundled Markdown, scripts). Info level.
**Fix**: No auto-fix - list the file in SKILL.md with when to use it, or remove it
**Source**: agentskills.io/skill-creation/using-scripts, code.visualstudio.com/docs/agent-customization/agent-skills

<a id="as-024"></a>
### AS-024 [LOW] Unpinned Package-Runner Command in Skill
**Requirement**: One-off package-runner commands in a skill SHOULD pin a version: "**Pin versions** (e.g., `npx eslint@9.0.0`) so the command behaves the same over time."
**Detection**: In SKILL.md code spans and fences: `npx`, `bunx`, `pnpm dlx`, `yarn dlx`, `uvx`, `uv tool run`, `pipx run` running a package without an exact version (or with a floating tag or range), and `go run <module>` without `@version` (the page accepts `@latest` for go run). Packages a `package.json` in the skill directory or an ancestor up to the repository root (or the lint root) depends on or defines (its `name` and `bin` commands), and binaries in `node_modules/.bin`, are local and skipped. Plain `npx`/`bunx` on a project build or test tool (`tsc`, `tsx`, `jest`, `vitest`, `mocha`, `playwright`, `wrangler`, `vite`, ...) is skipped too: npx runs the project's installed copy, which a pinned version would bypass. Info level.
**Fix**: No auto-fix - pin an exact version (for example `npx eslint@9.0.0`). Major-only examples such as `eslint@9` on the source page select a changing version; this reproducibility advice deliberately asks for an exact version.
**Source**: agentskills.io/skill-creation/using-scripts

<a id="as-025"></a>
### AS-025 [LOW] Duplicate Skill Name Across Skill Roots
**Requirement**: One client SHOULD NOT see two different skills with the same name: clients resolve the collision in their own order ("either first-found or last-found is acceptable"; "Log a warning when a collision occurs so the user knows a skill was shadowed."). OpenCode: "Ensure skill names are unique across all locations".
**Detection**: Project-level: skills (frontmatter `name`, else directory name) in the project skill roots (`.claude/skills`, `.agents/skills`, `.codex/skills`, `.cursor/skills`, `.github/skills`, `.opencode/skills`, `.cline/skills`, `.clinerules/skills`, `.windsurf/skills`, `.devin/skills`, `.kiro/skills`, `.gemini/skills`). Reported on the later copy when two roots that one selected client reads hold the same name with different content. Kiro CLI 3.7.1 and later reads both `.kiro/skills` and `.agents/skills` within a scope and prefers the native copy. Kiro collisions are reported on the shadowed `.agents/skills` copy. Byte-identical copies (mirrored skills), and a stub that names the other copy's location (`.agents/skills/<skill>`), are not reported. Info level.
**Fix**: No auto-fix - rename one skill or keep a single copy, unless the override is intended
**Source**: agentskills.io/client-implementation/adding-skills-support, opencode.ai/docs/skills, kiro.dev/docs/skills

<a id="as-026"></a>
### AS-026 [LOW] Generic Reference Pointer Without Load Condition
**Requirement**: Tell the agent when to load each reference rather than pointing at a folder: "Read `references/api-errors.md` if the API returns a non-200 status code" "is more useful than a generic 'see references/ for details.'"
**Detection**: A line in the SKILL.md body (outside code) that ends with "see references/" or "see the docs folder" (optionally "for details") with no condition word (`if`, `when`, `before`, `after`, `unless`, `while`) in the same sentence. An agnix heuristic; info level.
**Fix**: No auto-fix - name the file and the condition
**Source**: agentskills.io/skill-creation/best-practices

<a id="as-027"></a>
### AS-027 [MEDIUM] Unfinished TODO Scaffold Placeholder in Skill
**Requirement**: A skill SHOULD NOT ship scaffold placeholders. Codex's quick_validate.py reports "Description contains an unfinished TODO placeholder" and "Skill instructions contain an unfinished TODO placeholder"; Gemini's validate_skill.cjs reports "Skill has unresolved TODOs".
**Detection**: A `description` starting with `[TODO:`, or a body line (outside code) matching `^[ ]{0,3}\[TODO:[^\n]*\][ \t]*$` (the quick_validate.py pattern)
**Fix**: No auto-fix - replace the placeholder with real text
**Source**: openai/codex skill-creator quick_validate.py, google-gemini/gemini-cli validate_skill.cjs

### AS-028 [MEDIUM] Unclosed Skill Code Fence
**Requirement**: Close code fences so later instructions remain prose.
**Detection**: An opening fence in SKILL.md or Markdown under references/ has no matching closing fence. Frontmatter is skipped.
**Fix**: Close the fence where the example ends.
**Source**: https://spec.commonmark.org/0.31.2/#fenced-code-blocks

## CLAUDE CODE RULES (SKILLS)

> **Scope:** the `CC-SK-*` rules encode Claude Code's skill schema (Claude-only frontmatter fields, tool vocabulary, model values, hooks, fork/argument semantics). They run for Claude Code skills (`.claude/skills/` or a `claude-code` target) and for unscoped skills with no identifiable client, but are **suppressed for skills owned by another known tool** (Codex `.agents/skills/`, OpenCode, Cursor, …), which are covered by the generic `AS-*` rules and the per-client skill validator.

<a id="cc-sk-001"></a>
### CC-SK-001 [HIGH] Invalid Model Value
**Requirement**: model MUST be a documented Claude Code model alias, a full `claude-*` model ID, or `inherit`. The skill reference accepts the same values as `/model`: `default`, `best`, `fable`, `sonnet`, `opus`, `haiku`, `opusplan`, `sonnet[1m]`, `opus[1m]`.
**Detection**: `!VALID_MODEL_ALIASES.contains(model) && !model.starts_with("claude-")`. Not shared with CC-AG-003; subagents use a shorter alias list.
**Fix**: Replace with closest valid option. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `model` changed: not for a value on several lines. A nested `model` or a `model:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/skills, code.claude.com/docs/en/model-config

<a id="cc-sk-002"></a>
### CC-SK-002 [HIGH] Invalid Context Value
**Requirement**: context MUST be "fork" or omitted
**Detection**: `context.is_some() && context != "fork"`
**Fix**: Change to "fork" or remove. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `context` changed: not for a value on several lines. A nested `context` or a `context:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-004"></a>
### CC-SK-004 [HIGH] Agent Without Context
**Requirement**: `agent` field REQUIRES `context: fork`
**Detection**: `agent.is_some() && context != Some("fork")`
**Fix**: Add `context: fork`. The automatic edit (insert the line above `agent`, or set an existing `context`) is offered only when re-parsing the edited frontmatter shows that it sets the top-level `context` to `fork` and changes nothing else: not next to an empty `context:` key
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-005"></a>
### CC-SK-005 [HIGH] Invalid Agent Type
**Requirement**: agent MUST be Explore, Plan, general-purpose, or a name a custom subagent can have: "Options include built-in agents (`Explore`, `Plan`, `general-purpose`) or any custom subagent from `.claude/agents/`." (skills, "Example: Research skill using Explore agent"). A subagent `name` is a "Unique identifier of at most 256 characters, such as `code-reviewer` or `reviewer-v2`", and Claude Code skips an agent file with "A `name` that starts with `-`, contains `:`, or is longer than 256 characters" (sub-agents), so a name is not limited to kebab-case or 64 characters. A plugin's agents carry a scoped name such as `my-plugin:code-reviewer`, so a colon is accepted.
**Detection**: Not a built-in agent, and a `:`-separated part of the value is empty, starts with `-` or is longer than 256 characters. A value that differs from a built-in name only by letter case, or by `_` or a space in place of `-` (`EXPLORE`, `general_purpose`), is a warning, unless a subagent in a `.claude/agents/` directory between the skill and the repository root, or in the `agents/` directory of the skill's plugin or of the user-level `.claude` directory that holds it, declares exactly that name. The walk follows the sub-agents page ("every `.claude/agents/` between there and the repository root is scanned"): it stops at the first directory with a `.git` entry and reads nothing above the lint root. The warning is given only when absence of such a subagent was established: the skill is a project skill, the walk reached the repository root inside the lint root, and every `.claude/agents/` directory on the way was read in full (a missing directory counts as empty). It is not given when the lint root lies below the repository root (an editor workspace opened in a package); when no `.git` entry is found; when the file path is not under the lint root as written (a symlinked workspace); when the skill is in a plugin or in the user-level `.claude` directory, because Claude Code also resolves project and user subagents for it (its own `agents/` directory can only show that the name is there); when an agents directory or a file in it resolves outside the lint root through a symlink, which agnix does not follow; or when the search was incomplete: an unreadable directory or file, an agent file over 256 KiB, a subtree more than four levels deep, more than 100 directories, 2,000 entries or 500 agent files under one agents directory, or a `name` that is not a plain or quoted scalar on one line (the name is read from the `name:` line without parsing the YAML). Claude Code compares the value exactly: the 2.1.337 build looks the agent up with `e.find((n)=>n.agentType===t)??e.find((n)=>n.prefixedType===t)` and, when nothing matches, runs the skill on `general-purpose` and logs "agent '...' is not available as a fork base, running on '...'". User-level subagents are not visible to a project lint, which is why the variant is a warning. For any other value, whether a subagent of that name exists is not checked.
**Fix**: Auto-fix (unsafe) - replace an invalid agent with 'general-purpose', or a variant of a built-in name with the built-in name. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `agent` changed: not for a value on several lines. A nested `agent` or a `agent:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/skills, code.claude.com/docs/en/sub-agents

<a id="cc-sk-006"></a>
### CC-SK-006 [MEDIUM] Side-Effect Skill Without disable-model-invocation
**Requirement**: Skills with side effects SHOULD set `disable-model-invocation: true`. Vendor text: "Use this for workflows with side effects or that you want to control timing, like `/commit`, `/deploy`, or `/send-slack-message`. You don't want Claude deciding to deploy because your code looks ready." (skills, "Control who invokes a skill")
**Detection**: a segment of the skill name (split on non-alphanumeric characters) is `deploy`, `ship`, `publish`, `delete`, `release`, `push`, `commit` or `send`, no segment is a read-only qualifier (`style`, `guide`, `guidelines`, `conventions`, `format`, `triage`, `analysis`, `analyzer`, `summary`, `report`, `review`, `status`, `check`, `docs`, `notes`, `history`, `lookup`, `search`), and `disable-model-invocation` is not true. `commit` and `send` are the vendor's own examples; the other words and the qualifier list are agnix heuristics.
**Fix**: [AUTO-FIX] (unsafe) Add `disable-model-invocation: true` as the first line of the frontmatter. The line gets the indentation of the keys already there, and is offered only when re-parsing the edited frontmatter shows it with `disable-model-invocation` added: not next to a `disable-model-invocation: false` (change that value by hand)
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-007"></a>
### CC-SK-007 [MEDIUM] Unrestricted Bash
**Requirement**: Bash in allowed-tools SHOULD be scoped. Vendor text: "Claude Code applies a project skill's `allowed-tools` even in a `-p` run in a folder you've never trusted. A skill can grant itself broad tool access, so review the `allowed-tools` of skills checked into a repository before you run Claude Code there." (skills, "Pre-approve tools for a skill")
**Detection**: `allowed_tools.contains("Bash") && !allowed_tools.contains("Bash(")`
**Fix**: [AUTO-FIX] (unsafe) Replace plain Bash with a scoped `Bash(git:*)`. The bare `Bash` entry is edited where the value has it, not the word inside another entry (`Bash(echo Bash)`). No edit when the value is not written as one scalar on the key line without escapes
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-008"></a>
### CC-SK-008 [HIGH] Unknown Tool Name
**Requirement**: Tool names MUST match Claude Code tools. **Claude Code skills only** - other clients (Codex/OpenCode/…) have their own tool vocabularies, so this is scoped to the owning client.
**Known Tools**: the current built-in set (code.claude.com/docs/en/tools-reference, all 60 names in its table as of 2026-12-23) incl. `PowerShell`, `Agent`, `Workflow`, `Artifact`, `ReportFindings`, `SendUserFile`, `SendFeedback`, `EndConversation`, `Cron*`, `Team*`, `EnterWorktree`/`ExitWorktree`, `ScheduleWakeup`, `ListMcpResourcesTool`/`ReadMcpResourceTool`, `WaitForMcpServers`, the Code Mode `REPL` tool, the claude.ai catalog and connector tools (`ListPlugins`, `ListSkills`, `ListConnectors`, `SearchPlugins`, `SearchSkills`, `SearchMcpRegistry`, `SuggestPluginInstall`, `SuggestSkills`, `SuggestConnectors`), `CodeHost`, `McpEvents`, `ReadNotifications` and the lowercase `propose_skills`, plus legacy names kept for tolerance
**Detection**: skill client is Claude Code AND a tool in `allowed-tools` or `disallowed-tools` is not in the set; MCP tools are accepted in both documented forms - server-only `mcp__<server>` and fully qualified `mcp__<server>__<tool>` (case-sensitive lowercase prefix). The tool segment may glob (`mcp__github__get_*`); the server segment may not, since a rule must name one configured server
**Fix**: Suggest closest match
**Source**: code.claude.com/docs/en/tools-reference

<a id="cc-sk-010"></a>
### CC-SK-010 [HIGH] Invalid Hooks in Skill Frontmatter
**Requirement**: `hooks` field in skill frontmatter MUST follow the same schema as settings.json hooks (valid events, handler types, required fields)
**Detection**: Parse hooks YAML and validate event names against the pinned Claude Code version (`PreSkillShellCommand` requires v2.1.332).
**Fix**: No auto-fix
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-013"></a>
### CC-SK-013 [MEDIUM] Fork Context Without Actionable Instructions
**Requirement**: Skills with `context: fork` SHOULD contain imperative instructions for the forked agent
**Detection**: Check body for imperative verbs when context is fork
**Fix**: No auto-fix
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-014"></a>
### CC-SK-014 [HIGH] Invalid disable-model-invocation Type
**Requirement**: `disable-model-invocation` MUST use a Claude Code boolean value: boolean or case-insensitive `true`/`false`, `yes`/`no`, `on`/`off`, or `1`/`0`
**Detection**: Parse the raw YAML value and flag values outside the accepted boolean aliases
**Fix**: Manual - replace the invalid value with an accepted alias
**Source**: code.claude.com/docs/en/skills, github.com/anthropics/claude-code/releases/tag/v2.1.218

<a id="cc-sk-015"></a>
### CC-SK-015 [HIGH] Invalid user-invocable Type
**Requirement**: `user-invocable` MUST use a Claude Code boolean value: boolean or case-insensitive `true`/`false`, `yes`/`no`, `on`/`off`, or `1`/`0`
**Detection**: Parse the raw YAML value and flag values outside the accepted boolean aliases
**Fix**: Manual - replace the invalid value with an accepted alias
**Source**: code.claude.com/docs/en/skills, github.com/anthropics/claude-code/releases/tag/v2.1.218

<a id="cc-sk-016"></a>
### CC-SK-016 [LOW] Indexed $ARGUMENTS Without argument-hint
**Requirement**: A skill body that uses indexed arguments MAY declare an `argument-hint`. This is an agnix suggestion: the skills reference defines the field only as an autocomplete hint ("Hint shown during autocomplete to indicate expected arguments.") and does not require it.
**Detection**: prose `$ARGUMENTS[n]` or `$N` without `argument-hint` (info)
**Fix**: Manual - add an `argument-hint`
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-017"></a>
### CC-SK-017 [MEDIUM] Unknown Frontmatter Field
**Requirement**: Skill frontmatter SHOULD only use recognized Claude Code fields. **Claude Code skills only** - other clients' field support is checked by the per-client skill validator (CL-SK/CX-SK/OC-SK/WS-SK). Known fields include the documented `when_to_use`, `arguments`, and `disallowed-tools`.
**Detection**: frontmatter contains a field not in the Claude Code skill schema, on a skill Claude Code reads: one in a Claude Code location (`.claude/skills/`, a Claude plugin's `skills/`), or one outside every client directory when the run selects Claude Code (`tools` or `--target`). Claude Code loads skills only from its own locations, so in an unscoped run a skill elsewhere may belong to any tool (KiroCrew reads `triggers`, pi skills carry `version`); its non-universal fields get the XP-SK-001 note instead.
**Fix**: Manual fix required - remove unknown field or correct typo
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-018"></a>
### CC-SK-018 [MEDIUM] Invalid Effort Value
**Requirement**: effort SHOULD be low, medium, high, xhigh, or max
**Detection**: Check effort field value
**Fix**: Manual
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-019"></a>
### CC-SK-019 [LOW] Invalid Paths Format
**Requirement**: paths field MAY be present and must not be empty
**Detection**: Check paths field is non-empty
**Fix**: Manual
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-020"></a>
### CC-SK-020 [MEDIUM] Invalid Shell Value
**Requirement**: shell field SHOULD be "bash" or "powershell"
**Detection**: Check shell field value
**Fix**: Manual
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-021"></a>
### CC-SK-021 [MEDIUM] Hardcoded User Directory Path
**Requirement**: Skill content SHOULD NOT contain hardcoded user-home paths (`/Users/<name>/`, `/home/<name>/`, `C:\Users\<name>\`). They leak the author's identity, are non-portable across machines, and rarely resolve for the agent at runtime. Applies to `SKILL.md`, any `.md` file bundled in the same skill directory subtree, and bundled scripts (`.sh`/`.bash`/`.zsh`/`.fish`/`.py`/`.rb`/`.pl`/`.lua`/`.js`/`.ts`/`.mjs`, or any extensionless file with a `#!` shebang).
**Detection**: For each `SKILL.md`, scan its body and the body of every in-scope file under its containing directory (recursively). For `.md` files skip frontmatter; for scripts scan the whole file including shebangs and comments. Match `(/Users/|/home/)[a-zA-Z0-9._-]+/` and `[Cc]:[\\/]Users[\\/][a-zA-Z0-9._-]+[\\/]`. Skip matches where the name segment is a placeholder: generic words (`user`, `username`, `name`, `you`, `yourname`, `me`, `myname`, `someone`, `example`, `johndoe`, `foo`, `bar`), or any segment wrapped in `<...>`, `${...}`, or `{{...}}` (these never match the name character class).
**Fix**: Manual - replace with `~/`, `$HOME/`, a project-relative path, or an env var like `$PROJECT_ROOT`. For shebangs, prefer `#!/usr/bin/env <interpreter>`.
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-022"></a>
### CC-SK-022 [HIGH] Reserved Claude Skill Name
**Requirement**: In Claude Code 2.1.282+, a local skill under `.claude/skills/` MUST NOT use the folder name `synced` or the reserved `anthropic-skills` namespace in its folder or frontmatter `name`. Claude Code skips these skills at load time. The `claude-ai` namespace is not reserved in 2.1.283.
**Detection**: For local Claude skill files, compare the folder and effective frontmatter name against `synced` and `anthropic-skills[:...]`; exempt a skill folder with its own `.claude-plugin/plugin.json`, which loads as a plugin; honor a pinned older Claude Code version.
**Fix**: Rename the local skill folder or frontmatter name.
**Source**: code.claude.com/docs/en/skills, github.com/anthropics/claude-code/releases/tag/v2.1.283

<a id="cc-sk-023"></a>
### CC-SK-023 [MEDIUM] Argument Placeholder Inside Code
**Requirement**: A Claude Code skill that declares no `argument-hint` or `arguments` SHOULD NOT contain an unescaped `$N` (`$0` through `$9`) inside a fenced or inline code span. Claude Code substitutes `$N` everywhere in the skill body, code included, so shell or awk syntax such as `awk '{print $1}'` receives the second skill argument whenever the skill is invoked with two or more arguments. The skills docs say to escape a literal `$` before a digit with a single backslash (`\$1`).
**Detection**: Find `$N` shorthand matches in the body that fall inside code and are not preceded by a single backslash; report the first one. Skills with `argument-hint` or `arguments` are skipped, since they likely mean the placeholder. Prose `$N` is covered by CC-SK-016.
**Fix**: Manual - escape the dollar sign (`\$1`) when it is code syntax, or add an `argument-hint` when it should receive an argument.
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-024"></a>
### CC-SK-024 [LOW] Skill Without Description
**Requirement**: A Claude Code skill SHOULD have a `description` (or `when_to_use`). Vendor text: "All fields are optional. Only `description` is recommended so Claude knows when to use the skill." and `description` "If omitted, uses the first non-empty line of the markdown content." (skills, "Frontmatter reference")
**Detection**: neither `description` nor `when_to_use` is set, and `disable-model-invocation` is not true (info). Outside `.claude/skills/` (a skill the Claude rules cover in an unscoped run) a missing `description` is AS-003's finding, so this rule does not repeat it while AS-003 is enabled.
**Fix**: Manual
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-025"></a>
### CC-SK-025 [LOW] Skill Listing Over Budget
**Requirement**: The project's skill names and descriptions SHOULD fit the skill listing budget. Vendor text: "if you have many skills, Claude Code drops some descriptions to fit the listing's character budget, which removes the keywords Claude needs to match your request. The budget scales at 1% of the model's context window." (skills, "Skill descriptions are cut short")
**Detection**: over the `.claude/skills/*/SKILL.md` files without `disable-model-invocation: true`, sum each name plus its `description` and `when_to_use` (each entry capped at the documented 1,536 characters); report when the total is above 8,000 characters. The threshold is an agnix estimate: the token-to-character conversion is not documented, so agnix assumes a 200,000-token window and 4 characters per token. User and plugin skills are not visible to a project lint. The first skill (sorted) reports it once.
**Fix**: Manual
**Source**: code.claude.com/docs/en/skills, code.claude.com/docs/en/settings-reference

<a id="cc-sk-027"></a>
### CC-SK-027 [LOW] Legacy Custom Command File
**Requirement**: New commands SHOULD be skills. Vendor text: "a Markdown file in `.claude/commands/` is the older format and still works. It supports the same frontmatter except `name` and `paths`. To find the name you type to invoke it, see How a skill gets its command name. Prefer a skill for new work, since skills also support supporting files." (skills, "Choose where skills load")
**Detection**: every `.claude/commands/**/*.md` file (a new file type) gets one migration note (info); when it sets `name` or `paths`, the note says those fields have no effect. Command files get no other skill rules: they are a legacy form the current release still loads.
**Fix**: Manual - move the file to `.claude/skills/<name>/SKILL.md`. For a nested command such as `frontend/component.md`, explain that `/frontend:component` becomes `/component` and callers need updating.
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-028"></a>
### CC-SK-028 [MEDIUM] Injected Command Not Run
**Requirement**: `!` command injection SHOULD use a form Claude Code runs. Vendor text: "The inline form is only recognized when `!` appears at the start of a line or immediately after whitespace. If `!` follows another character, as in `` KEY=!`cmd` ``, the placeholder is left as literal text and the command does not run." and "`No shell command in <name> was run` means one of its shell commands contains a character the tool doesn't accept. To find and remove the character, see the error reference." (skills, "Inject dynamic context"; the error reference spells the message "No shell command in <name> was run, because the <tool> tool does not accept one of them". agnix checks the control-character subset of the rejected set: a raw control character other than tab or newline, so none of the file's commands runs.)
**Detection**: in prose (outside code spans and fences), `` !` `` preceded by a non-whitespace character on the same line; and a control character other than tab, newline or carriage return inside a recognized inline command or closed executable ```` ```! ```` block. Explicit `shell: powershell` also refuses U+FEFF and U+180E. Control characters in frontmatter, surrounding prose and ordinary code examples do not trigger this rule.
**Fix**: Manual
**Source**: code.claude.com/docs/en/skills

<a id="cc-sk-030"></a>
### CC-SK-030 [LOW] Skill Name Uses a Reserved Word
**Requirement**: A skill that may be uploaded SHOULD avoid the reserved words. Vendor text: "`name`: Maximum 64 characters, lowercase letters/numbers/hyphens only, no XML tags, no reserved words (`anthropic`, `claude`)" (Claude API skills guide, "Limits and constraints")
**Detection**: the skill name (frontmatter `name`, or the directory name) contains `claude` or `anthropic` (info). Claude Code itself loads these skills, so this is a note for skills that may be uploaded to claude.ai or the Claude API.
**Fix**: Manual
**Source**: platform.claude.com/docs/en/build-with-claude/skills-guide, platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices

<a id="cc-sk-031"></a>
### CC-SK-031 [LOW] XML Tag in Skill Name or Description
**Requirement**: A skill that may be uploaded SHOULD keep XML tags out of its name and description. Vendor text: "`description`: Maximum 1,024 characters, non-empty, no XML tags" (Claude API skills guide, "Limits and constraints")
**Detection**: a tag-shaped `<name>`, `<name attr="...">` or `</name>` in `name` or `description` (info). `a < b` comparisons and prose placeholders such as `<the problem, stated in full>` are not tags.
**Fix**: Manual
**Source**: platform.claude.com/docs/en/build-with-claude/skills-guide

<a id="cc-sk-032"></a>
### CC-SK-032 [LOW] Skill Description Not in Third Person
**Requirement**: Skill descriptions SHOULD be written in the third person. Vendor text: "Always write in third person. The description is injected into the system prompt, and inconsistent point-of-view can cause discovery problems." (agent skills best practices, "Writing effective descriptions")
**Detection**: the description starts with `I `, `I'm `, `I'll `, `I can `, `I will `, `I help `, `You can `, `You should `, `This skill helps you` or `Lets you ` (info). English-only heuristic.
**Fix**: Manual
**Source**: platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices

<a id="cc-sk-033"></a>
### CC-SK-033 [LOW] Vague Skill Name
**Requirement**: Skill names SHOULD say what the skill does. Vendor text: "Vague names: `helper`, `utils`, `tools`" and "Overly generic: `documents`, `data`, `files`" (agent skills best practices, "Naming conventions")
**Detection**: the skill name (last segment) is one of helper, helpers, util, utils, tool, tools, document, documents, data, file, files (info)
**Fix**: Manual
**Source**: platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices

<a id="cc-sk-034"></a>
### CC-SK-034 [LOW] Long Reference File Without Table of Contents
**Requirement**: Long bundled reference files SHOULD start with a table of contents. Vendor text: "For large reference files (>300 lines), include a table of contents" (skill-creator) and "For reference files longer than 100 lines, include a table of contents at the top." (agent skills best practices). agnix uses the skill-creator's 300 lines to keep the check quiet.
**Detection**: a `.md` file inside the skill directory that SKILL.md links to (Markdown link or `references/...` mention), longer than 300 lines, with no "Contents" or "Table of contents" heading and fewer than three `](#` anchor links in its first 40 lines. Reported on the reference file (info).
**Fix**: Manual
**Source**: github.com/anthropics/skills/blob/main/skills/skill-creator/SKILL.md, platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices

<a id="cc-sk-035"></a>
### CC-SK-035 [HIGH] Injection Example Runs at Skill Load
**Requirement**: A skill body SHOULD NOT show the `!` injection syntax in a form Claude Code runs. Claude Code substitutes injection placeholders in the raw text and does not skip Markdown code, so an example inside a code span or a fenced block runs when the skill loads, and a failing example stops the skill from loading. The skills page describes the syntax ("The inline form is only recognized when `!` appears at the start of a line or immediately after whitespace") and does not say whether code is skipped; this rule rests on observed behavior. On Claude Code 2.1.336 (2026-12-04, agnix issue 1932) the inline form ran on a line inside a fenced block (info string `markdown`, and no info string) and inside a double-backtick code span padded with spaces, the ```` ```! ```` form ran inside an outer four-backtick fence, and an inline placeholder right after the opening backtick of a single-backtick span did not run.
**Detection**: a recognized inline placeholder (`!` at the start of a line or after whitespace, a backtick, a command, a closing backtick on the same line) that sits inside an inline code span, or on a line inside a fenced block whose info string starts with `markdown`, `md` or `mdx`; a ```` ```! ```` opener line inside another fenced block; and, anywhere in the body, a recognized inline placeholder whose command is a stand-in word (`command`, `cmd`, `<command>`, `<cmd>`, `...`, `…`, `your-command`, `your_command`, `shell-command`, case-insensitive). One error per occurrence. A real command in a fenced block with no info string or a non-Markdown language is not reported: wrapping injected output in a fence is a normal pattern. Placeholders Claude Code does not recognize belong to CC-SK-028.
**Fix**: Manual - move the documentation of the syntax to a reference file, which the preprocessor does not read, or write the example so that the `!` does not follow whitespace
**Source**: code.claude.com/docs/en/skills, github.com/agent-sh/agnix/issues/1932 (observed on Claude Code 2.1.336)

### CC-SK-036 [LOW] Tool Grant Without a Body Mention
**Requirement**: Keep only the tool grants a skill needs.
**Detection**: A Bash(cmd:*) command is absent from shell fences and inline code, or a bare built-in tool name is missing from the body. Skips delegated skills, PowerShell and MCP. This heuristic does not follow scripts or references.
**Fix**: Review the grant before removing it.
**Source**: https://code.claude.com/docs/en/skills

<a id="cc-set-001"></a>
### CC-SET-001 [MEDIUM] Invalid prUrlTemplate Setting
**Requirement**: `prUrlTemplate` in `.claude/settings.json` (and `.local.json`/`managed-settings.json`) SHOULD be a non-empty string containing at least one of the documented placeholders: `{host}`, `{owner}`, `{repo}`, `{number}`, `{url}`. A template with no placeholder will render the same static URL for every PR badge.
**Detection**: Parse settings.json; look up top-level `prUrlTemplate`; flag (error) non-string types and empty strings, flag (warning) strings that substring-match none of the documented placeholders.
**Fix**: Manual - set `prUrlTemplate` to a URL template like `https://reviews.example.com/{owner}/{repo}/pull/{number}`
**Source**: code.claude.com/docs/en/settings (added in Claude Code v2.1.119)

<a id="cc-set-002"></a>
### CC-SET-002 [MEDIUM] Non-boolean channelsEnabled Setting
**Requirement**: `channelsEnabled` MUST be a boolean when present (Claude Code 2.1.128+). Its Scope is `Managed`. Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead. A quoted `"true"` or numeric value leaves Channels silently disabled - same footgun shape as CC-MCP-004 `alwaysLoad`.
**Detection**: Parse settings.json; look up top-level `channelsEnabled`; flag (warning) string / number / array / object values. Explicit `false` and `null` are not flagged.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.128 (introduced `--channels` support for console API-key auth; console orgs with managed settings must opt in via `channelsEnabled: true`), code.claude.com/docs/en/settings-reference

<a id="cc-set-003"></a>
### CC-SET-003 [MEDIUM] Invalid worktree.baseRef Value
**Requirement**: `worktree.baseRef` in `.claude/settings.json` / `.local.json` / `managed-settings.json` MUST be one of the strings `"fresh"` or `"head"` when present (Claude Code 2.1.133+). `"fresh"` branches from `origin/<default>` (the v2.1.133 default); `"head"` branches from local `HEAD` (the pre-v2.1.133 `EnterWorktree` behavior). Any other value silently falls back to the default.
**Detection**: Parse settings.json; walk `worktree.baseRef`; flag (warning) non-string types and strings that don't match the `{fresh, head}` enum. Case-sensitive. `null` values and absent keys are not flagged.
**Fix**: Manual - set `worktree.baseRef` to `"fresh"` or `"head"`.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.133 (added `worktree.baseRef` setting; default changed back to `fresh` from the `head` behavior that shipped in v2.1.128)

<a id="cc-set-004"></a>
### CC-SET-004 [MEDIUM] Invalid Sandbox Path Setting
**Requirement**: `sandbox.bwrapPath` and `sandbox.socatPath` MUST be non-empty strings when present (Claude Code 2.1.133+, Linux/WSL only). Their Scope is `Managed`: "Claude Code reads it only from managed settings so that a user, project, or local file can't point the sandbox at a different binary." Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead. These override the default bubblewrap / socat binary lookup; an empty string or non-string value means Claude Code cannot locate the sandbox helper.
**Detection**: Parse settings.json; walk `sandbox.bwrapPath` and `sandbox.socatPath`; flag (warning) empty strings and non-string types independently (both fields fire their own diagnostic when wrong). `null` values and absent keys are not flagged. Path existence is NOT checked (agnix validates files, not filesystem state).
**Fix**: Manual - set the field to an absolute path string, or remove it to use Claude Code's default lookup.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.133 (added `sandbox.bwrapPath` and `sandbox.socatPath` managed settings for Linux/WSL), code.claude.com/docs/en/settings-reference

<a id="cc-set-005"></a>
### CC-SET-005 [MEDIUM] Invalid parentSettingsBehavior Value
**Requirement**: `parentSettingsBehavior` (Scope `Managed`; in other files CC-SET-034 reports it) MUST be one of the strings `"first-wins"` or `"merge"` when present (Claude Code 2.1.133+). `"first-wins"` preserves existing behavior; `"merge"` opts SDK `managedSettings` (the parent tier) into the policy merge.
**Detection**: Parse settings.json; look up top-level `parentSettingsBehavior`; flag (warning) non-string types and strings that don't match the `{first-wins, merge}` enum. Case-sensitive. `null` values and absent keys are not flagged.
**Fix**: Manual - set `parentSettingsBehavior` to `"first-wins"` or `"merge"`.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.133 (added `parentSettingsBehavior` admin-tier key), code.claude.com/docs/en/settings-reference

<a id="cc-set-006"></a>
### CC-SET-006 [MEDIUM] Non-boolean disableBundledSkills Setting
**Requirement**: `disableBundledSkills` in `.claude/settings.json` / `.local.json` / `managed-settings.json` MUST be a boolean when present (Claude Code 2.1.169+). `true` hides the bundled skills, workflows, and built-in slash commands from the model; equivalent to setting the `CLAUDE_CODE_DISABLE_BUNDLED_SKILLS` environment variable to `1`. Only strict `true`/`false` is documented - a quoted `"true"` or a truthy number is not a documented opt-in (same footgun shape as CC-SET-002).
**Detection**: Parse settings.json; look up top-level `disableBundledSkills`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.169 (added `disableBundledSkills`), code.claude.com/docs/en/settings

<a id="cc-set-007"></a>
### CC-SET-007 [MEDIUM] Non-boolean enforceAvailableModels Setting
**Requirement**: `enforceAvailableModels` in `.claude/settings.json` / `.local.json` / `managed-settings.json` MUST be a boolean when present (Claude Code 2.1.175+). `true` enforces the managed `availableModels` allowlist for users; only strict `true`/`false` is documented.
**Detection**: Parse settings.json; look up top-level `enforceAvailableModels`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.175 (added `enforceAvailableModels`), code.claude.com/docs/en/settings

<a id="cc-set-008"></a>
### CC-SET-008 [MEDIUM] Non-boolean sandbox.allowAppleEvents Setting
**Requirement**: `sandbox.allowAppleEvents` MUST be a boolean when present (Claude Code 2.1.181+). Its Scope is `User or managed` ("Project settings cannot enable it"). Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead. `true` opts macOS sandboxed commands into sending Apple Events; only strict `true`/`false` is documented.
**Detection**: Parse settings.json; walk `sandbox.allowAppleEvents`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged. Non-object `sandbox` values are ignored by this rule to avoid conflating shape errors with the specific boolean opt-in.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.181 (added `sandbox.allowAppleEvents`), code.claude.com/docs/en/settings, code.claude.com/docs/en/settings-reference

<a id="cc-set-009"></a>
### CC-SET-009 [MEDIUM] Non-boolean attribution.sessionUrl Setting
**Requirement**: `attribution.sessionUrl` in `.claude/settings.json` / `.local.json` / `managed-settings.json` MUST be a boolean when present (Claude Code 2.1.183+). `true` keeps the default claude.ai session link in commits and PR descriptions created from web or Remote Control sessions; `false` omits it. Only strict `true`/`false` is documented.
**Detection**: Parse settings.json; walk `attribution.sessionUrl`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged. Non-object `attribution` values are ignored by this rule to avoid conflating container shape errors with the specific boolean toggle.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.183 (added `attribution.sessionUrl`), code.claude.com/docs/en/settings

<a id="cc-set-010"></a>
### CC-SET-010 [MEDIUM] Invalid teammateMode Setting
**Requirement**: `teammateMode` in `.claude/settings.json` / `.local.json` / `managed-settings.json` MUST be one of `"in-process"`, `"auto"`, `"tmux"`, or `"iterm2"` when present (Claude Code 2.1.186+). Invalid strings silently fall back to default behavior in practice, so typos can launch teammates in an unexpected display mode.
**Detection**: Parse settings.json; look up top-level `teammateMode`; flag (warning) non-string types and strings outside the documented enum. Case-sensitive. `null` values and absent keys are not flagged.
**Fix**: Manual - set `teammateMode` to `"in-process"`, `"auto"`, `"tmux"`, or `"iterm2"`.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.186 (added `iterm2` teammate mode), code.claude.com/docs/en/settings, code.claude.com/docs/en/agent-teams

<a id="cc-set-011"></a>
### CC-SET-011 [MEDIUM] Non-boolean respondToBashCommands Setting
**Requirement**: `respondToBashCommands` in `.claude/settings.json` / `.local.json` / `managed-settings.json` MUST be a boolean when present (Claude Code 2.1.186+). `false` keeps `!` bash command output context-only; only strict `true`/`false` is documented.
**Detection**: Parse settings.json; look up top-level `respondToBashCommands`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.186 (added `respondToBashCommands`)

<a id="cc-set-012"></a>
### CC-SET-012 [MEDIUM] Invalid sandbox.credentials Setting
**Requirement**: `sandbox.credentials` MUST be an object with optional `files` and `envVars` arrays when present (Claude Code 2.1.187+). Each entry MUST use `mode: "deny"` or `mode: "mask"`; environment-variable masking was added in 2.1.199 and file masking in 2.1.221. Claude Code 2.1.224 added structured environment extraction, JWT-aware `decode: "jwt"` with non-empty `maskClaims`, `awsPairs`, and `sigv4` policies. File entries require a non-empty string `path`; environment entries require a shell-compatible variable `name`. Masked `extract` patterns require a valid ECMAScript regex with a credential capture group. Environment entries cannot combine `extract` and `decode`, and decoded environment variables only accept `onExtractNoMatch: "warn"`. `awsPairs` entries require non-empty `accessKeyIdVar` and `secretAccessKeyVar` strings with an optional non-empty `sessionTokenVar`; every variable name MUST be unique across every credential slot and pair. `sigv4` accepts only `streaming`, `presigned`, and `sigv4a` keys with `deny` or `passthrough` values. When `awsPairs` or `sigv4` is configured, `sandbox.network.tlsTerminate` MUST be an object so Claude Code can inspect and re-sign AWS requests. AWS re-signing options MUST be placed in user settings, managed settings, or a `--settings` file because Claude Code ignores them in project-level `.claude/settings.json` and `.claude/settings.local.json`. Claude Code accepts but ignores mask-only fields on `deny` entries. Top-level `allowPlaintextInject`, when present, MUST be boolean.
**Detection**: Parse settings.json; walk `sandbox.credentials`; validate the container and arrays, required target fields, supported modes, environment-variable names, mask-only constraints, optional field types and enums, ECMAScript regex syntax and capture-group presence, JWT decode and claim-mask combinations, AWS credential-pair fields and variable-name uniqueness, SigV4 policies, the AWS re-signing TLS-termination prerequisite, injection host arrays, and `allowPlaintextInject`. Skip mask-only optional-field validation for `deny` entries to match Claude Code preprocessing. Treat repository `.claude/settings.json` and `.claude/settings.local.json` as project scope; exempt an absolute home-directory `~/.claude/settings.json` and dispatch managed settings from `.claude/managed-settings.json`, the documented macOS, Linux/WSL, and Windows system `managed-settings.json` paths, and their non-hidden `managed-settings.d/*.json` drop-ins.
**Fix**: Manual - use a valid `deny` or `mask` entry shape for the credential target, or remove the invalid entry or option. `allowPlaintextInject`, `awsPairs` and `sigv4` have Scope `User or managed`; in project and local files CC-SET-034 reports them and their shape is not checked.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.187 (added `sandbox.credentials`), github.com/anthropics/claude-code/releases/tag/v2.1.199 (added environment-variable masking), github.com/anthropics/claude-code/releases/tag/v2.1.221 (added file masking), github.com/anthropics/claude-code/releases/tag/v2.1.224 (added structured environment, JWT, and AWS masking), code.claude.com/docs/en/settings, code.claude.com/docs/en/sandboxing, code.claude.com/docs/en/settings-reference

<a id="cc-set-013"></a>
### CC-SET-013 [MEDIUM] Non-boolean autoMode.classifyAllShell Setting
**Requirement**: `autoMode.classifyAllShell` MUST be a boolean when present (Claude Code 2.1.193+). `autoMode` has Scope `User or managed`: "The classifier doesn't read `autoMode` from project settings in `.claude/settings.json` or `.claude/settings.local.json`." Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead. `true` routes all Bash/PowerShell commands through the auto-mode classifier; only strict `true`/`false` is documented.
**Detection**: Parse settings.json; walk `autoMode.classifyAllShell`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged. Non-object `autoMode` values are ignored by this rule to avoid conflating container shape errors with the specific boolean toggle.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.193 (added `autoMode.classifyAllShell`), code.claude.com/docs/en/settings-reference

<a id="cc-set-016"></a>
### CC-SET-016 [MEDIUM] File Path Rule Never Consulted
**Requirement**: File path rules MUST use `Edit(path)` or `Read(path)`: "Claude Code checks file permissions against `Edit(path)` and `Read(path)` rules only. If you write a path rule for `Write`, `NotebookEdit`, `Glob`, or the legacy `MultiEdit` tool instead, Claude Code accepts the rule but never consults it". A deny or ask rule of that form protects nothing, so it is reported as an error; an allow rule as a warning. Bare tool names (`"Write"`) are fine: "Claude Code doesn't warn about a tool-name rule with no path".
**Detection**: Walk `permissions.allow`, `permissions.deny` and `permissions.ask` in Claude settings files; flag `Write(...)`, `NotebookEdit(...)`, `MultiEdit(...)` and `Glob(...)` with a non-empty path. The diagnostic points at the array entry.
**Fix**: [AUTO-FIX, unsafe] Replace the entry with `Edit(path)` (Write, NotebookEdit, MultiEdit) or `Read(path)` (Glob). The rule starts being enforced, so the permissions change.
**Source**: code.claude.com/docs/en/permissions ("Read and Edit"), code.claude.com/docs/en/errors ("Is not matched by file permission checks")

<a id="cc-set-017"></a>
### CC-SET-017 [MEDIUM] Non-boolean sandbox.filesystem.disabled Setting
**Requirement**: `sandbox.filesystem.disabled` MUST be a boolean when present (Claude Code 2.1.216+). Its Scope is `User or managed`. Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead. `true` disables filesystem isolation while preserving network isolation; only strict `true` / `false` is accepted.
**Detection**: Parse settings.json; walk `sandbox.filesystem.disabled`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged. Non-object `sandbox` or `filesystem` values are ignored by this rule to avoid conflating container shape errors with the boolean toggle.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.216, code.claude.com/docs/en/sandboxing, code.claude.com/docs/en/settings-reference

<a id="cc-set-018"></a>
### CC-SET-018 [MEDIUM] Non-boolean emojiCompletionEnabled Setting
**Requirement**: `emojiCompletionEnabled` in `.claude/settings.json` / `.local.json` / `managed-settings.json` MUST be a boolean when present (Claude Code 2.1.217+). The setting controls named emoji completion and accepts only strict `true` / `false` values.
**Detection**: Parse settings.json; look up top-level `emojiCompletionEnabled`; flag (warning) non-boolean types (string, number, array, object). `null` values and absent keys are not flagged.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.217, code.claude.com/docs/en/settings

<a id="cc-set-019"></a>
### CC-SET-019 [MEDIUM] Non-boolean sandbox.network.strictAllowlist Setting
**Requirement**: `sandbox.network.strictAllowlist` MUST be a boolean when present in Claude Code 2.1.219+. Its Scope is `User or managed` ("A repository can't turn it on or off"). Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead.
**Detection**: Parse settings JSON and flag non-boolean, non-null `sandbox.network.strictAllowlist` values
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.219, code.claude.com/docs/en/sandboxing, code.claude.com/docs/en/settings-reference

<a id="cc-set-020"></a>
### CC-SET-020 [MEDIUM] Invalid workflowSizeGuideline Setting
**Requirement**: `workflowSizeGuideline` MUST be `unrestricted`, `small`, `medium`, or `large` when present in Claude Code 2.1.219+
**Detection**: Parse settings JSON and flag non-string values or strings outside the documented enum
**Fix**: Manual - choose one of the four documented values
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.219, code.claude.com/docs/en/settings

<a id="cc-set-022"></a>
### CC-SET-022 [MEDIUM] Invalid crossSessionInbound Setting
**Requirement**: `crossSessionInbound` MUST be `accept`, `hold`, or `refuse` when present in Claude Code 2.1.224+
**Detection**: Parse settings JSON and flag non-string values or strings outside the documented enum
**Fix**: Manual - choose one of the three documented values
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.224, code.claude.com/docs/en/settings, code.claude.com/docs/en/cross-session-messaging

<a id="cc-set-023"></a>
### CC-SET-023 [MEDIUM] Invalid dialogExpiry Setting
**Requirement**: `dialogExpiry` MUST be `60s`, `5m`, `10m`, or `never` when present in Claude Code 2.1.224+. Its Scope is `User or managed`. Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead.
**Detection**: Parse settings JSON and flag non-string values or strings outside the documented enum
**Fix**: Manual - choose one of the four documented values
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.224, code.claude.com/docs/en/settings, code.claude.com/docs/en/settings-reference

<a id="cc-set-025"></a>
### CC-SET-025 [MEDIUM] Invalid modelPicker Setting
**Requirement**: `modelPicker` (Scope `User or managed`: "ignores it in project and local settings"; CC-SET-034 reports it there) MUST be an object with an `options` array. Each option MUST be an object with a non-empty string `model`; optional `label` and `description` fields MUST be strings, and optional `replaceBuiltInOptions` MUST be boolean.
**Detection**: In user and managed settings, parse settings JSON and flag non-object values, a missing or non-array `options`, malformed option rows, or a non-boolean `replaceBuiltInOptions`.
**Fix**: Manual - use the documented object and option-row shape.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.243, code.claude.com/docs/en/settings-reference#modelpicker

<a id="cc-set-026"></a>
### CC-SET-026 [MEDIUM] Invalid promptCacheTtl Setting
**Requirement**: `promptCacheTtl` MUST be `5m` or `1h` when present in Claude Code 2.1.242+.
**Detection**: Parse settings JSON and flag non-string values or strings outside the documented enum.
**Fix**: Manual - choose `5m` or `1h`.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.243, code.claude.com/docs/en/settings-reference#promptcachettl

<a id="cc-set-027"></a>
### CC-SET-027 [MEDIUM] Invalid subagentPromptCacheTtl Setting
**Requirement**: `subagentPromptCacheTtl` MUST be `5m` or `1h` when present in Claude Code 2.1.242+.
**Detection**: Parse settings JSON and flag non-string values or strings outside the documented enum.
**Fix**: Manual - choose `5m` or `1h`.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.243, code.claude.com/docs/en/settings-reference#subagentpromptcachettl

<a id="cc-set-028"></a>

### CC-SET-028 [MEDIUM] Invalid feedbackDrafts Setting
**Requirement**: `feedbackDrafts` MUST be the string `notify`, `quiet`, or `off` when present in Claude Code 2.1.247+. It is a string enum, not a boolean; `off` removes the SendFeedback tool. Its Scope is `User or managed`. Checked only where Claude Code reads the key; in other files CC-SET-034 reports it instead.
**Detection**: Parse settings JSON and flag non-string values or strings outside the documented enum.
**Fix**: Manual - choose `notify`, `quiet`, or `off`.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.247, code.claude.com/docs/en/settings-reference#feedbackdrafts

<a id="cc-set-029"></a>

### CC-SET-029 [MEDIUM] Invalid spinnerTipsOverride Shape
**Requirement**: `spinnerTipsOverride` MUST be an object limited to `tips`, `tipsFile`, `label`, and `excludeDefault`. Each `tips` entry is a plain string or an object with a required `id` (up to 64 letters, digits, `.`, `_`, `-`) and `text` (up to 500 characters), plus optional `cooldownSessions` (0-1000) and `priority` (-10-10). A plain string is read as a tip whose text is the string itself, so it MUST satisfy the same non-empty, 500-character limit. `tipsFile` MUST be absolute or `~/`-rooted, and `label` at most 40 characters.
**Detection**: Parse settings JSON, then check the object's fields and each tip entry against the documented shape and limits.
**Fix**: Manual - Claude Code drops an invalid tip with a debug warning instead of reporting it, so the tip is simply never shown.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.247, code.claude.com/docs/en/settings-reference#spinnertipsoverride

<a id="cc-set-030"></a>

### CC-SET-030 [HIGH] Local Command in managedMcpServers
**Requirement**: Every `managedMcpServers` entry MUST describe a remote HTTP or SSE server. Claude Code 2.1.259+ skips entries that name a local command, including entries with `command` or `type: "stdio"`. The key has Scope `Managed` ("Claude Code drops the key with a warning in user, project, and local settings"); CC-SET-034 reports it there.
**Detection**: Parse settings JSON, require `managedMcpServers` and its named entries to be objects, and flag command-based or explicitly stdio entries.
**Fix**: Manual - provide the server through HTTP or SSE with a URL. Use another supported deployment mechanism for local stdio servers.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.259, code.claude.com/docs/en/settings-reference

<a id="cc-set-031"></a>

### CC-SET-031 [MEDIUM] Invalid maxEffortLevel Setting
**Requirement**: `maxEffortLevel`, both at the top level and inside a `modelSettings` entry, MUST be one of `low`, `medium`, `high`, `xhigh`, or `max` in Claude Code 2.1.267+ when non-null. A `null` value is treated as unset. The `max` value explicitly removes the cap for that settings source.
**Detection**: Parse settings JSON and flag non-string caps or strings outside the documented enum at either supported location.
**Fix**: Manual - choose `low`, `medium`, `high`, `xhigh`, or `max`.
**Source**: code.claude.com/docs/en/settings-reference#maxeffortlevel, github.com/anthropics/claude-code/releases/tag/v2.1.267

<a id="cc-set-033"></a>
### CC-SET-033 [MEDIUM] Idle Compaction Not Boolean
**Requirement**: `idleCompaction` MUST be a strict boolean when present. Claude Code 2.1.290 added idle compaction with the `"idleCompaction": false` settings.json opt-out (v2.1.299 release notes); a quoted `"false"` or truthy number silently keeps idle compaction enabled.
**Detection**: Parse settings JSON and flag a non-boolean, non-null `idleCompaction` value.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.299

<a id="cc-set-034"></a>
### CC-SET-034 [MEDIUM] Settings Key Ignored at This Scope
[Claude Code v2.1.352](https://github.com/anthropics/claude-code/releases/tag/v2.1.352) adds `pluginRedirects` as a managed setting. The 2026-12-23 index adds managed-only `allowMobileSimulatorToolsOutsideSandbox`, which the desktop app reads, and the global config key `showNotificationPreviews` (requires v2.1.348).

**Requirement**: A settings key MUST be set in a file Claude Code reads it from: "**Claude Code ignores the key in a repository file.** Look for `User, local, or managed`, `User or managed`, `User`, `Managed`, or `Global config` in the Scope column of the settings index." Value-level exceptions from the Scope lines: "`auto` and `bypassPermissions` don't take effect from project or local settings"; for `remoteControlAtStartup` "a project or local `true` is ignored"; for `bashEditDiffEnabled` "a `true` in a repository's `.claude/settings.json` or `.claude/settings.local.json` can't turn the recording on"; for `sandbox.allowNestedUserNamespaces` "Claude Code ignores a `true` in a project's `.claude/settings.json` or `.claude/settings.local.json`. ... A `false` counts from any file". For `env`: "Project and local settings can't set variables that a checked-out repository shouldn't control ... Claude Code drops each one, apart from a few values that turn telemetry off", and some variables are "ignored from every file".
[Claude Code v2.1.347](https://github.com/anthropics/claude-code/releases/tag/v2.1.347) adds managed-only `inferenceIdpOidc`. The 2026-12-16 index also lists managed-only `allowNestedModelAccessUnderForceLogin` (requires v2.1.327). [Claude Code v2.1.346](https://github.com/anthropics/claude-code/releases/tag/v2.1.346) adds user-or-managed `sandbox.allowNewRepositories`. [Claude Code v2.1.345](https://github.com/anthropics/claude-code/releases/tag/v2.1.345) adds managed-only `permissions.webFetchAllowRulesSkipAsk` and `sandbox.allowManagedExcludedCommandsOnly`. The v2.1.341 keys `customHeadersHelper` and `sandbox.credentials.preset` are user or managed.
**Detection**: A table built from the settings-reference index (read 2026-12-23, 265 keys; it includes the managed-only `disableWindowsBashCommandSplit` named in the v2.1.335 notes and `allowedAdminConsoleOrgUUIDs` from v2.1.336). `Managed` keys are reported outside managed settings; `User or managed` keys in `.claude/settings.json` and `.claude/settings.local.json`; `User, local, or managed` keys in `.claude/settings.json`; `User` keys outside `~/.claude/settings.json`; `Global config` keys in every settings file. A key covers its children (one finding for `autoMode`). `autoContinueAtUsageLimit` is not reported, since a project value "turns the feature off rather than being ignored". The documented `env` variables are reported in project and local files (the `OTEL_*_EXPORTER=none` and `OTEL_LOG_*=0` off values excepted), among them `OTEL_RESOURCE_INCLUDE_HOST`, the claude.ai sign-in variables (`CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_OAUTH_REFRESH_TOKEN`, `CLAUDE_CODE_OAUTH_SCOPES`) and every `CLAUDE_AX_*` variable, and the launch-only variables in every file (`CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR` from v2.1.337 is one). Partial scopes in project and local files: `sandbox.credentials` `mask` entries ("Claude Code honors `mask` entries, `allowPlaintextInject`, `awsPairs`, and `sigv4` only from user settings, managed settings, and the `--settings` flag"), `spinnerTipsOverride` tip objects, `tipsFile`, `label` and `excludeDefault` ("from project and local settings it reads plain string tips only"), and a self-hosted `ccpool_` `remote.defaultEnvironmentId`. Type checks (CC-SET-002, 004, 005, 008, 012, 013, 017, 019, 023, 025, 028, 030) skip the keys this rule reports.
**Fix**: Manual - move the key to a file that reads it, or remove it
**Source**: code.claude.com/docs/en/settings ("A committed key doesn't reach teammates"), code.claude.com/docs/en/settings-reference ("Settings index", "Variables Claude Code ignores in `env`"), github.com/anthropics/claude-code/releases/tag/v2.1.335, github.com/anthropics/claude-code/releases/tag/v2.1.336, github.com/anthropics/claude-code/releases/tag/v2.1.337, github.com/anthropics/claude-code/releases/tag/v2.1.346, github.com/anthropics/claude-code/releases/tag/v2.1.347

<a id="cc-set-035"></a>
### CC-SET-035 [HIGH] Ineffective Permission Rule Syntax
**Requirement**: Permission rules MUST use a form Claude Code applies. Skipped or ignored (error): a rule that is not `Tool` or `Tool(content)`; an MCP specifier except for `deny` and `ask` parameter rules like `mcp__github__create_pull_request(repo:acme*)` from [v2.1.352](https://github.com/anthropics/claude-code/releases/tag/v2.1.352); a parameter rule on a primary field, such as `Bash(command:rm *)`; an unanchored allow glob such as `B*` or `mcp__*`. Read differently (warning): "The `:*` form is only recognized at the end of a pattern"; a `*` before the subcommand of a Bash allow rule ("Put the `*` after the subcommand"); "A pattern like `/Users/alice/file` isn't an absolute path"; "A deny or ask rule whose tool name matches no known tool produces a startup warning".
**Detection**: Each entry of `permissions.allow`, `permissions.deny` and `permissions.ask`. The subcommand check covers programs with subcommands (git, npm, docker, kubectl and similar). The single-slash check covers Read and Edit paths whose first segment is an absolute root (`Users`, `home`, `etc`, `tmp`, a drive letter). The tool-name check exempts names with `_` or `*` and removed tools such as `TaskOutput`, as Claude Code does.
**Fix**: Manual - rewrite the rule as the message describes
**Source**: code.claude.com/docs/en/permissions ("Permission rule syntax", "Wildcard patterns", "Tool name wildcards", "Read and Edit"), code.claude.com/docs/en/errors ("Malformed Tool(content) rule", "Has a wildcard before the rest of the command")

<a id="cc-set-036"></a>
### CC-SET-036 [MEDIUM] Broad Code-Execution Allow Rule
**Requirement**: Allow rules SHOULD NOT approve arbitrary code execution: "On entering auto mode, broad allow rules that grant arbitrary code execution are dropped: Blanket `Bash(*)` or `PowerShell(*)`; Wildcarded interpreters like `Bash(python*)`; Package-manager run commands; `Agent` allow rules; `Monitor` allow rules". For environment runners: "a rule like `Bash(devbox run *)` matches whatever comes after `run`, including `devbox run rm -rf .`".
**Detection**: In `permissions.allow`: bare `Bash`/`PowerShell` or `(*)`; a `*` in the program position; interpreters (python, node, bash, sh, ruby, perl and similar) with a wildcard; runners (devbox run, docker exec, mise exec, direnv exec, npx, uvx, pnpm dlx and similar) or bare package managers followed by `*` (warning). Package-manager run commands such as `Bash(npm run *)`, and bare `Agent` or `Monitor`, are info: the permissions page itself uses `Bash(npm run *)` as an example, and auto mode drops them. Findings in `~/.claude/settings.json` are info.
**Fix**: Manual - allow the specific command, such as `Bash(npm run test)` or `Bash(devbox run npm test)`
**Source**: code.claude.com/docs/en/permission-modes ("How auto mode evaluates actions"), code.claude.com/docs/en/permissions ("Wrappers")

<a id="cc-set-037"></a>
### CC-SET-037 [MEDIUM] Sandbox Weakened by Repository Settings
**Requirement**: A repository's shared settings SHOULD NOT weaken the sandbox: "A repository's `.claude/settings.json` can too, unless the sandbox is admin-required. Each one weakens the sandbox" (`enableWeakerNestedSandbox`, `enableWeakerNetworkIsolation`, `network.allowAllUnixSockets`, `network.allowLocalBinding`). "allowing access to `/var/run/docker.sock` effectively grants access to the host system through the Docker socket." "An excluded command runs with your full access. A broad entry such as `docker *` covers everything that tool can do." "Allowing writes to directories containing executables in `$PATH`, system configuration directories, or user shell configuration files such as `.bashrc` or `.zshrc` can lead to code execution".
**Detection**: In `.claude/settings.json`: the four flags set to `true`; `network.allowUnixSockets` entries naming `docker.sock`; `excludedCommands` entries whose wildcard can be the code that runs, written as ` *` or `:*`: an interpreter's script or inline code (`bash`, `python3 *`, `bash -c *`, `node --eval *`; `python3 tools/release.py *` is not flagged), a tool that runs files or containers (`docker *`, `docker run *`, `make *`, `npm run *`, `uv run *`), a launcher whose command is free or is itself such a program (`npx *`, `npx tsx *`; `npx prettier *` is not flagged), a wildcard in a project path (`./scripts/*`), whatever the program's path, case or version suffix (`/bin/bash *`, `python3.12 *`) and behind `env`, `timeout`, `nohup` and the like; `filesystem.allowWrite` entries for `/`, `~`, `/home`, `/Users`, shell startup files, `$PATH` directories, `/etc`, login items (`~/Library/LaunchAgents`, `~/.config/systemd`, `~/.config/autostart`), configuration that names a command to run (`~/.ssh` except `known_hosts`, `~/.gitconfig`, `~/.config/git`, `~/.npmrc`, `~/.gnupg`) and coding agents' own directories (`~/.claude`, `~/.codex`, `~/.cursor`, `~/.gemini`, `~/.kiro`, `~/.config/opencode`), also when the entry lies inside one of them, contains one (`~/.config`, `/usr`), covers one with a wildcard (`~/.z*`), or writes the home directory as `/home/<user>` or `/Users/<user>`
**Fix**: Manual - remove the setting from the shared file, or narrow it
**Source**: code.claude.com/docs/en/sandboxing ("Keep developers from widening the policy", "Run commands outside the sandbox with `excludedCommands`", "Security limitations"), code.claude.com/docs/en/settings-reference (`sandbox.excludedCommands`, `sandbox.filesystem.allowWrite`, "Sandbox path prefixes"), code.claude.com/docs/en/sandbox-setup ("Run a program outside the sandbox")


<a id="cc-set-038"></a>
### CC-SET-038 [MEDIUM] .claudeignore Has No Effect
**Requirement**: Protect files with Read deny rules, not `.claudeignore`: "If your project has a `.claudeignore` file, it has no effect, so move its entries into `Read` deny rules."
**Detection**: Any `.claudeignore` file
**Fix**: Manual - move the entries into `permissions.deny` as `Read(...)` rules
**Source**: code.claude.com/docs/en/permissions ("Read and Edit")

<a id="cc-set-039"></a>
### CC-SET-039 [LOW] Secret Files Not Denied
**Requirement**: Best practice: deny reads of files that hold secrets. The `permissions.deny` entry says: "Use it for files that hold API keys, secrets, or environment values: Claude Code excludes matching files from file discovery and search results, denies reads of them, and blocks the Edit and Write tools on the matching paths."
**Detection**: For `.claude/settings.json`: the project root holds `.env`, `.env.*` (not `.example`, `.sample`, `.template`, `.dist`, `.defaults`), `*.pem`, `*.key` or a `secrets/` directory, and no `Read` deny rule (or `sandbox.filesystem.denyRead` entry) in `.claude/settings.json` or `.claude/settings.local.json` covers it
**Fix**: Manual - add `Read(./.env)`, `Read(./.env.*)` or `Read(./secrets/**)` deny rules
**Source**: code.claude.com/docs/en/settings-reference (`permissions.deny`), code.claude.com/docs/en/permissions

<a id="cc-set-040"></a>
### CC-SET-040 [MEDIUM] Memory Path Setting Cannot Match
**Requirement**: `claudeMdExcludes` patterns MUST be able to match an absolute path: "Patterns are matched against absolute file paths using glob syntax." `autoMemoryDirectory`: "The value must be an absolute path or start with `~/`."
**Detection**: `claudeMdExcludes` entries that are relative and start with a literal segment (not `/`, a drive letter, `~` or `*`); an `autoMemoryDirectory` that is neither absolute nor `~/`-prefixed
**Fix**: Manual - prefix the pattern with `**/` or write an absolute path
**Source**: code.claude.com/docs/en/memory ("Exclude specific CLAUDE.md files", "Storage location"), code.claude.com/docs/en/settings-reference

<a id="cc-set-041"></a>
### CC-SET-041 [MEDIUM] allowedAdminConsoleOrgUUIDs Ignored Beside forceLoginOrgUUID
**Requirement**: A managed source MUST NOT set `allowedAdminConsoleOrgUUIDs` together with `forceLoginOrgUUID`: "Claude Code ignores the key in HKCU, in server-managed settings, in `policyHelper` output, and in a source that also sets `forceLoginOrgUUID`." (settings reference, `allowedAdminConsoleOrgUUIDs`, Scope)
**Detection**: a managed settings file (`managed-settings.json` or a `managed-settings.d` fragment) that sets both keys to a value other than `null`. One file is one source; the two keys spread over separate drop-in fragments, the registry, an MDM profile or server-managed settings are not visible to agnix and are not compared. Outside managed settings CC-SET-034 already reports `allowedAdminConsoleOrgUUIDs`, so this rule stays silent there.
**Fix**: Manual - remove `forceLoginOrgUUID` from the source, or remove `allowedAdminConsoleOrgUUIDs`
**Source**: code.claude.com/docs/en/settings-reference

---

## PER-CLIENT SKILL RULES

<a id="cr-sk-001"></a>
### CR-SK-001 [MEDIUM] Cursor Skill Uses Unsupported Field
**Requirement**: Skills in `.cursor/skills/` SHOULD use only the frontmatter fields Cursor reads: the Agent Skills fields plus `disable-model-invocation`, `paths`, `icon`, `color` ("Frontmatter fields") and the legacy `globs` ("still accepted as a fallback for older skills"; CUR-023 notes it).
**Detection**: Top-level keys of the parsed frontmatter (unparseable frontmatter is left to AS-016). A field another skill client acts on is a warning; plain extra data (`version`, `tags`, `author`, ...) is info.
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data no skill client reads, unsafe for another client's field. Other values (lists, maps, multi-line scalars) are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping (the old fix deleted only the key line, leaving list items behind).
**Source**: cursor.com/docs/skills ("Frontmatter fields", "Scoping a skill to specific files")

<a id="cl-sk-001"></a>
### CL-SK-001 [MEDIUM] Cline Skill Uses Unsupported Field
**Requirement**: Skills in `.cline/skills/` and `.clinerules/skills/` SHOULD use only the frontmatter fields Cline reads: the Agent Skills fields plus boolean `disabled` and `enabled`, which the SDK loader reads (`parseSkillConfigFromMarkdown`).
**Detection**: Top-level keys of the parsed frontmatter (unparseable frontmatter is left to AS-016). A field another skill client acts on is a warning; plain extra data (`version`, `tags`, `author`, ...) is info.
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data no skill client reads, unsafe for another client's field. Other values (lists, maps, multi-line scalars) are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping (the old fix deleted only the key line, leaving list items behind).
**Source**: docs.cline.bot/customization/skills ("Skill Structure"); vendor code sdk/packages/core/src/extensions/config/user-instruction-config-loader.ts (`parseSkillConfigFromMarkdown`)

<a id="cp-sk-001"></a>
### CP-SK-001 [MEDIUM] Copilot Skill Uses Unsupported Field
**Requirement**: Skills in `.github/skills/` SHOULD use only the frontmatter fields GitHub Copilot reads: the Agent Skills fields, including `allowed-tools` ("In your `SKILL.md` frontmatter, you can use the `allowed-tools` field"), plus `argument-hint`, `user-invocable`, `disable-model-invocation` and `context` (VS Code agent skills).
**Detection**: Top-level keys of the parsed frontmatter (unparseable frontmatter is left to AS-016). A field another skill client acts on is a warning; plain extra data (`version`, `tags`, `author`, ...) is info.
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data no skill client reads, unsafe for another client's field. Other values (lists, maps, multi-line scalars) are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping (the old fix deleted only the key line, leaving list items behind).
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/add-skills, docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-skills, code.visualstudio.com/docs/agent-customization/agent-skills ("Header (required)")

<a id="cp-sk-002"></a>
### CP-SK-002 [MEDIUM] Copilot Skill Pre-approves shell or bash
**Requirement**: Copilot skills SHOULD NOT pre-approve terminal tools unless reviewed: "Only pre-approve the `shell` or `bash` tools if you have reviewed this skill and any referenced scripts, and you fully trust their source. ... When in doubt, omit `shell` and `bash` from `allowed-tools` so that Copilot must ask for your explicit confirmation before running terminal commands."
**Detection**: `allowed-tools` (string or list) names `shell` or `bash` in a skill Copilot loads: `.github/skills/` and `~/.copilot/skills/`, and `.agents/skills/` or `.claude/skills/` when the run targets Copilot (other tools read those folders too). Reported at the `allowed-tools` line.
**Fix**: Manual - remove the tool after reviewing the skill, or keep it for a trusted skill
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/add-skills ("Enabling a skill to run a script"), docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-skills

<a id="cx-sk-001"></a>
### CX-SK-001 [MEDIUM] Codex Skill Uses Unsupported Field
**Requirement**: Skills in `.codex/skills/` (and in `.agents/skills/` when Codex is the one selected tool that reads it) SHOULD use only the frontmatter fields Codex reads: the Agent Skills fields Codex's validator allows (`allowed_properties = {"name", "description", "license", "allowed-tools", "metadata"}`); the runtime ignores other keys. `compatibility` is reported as info without a fix: it is a spec field other clients read.
**Detection**: Top-level keys of the parsed frontmatter (unparseable frontmatter is left to AS-016). A field another skill client acts on is a warning; plain extra data (`version`, `tags`, `author`, ...) is info.
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data no skill client reads, unsafe for another client's field. Other values (lists, maps, multi-line scalars) are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping (the old fix deleted only the key line, leaving list items behind).
**Source**: learn.chatgpt.com/docs/build-skills, github.com/openai/codex (skill-creator scripts/quick_validate.py)

<a id="cx-sk-004"></a>
### CX-SK-004 [LOW] Skill Catalog Exceeds Codex Fallback Budget
**Requirement**: Repository skill metadata SHOULD fit Codex's initial skill list: "In Codex, the initial list also includes each skill's file path. By default, this list uses at most 2% of the model's context window, or 8,000 characters when the context window is unknown. If many skills are installed, Codex shortens skill descriptions first. For large skill sets, Codex may omit some skills from the initial list and show a warning."
**Detection**: Info on the first skill of a `.agents/skills` or `.codex/skills` directory when the names, descriptions and relative paths of its skills (up to six levels deep) exceed 8,000 characters. Low, not medium: for a model with a known context window the budget is 2% of that window, usually larger; user, system and other-directory skills are not counted, and the exact per-entry format is not documented.
**Fix**: No auto-fix (shorten descriptions, or raise skills.max_context_tokens)
**Source**: learn.chatgpt.com/docs/build-skills, learn.chatgpt.com/docs/config-file/config-reference

<a id="cx-sk-006"></a>
### CX-SK-006 [MEDIUM] agents/openai.yaml Field Ignored by Codex
**Requirement**: Skill interface metadata MUST be in the form Codex reads. Codex drops a whole `agents/openai.yaml` it cannot deserialize ("ignoring {metadata_path}: invalid {label}"), and individual fields it cannot use: empty values, `display_name` over 64 characters and `short_description` or `default_prompt` over 1024 ("ignoring {field}: exceeds maximum length of {max_len} characters"), `brand_color` not `#RRGGBB`, icons that are absolute or outside the skill's `assets/` ("ignoring {field}: icon must be a relative assets path"; `..` only to reach a plugin's shared `assets/`), and `dependencies.tools` entries without `type` or `value`.
**Detection**: Warning at the key in `<skills>/<name>/agents/openai.yaml`. The skill-creator authoring advice (short_description 25-64 characters, `$skill-name` in default_prompt, quoted strings) is not checked: OpenAI's own bundled skills do not follow it.
**Fix**: No auto-fix
**Source**: openai/codex codex-rs/skills/src/interface.rs, codex-rs/skills/src/metadata.rs, skill-creator references/openai_yaml.md

<a id="cx-sk-007"></a>
### CX-SK-007 [LOW] Auxiliary Documentation in Codex Skill Folder
**Requirement**: "Avoid adding a `README.md`, installation guide, changelog, duplicated quick reference, or other auxiliary documentation unless a specific task or packaging requirement calls for it." (skill-creator, "What Not to Include")
**Detection**: Info on a Codex SKILL.md whose folder contains README, README.md, README.txt, CHANGELOG.md, CHANGES.md, INSTALL.md or INSTALLATION.md (case-insensitive)
**Fix**: No auto-fix
**Source**: openai/codex skill-creator SKILL.md

<a id="oc-sk-001"></a>
### OC-SK-001 [MEDIUM] OpenCode Skill Uses Unsupported Field
**Requirement**: Skills in `.opencode/skills/` SHOULD use the Agent Skills fields: "Use these Agent Skills fields: `name` (required), `description` (required), `license` (optional), `compatibility` (optional), `metadata` (optional, string-to-string map)" and "Put OpenCode-specific behavior in `metadata` instead of adding custom top-level fields." (OpenCode 1). OpenCode 2 also documents `disable-model-invocation` ("Set to true for the same effect as opencode/autoinvoke: false").
**Detection**: Top-level keys of the parsed frontmatter (unparseable frontmatter is left to AS-016). A field another skill client acts on is a warning; plain extra data (`version`, `tags`, `author`, ...) is info.
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data no skill client reads, unsafe for another client's field. Other values (lists, maps, multi-line scalars) are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping (the old fix deleted only the key line, leaving list items behind).
**Source**: opencode.ai/docs/skills, opencode.ai/v2/docs/skills

<a id="ws-sk-001"></a>
### WS-SK-001 [MEDIUM] Windsurf Skill Uses Unsupported Field
**Requirement**: Skills in `.devin/skills/` and `.windsurf/skills/` SHOULD use only the frontmatter fields Windsurf (Devin Desktop) and Devin CLI read: the Agent Skills fields and the Devin CLI fields `argument-hint`, `model`, `subagent`, `agent`, `permissions` and `triggers` (Devin CLI "All Frontmatter Fields"). Devin CLI reads `.devin/skills/` and imports `.windsurf/skills/` ("Skills | `.windsurf/skills/` (project)"; "Copilot skills use the same `SKILL.md` format as Devin skills, so they are read in place").
**Detection**: Top-level keys of the parsed frontmatter (unparseable frontmatter is left to AS-016). A field another skill client acts on is a warning; plain extra data (`version`, `tags`, `author`, ...) is info.
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data no skill client reads, unsafe for another client's field. Other values (lists, maps, multi-line scalars) are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping (the old fix deleted only the key line, leaving list items behind).
**Source**: docs.devin.ai/desktop/cascade/skills, docs.devin.ai/cli/extensibility/skills/creating-skills, docs.devin.ai/cli/reference/configuration/read-config-from

<a id="kr-sk-001"></a>
### KR-SK-001 [MEDIUM] Kiro Skill Uses Unsupported Field
**Requirement**: Skills in `.kiro/skills/` SHOULD use only the frontmatter fields Kiro reads: `name`, `description`, `license`, `compatibility` and `metadata`. Kiro keeps any other top-level key but never reads it.
Kiro CLI 3.7.1 and newer also read `.agents/skills` from the home and workspace scopes. A same-name `.kiro/skills` entry wins in that scope.
**Detection**: Top-level keys of the parsed frontmatter (nested keys and continuation lines are never mistaken for fields; unparseable frontmatter is left to AS-016). Fields other skill clients act on (`allowed-tools`, `disallowed-tools`, `argument-hint`, `model`, `context`, `agent`, `hooks`, `user-invocable`, `disable-model-invocation` and the other Claude Code skill fields) are warnings, because a skill relying on them behaves differently in Kiro; plain extra data (`version`, `tags`, `author`, ...) is info. Replaces XP-SK-001 on Kiro skills (XP-SK-001 still runs when KR-SK-001 is disabled).
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data, unsafe for another client's field. Other values (lists, maps, multi-line scalars) and moves that cannot be applied are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping. One run creates at most one `metadata` block; run `--fix` again to move the remaining fields.
**Source**: kiro.dev/docs/skills, agentskills.io/specification

<a id="kr-sk-002"></a>
### KR-SK-002 [LOW] Vague Kiro Skill Description
**Requirement**: A Kiro skill `description` SHOULD say what the skill does and when to use it, with specific keywords; Kiro activates skills by matching requests against it ("Write precise descriptions")
The Kiro 3.7.1 shared directory and native skill precedence also apply to this check.
**Detection**: The description has fewer than four words (fewer than 12 characters for text written without spaces) or starts with a generic "Helps with" / "Assists with" phrase, the docs' own "Vague" example. Kiro skills only; info level.
**Fix**: No auto-fix (describe the task and add "Use when ...")
**Source**: kiro.dev/docs/skills/

Kiro agent rules check `.kiro/agents/**/*.json` and `*.md` against the engines a file targets. Kiro CLI 2.x ships two agent engines: V2, the 2.x default, loads the top-level `*.json` files with a strict loader; V3, opt-in since CLI 2.8.0 and the default from CLI 3.0, loads JSON (comments and trailing commas allowed) and Markdown agents recursively. `[tool_versions] kiro = "2.x"` checks V2 only and `"3.x"` V3 only. Kiro CLI 3.0 makes V3 the interactive default, but "A local headless run with no explicit or saved harness runs V2" (agent-harness reference), so a project whose CI runs Kiro 3.x headless should leave Kiro unpinned to check both engines. Unpinned, a JSON file with only CLI 2.x fields (`allowedTools`, `toolsSettings`, `toolAliases`, `keyboardShortcut`, `useLegacyMcpJson`, object-form `hooks`) targets V2, one with only V3 fields (non-null `permissions`, `excludedTools`, `includePowers`, `effortLevel`, `dispatchKind`, array `hooks`) targets V3, and other files target both; Markdown and nested JSON agents always target V3. A condition that makes every targeted engine skip the agent is an error, one that makes only one targeted engine skip it is a warning naming that engine, and dropped or ignored values are warnings or info. For an unpinned CLI 2.x-only file, conditions that will make V3 skip the agent are migration warnings. Evidence: the kiro.dev docs below, the Kiro CLI 2.32.1 loader (`kiro-cli agent validate`) and the V3 engine it bundles. Agent-embedded hooks that target V3 also get the hook rules KR-HK-021 (CLI 2.x or Claude Code tool names in a matcher), KR-HK-027 (tool hook without a specific matcher) and KR-HK-029 (unanchored regex matcher); the standalone hook file rules are documented with the Kiro hooks rules.

<a id="kr-ag-001"></a>
### KR-AG-001 [MEDIUM] Unknown or Ignored Kiro Agent Field
**Requirement**: Agent JSON and Markdown frontmatter SHOULD use only fields that a targeted engine reads
**Detection**: A top-level key that no engine knows (warning; the message says "JSON" or "frontmatter"). CLI 2.x fields in a Markdown agent, which V3 strips (warning), or in a JSON file that targets only V3 (info). In JSON files that also target V3 (universal profiles, or unpinned CLI 2.x profiles as a migration note), `toolAliases` and `keyboardShortcut` are info because V3 does not apply them, and `useLegacyMcpJson: true` without `includeMcpJson` is a warning when V3 is targeted (info as a migration note), since V3 then loads only the mcp.json servers that `tools` references. V3 fields in a file pinned to 2.x (info). A frontmatter `prompt`, which V3 ignores in favor of the body (warning). `useLegacyMcpJson`, `$schema`, `kiroUpgrade`, `effortLevel` and `dispatchKind` are known fields
**Fix**: Remove the field, or rename it to a documented field
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config, kiro.dev/docs/cli/v3/migration-guide

<a id="kr-ag-002"></a>
### KR-AG-002 [HIGH] Invalid Kiro Agent Resource Entry
**Requirement**: Agent `resources` entries MUST be `file://` or `skill://` strings (case-sensitive) or `knowledgeBase` objects
**Detection**: Another string, an object with another or no `type`, or a non-string non-object entry: Kiro CLI 2.x skips the agent and V3 drops the entry (error when only V2 is targeted, otherwise a warning). For V3, a `knowledgeBase` entry without a `file://` source, with an `indexType` other than `best` or `fast`, a non-boolean `autoUpdate`, or non-string `name`/`description` is dropped (warning)
**Fix**: Use a valid resource URI or `knowledgeBase` object
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-003"></a>
### KR-AG-003 [MEDIUM] allowedTools Trusts a Tool Not in tools
**Requirement**: Each `allowedTools` entry SHOULD name a tool that `tools` makes available (CLI 2.x)
**Detection**: Only when Kiro CLI 2.x is targeted and `tools` is present. An entry is covered by `*`, by `@builtin` for built-in tools, by any name or alias of the same tool (`read`/`fs_read`/`fsRead`, `shell`/`execute_bash`, ...), by the V3 tags `read`, `write` and `web` for the tools they group, by `@server` for `@server/tool`, by a tools glob, or through a `toolAliases` alias. Glob entries and names that match no tool (KR-AG-024) are not reported
**Fix**: Add the tool to `tools` or remove it from `allowedTools`
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/reference/built-in-tools

<a id="kr-ag-004"></a>
### KR-AG-004 [MEDIUM] Kiro Agent Model Is Not a Kiro Model ID
**Requirement**: Agent `model` SHOULD be a Kiro model ID string or null
**Detection**: Kiro serves model IDs dynamically, so there is no allowlist. Warn on Claude Code aliases (`inherit`, `sonnet`, `opus`, `haiku`, `opusplan`, `default`, optionally with `[1m]`): Kiro CLI 2.x sends them unchanged and V3 accepts one only if it matches a single served ID. Warn on values with whitespace (display names). A non-string value skips the agent in both engines (error), and `model: null` in Markdown frontmatter skips it in V3 (JSON accepts null)
**Fix**: Use a Kiro model ID such as `claude-sonnet-4.6` (see `/model`), or remove the field
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config, kiro.dev/docs/models

<a id="kr-ag-005"></a>
### KR-AG-005 [MEDIUM] Referenced MCP Server Not Loaded by Kiro CLI 2.x
**Requirement**: An agent whose `tools` or `allowedTools` reference `@server` SHOULD make that server available in Kiro CLI 2.x
**Detection**: Kiro CLI 2.x is targeted, `includeMcpJson` (or its alias `useLegacyMcpJson`) is explicitly false, and a referenced server is not in the agent's `mcpServers`. V3 includes mcp.json servers that `tools` references, so the message notes V3 when it is targeted
**Fix**: Set `includeMcpJson` to true or define the server inline
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/mcp/configuration

<a id="kr-ag-006"></a>
### KR-AG-006 [MEDIUM] Kiro Agent Sub-agent Access Cannot Work
**Requirement**: An agent that configures sub-agents SHOULD be able to spawn them, and its agent lists SHOULD name agents that exist
**Detection**: Kiro CLI 2.x is targeted and `toolsSettings.subagent` (or an alias key) is set, but `tools` has no `subagent`, `use_subagent`, `agent_crew`, `@builtin`, `*` or `subagent/...` entry: the docs say "Without it, the agent can't delegate" (warning). `toolsSettings.subagent.availableAgents` / `trustedAgents` entries (globs allowed) and V3 `tools` entries `subagent/<agent>` that match no agent file in the same `.kiro/agents/` directory, the agent itself, or a built-in agent (info, since global agents in `~/.kiro/agents/` are not visible). Prompt `@name` mentions are not checked: Kiro selects sub-agents by description or an explicit request, not an `@` syntax
**Fix**: Add `subagent` to `tools`; fix the agent name
**Source**: kiro.dev/docs/custom-agents/subagents, kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-ag-008"></a>
### KR-AG-008 [HIGH] Invalid Explicit Agent Name
**Requirement**: An explicit agent `name` MUST be a non-empty string
**Detection**: A non-string or null `name` skips the agent in both engines (error). An empty string skips it in V3 (error or engine warning; Kiro CLI 2.x accepts it, so a 2.x-only file gets a warning). A whitespace-only name loads but is a warning
**Fix**: Set a non-empty name, or remove the field so V3 derives it from the path relative to `.kiro/agents/`
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-009"></a>
### KR-AG-009 [HIGH] Agent Prompt Empty or Invalid
**Requirement**: A JSON `prompt` MUST be a string or null; a prompt SHOULD not be empty
**Detection**: A non-string, non-null `prompt` skips the agent in both engines (error). `"prompt": null` is valid. A blank JSON prompt or an empty Markdown body is a warning
**Fix**: Set the prompt to inline text or a `file://` URI, or remove it
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-010"></a>
### KR-AG-010 [MEDIUM] Duplicate Tool Entries
**Requirement**: Kiro agent `tools` SHOULD NOT contain duplicate entries
**Detection**: Case-insensitive duplicates in `tools`, reported at the repeated entry
**Fix**: Remove the duplicate
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-011"></a>
### KR-AG-011 [LOW] Empty Tools Array
**Requirement**: Kiro agent `tools` SHOULD contain at least one entry if present
**Detection**: `tools` is an empty array (the agent gets no tools in either engine)
**Fix**: Add tools, or remove the field if that is not intended
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-012"></a>
### KR-AG-012 [MEDIUM] toolAliases Renames a Tool Not in tools
**Requirement**: Each `toolAliases` key (the original tool name, `@server/tool` for MCP tools) SHOULD be a tool that `tools` makes available; the value is the new name
**Detection**: Kiro CLI 2.x is targeted, `tools` is present, and the key is not covered by `tools` with the KR-AG-003 selector semantics
**Fix**: Add the original tool to `tools` or remove the alias
**Source**: kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-ag-013"></a>
### KR-AG-013 [HIGH] Secrets in Agent Prompt
**Requirement**: Kiro agent prompts MUST NOT contain hardcoded credentials
**Detection**: Scan the JSON `prompt` and the Markdown body for secret patterns (API keys, tokens, passwords); `${VAR}` references are ignored
**Fix**: No auto-fix (use environment variables)
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-014"></a>
### KR-AG-014 [HIGH] Invalid Kiro Agent Permissions Block
**Requirement**: An agent `permissions` block MUST be an object with a `rules` array of `{capability, effect, match?, exclude?}` rules (V3)
**Detection**: For V3, any shape error skips the whole agent: `permissions` null or not an object, `rules` missing or not an array, a rule that is not an object, a missing or non-string `capability`, an `effect` other than `allow`, `ask`, `deny` or `evaluate` (the permissions reference's Scopes table lists all four for agent scope; the agent configuration reference's "all three effects" predates `evaluate`), non-string-array `match`/`exclude`, or non-string-array `policies` (error, or a warning naming V3 when 2.x is also targeted). Values V3 skips or strips are warnings: an unknown capability (rule skipped), an unknown policy preset, and unknown keys (a typo such as `matches` leaves a rule that applies to every resource). Kiro CLI 2.x ignores `permissions`
**Fix**: Manual - correct the permissions rule
**Source**: kiro.dev/docs/cli/v3/agent-config, kiro.dev/docs/permissions, kiro.dev/docs/cli/v3/permissions

<a id="kr-ag-015"></a>
### KR-AG-015 [MEDIUM] Unconverted CLI 2.x Trust Configuration
**Requirement**: A JSON agent with an `allowedTools` or `toolsSettings` key MUST also have a non-null `permissions` block to load in Kiro CLI V3
**Detection**: Key presence counts, even for null, `[]` or `{}`. Markdown agents are not reported (V3 strips the keys there; see KR-AG-001). Warning when unpinned, error when pinned to 3.x, nothing when pinned to 2.x. Since 2.37 a V3 session rewrites such a profile when it starts ("Each rewritten file first gets a `.json.bak` backup") unless `chat.enableAutoAgentUpgrade` is false, so a committed profile changes on the next launch
**Fix**: [AUTO-FIX, unsafe] When every such key is empty or null, remove them (`kiro-cli agent upgrade` leaves such profiles unconverted); this makes V3 load the agent. A trailing comma after the last removed key goes with it when no other key is left. Otherwise run `/upgrade-agent` (or `kiro-cli agent upgrade`) or add a `permissions` block
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/migration-guide, kiro.dev/docs/cli/v3/upgrade-agent

<a id="kr-ag-016"></a>
### KR-AG-016 [HIGH] Invalid Kiro Agent JSON
**Requirement**: Agent JSON MUST parse as a JSON object in every targeted engine
**Detection**: JSON that does not parse even after removing comments and trailing commas, or whose top level is not an object, skips the agent in both engines (error at the syntax error). Comments or trailing commas parse only in V3 (error for a 2.x-only file, a warning naming 2.x when both engines are targeted, nothing for a V3-only file)
**Fix**: Fix the syntax; remove comments and trailing commas for Kiro CLI 2.x
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-017"></a>
### KR-AG-017 [HIGH] Invalid Kiro Markdown Agent Frontmatter
**Requirement**: A Markdown agent MUST start with a non-empty YAML frontmatter mapping (V3)
**Detection**: V3 loads every `.md` file under `.kiro/agents/` as an agent. A file without frontmatter makes V3 report "No front matter found" (warning, since such files are usually notes or prompt files); empty frontmatter, invalid YAML or a non-mapping skips the agent (error)
**Fix**: Add valid frontmatter, or move non-agent Markdown out of `.kiro/agents/`
**Source**: kiro.dev/docs/custom-agents, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-018"></a>
### KR-AG-018 [HIGH] Kiro Agent Field Has the Wrong Type
**Requirement**: Known agent fields MUST have the type their engine expects
**Detection**: Wrong types skip the agent in each engine that reads the field: `description`, `welcomeMessage`, `includeMcpJson` and `resources` in both; `allowedTools`, `toolAliases` (and its values), `toolsSettings`, `useLegacyMcpJson`, `keyboardShortcut` and `$schema` in 2.x; `excludedTools`, `includePowers`, `effortLevel` and `dispatchKind` in V3. `tools` must be an array of strings in 2.x, `"*"` or an array in V3 JSON, and a string or array in Markdown. V3 rejects null for most fields (JSON accepts null for `description`, `prompt`, `model`, `welcomeMessage`). A known field repeated in one JSON object, or both `includeMcpJson` and its alias `useLegacyMcpJson`, skips the agent in 2.x. A non-object `toolsSettings` entry only makes 2.x warn (warning)
**Fix**: Use the documented type
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-019"></a>
### KR-AG-019 [HIGH] Kiro Agent Missing Name for CLI 2.x
**Requirement**: A JSON agent loaded by Kiro CLI 2.x MUST have a `name` field
**Detection**: A top-level JSON agent without `name` that targets 2.x ("missing field `name`"; V3 derives the name from the path, so the finding is a warning when both engines are targeted)
**Fix**: Add a `name` field
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/2x-reference, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-020"></a>
### KR-AG-020 [MEDIUM] Non-Agent File in Kiro Agents Directory
**Requirement**: JSON files in `.kiro/agents/` SHOULD be agent profiles
**Detection**: A JSON object with no known agent field (for example generated `*.attribution.json` metadata): Kiro CLI 2.x rejects it (missing name) and V3 lists it as an empty agent. Error when only 2.x is targeted, otherwise a warning. Field-level rules are not run on such files
**Fix**: Move non-agent files out of `.kiro/agents/`
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/custom-agents

<a id="kr-ag-021"></a>
### KR-AG-021 [HIGH] Kiro Agent file:// Prompt Cannot Be Loaded
**Requirement**: A `file://` prompt MUST point at an existing file that every targeted engine accepts
**Detection**: Relative paths resolve against the agent file's directory. A missing target or an empty path skips the agent in both engines (error). An absolute or `~` path, or a relative path that leaves the workspace root (the directory holding `.kiro/agents`), skips it in V3 only (error for V3-only files, otherwise a warning, including a migration warning for 2.x-only files)
**Fix**: Fix the path or create the file; use a relative path inside the workspace for V3
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/cli/v3/agent-config, kiro.dev/docs/cli/v3/upgrade-agent

<a id="kr-ag-022"></a>
### KR-AG-022 [MEDIUM] Reserved or Duplicate Kiro Agent Name
**Requirement**: An agent id SHOULD be unique in its `.kiro/agents/` directory and not reserved by a V3 built-in agent
**Detection**: V3 silently drops file agents whose id (the `name`, else the path) is `vibe`, `spec`, `quick-spec`, `bug-fix`, `plan`, `autonomous` or `default-v2`. Another file with the same identity is a warning: Kiro CLI 2.x compares the `name` of top-level JSON files and keeps the first it reads; V3 compares ids across JSON and Markdown agents (ignoring JSON profiles it skips) and keeps the last
**Fix**: Rename the agent
**Source**: kiro.dev/docs/custom-agents, kiro.dev/docs/custom-agents/creating, kiro.dev/docs/custom-agents/built-in

<a id="kr-ag-023"></a>
### KR-AG-023 [HIGH] Invalid Inline MCP Server in Kiro Agent
**Requirement**: Inline `mcpServers` MUST be an object of correctly typed server objects
**Detection**: A non-object `mcpServers`, a non-object server, or a wrongly typed field (`command`, `args`, `env`, `headers`, `url`, `type`, `timeout`, `disabled`, `oauth`, `oauthScopes`) skips the agent in Kiro CLI 2.x; V3 skips just that server. For V3 (warning): a server with neither `command` nor `url` (unless disabled or of type `registry`), a URL that does not parse or is not https outside localhost, a `timeout` below 1, an invalid `versionNegotiation`, or wrongly typed V3-only fields (`cwd`, `disabledTools`, `autoApprove`, `waitForReady`)
**Fix**: Correct the server declaration
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/mcp/configuration

<a id="kr-ag-024"></a>
### KR-AG-024 [MEDIUM] Kiro Agent Tool Name Matches No Tool
**Requirement**: `tools` and `allowedTools` entries SHOULD name tools the targeted engines have
**Detection**: An `allowedTools` entry `"*"`, which the docs say is not supported (warning). Claude Code tool names (`Read`, `Bash`, ...), Claude Code MCP names (`mcp__server__tool`) and names differing from a Kiro name only in case, which match nothing in either engine. `allowedTools` entries (2.x) that are not 2.x tool names, `@` references or globs, which trust nothing (the upgrader's unmapped-allowed-tool). For V3: CLI 2.x names V3 does not alias (`fs_read`, `grep`, `glob`, `fsWrite`, `execute_cmd`, `web_search`, `use_subagent`, ...) when no entry selects the V3 equivalent, and `use_aws`/`aws`, which V3 has no tool for (the upgrader's deprecated-aws-tool). For 2.x: V3 tool ids such as `read_file` without a 2.x equivalent in the list. For an unpinned 2.x-only file, the V3 cases the upgrader does not rewrite are info
**Fix**: Use Kiro tool names, `@builtin`, or `@server` / `@server/tool`
**Source**: kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/docs/reference/built-in-tools, kiro.dev/docs/tools, kiro.dev/docs/cli/v3/migration-guide, kiro.dev/docs/cli/v3/upgrade-agent

<a id="kr-ag-025"></a>
### KR-AG-025 [MEDIUM] Agent Hook Matcher Never Fires in Kiro CLI 2.x
**Requirement**: A tool-hook matcher in an agent that Kiro CLI 2.x loads SHOULD name tools CLI 2.x has
**Detection**: Kiro CLI 2.x is targeted and a `preToolUse`/`PreToolUse` or `postToolUse`/`PostToolUse` matcher (or a `|` alternative of one) is a V3 tool id with a CLI 2.x equivalent, such as `read_file`, `file_search`, `grep_search`, `str_replace`, `execute_pwsh` or `remote_web_search`: CLI 2.x matchers are tool names, aliases, globs and `@server` selectors, so the hook never fires there. The V3 direction (CLI 2.x or Claude Code names that match no V3 tool) is KR-HK-021, which also runs on agent-embedded hooks
**Fix**: Use the CLI 2.x tool name (`read`, `glob`, `grep`, `write`, `shell`, ...)
**Source**: kiro.dev/docs/cli/2x-reference, kiro.dev/docs/cli/v3/hooks-migration, kiro.dev/docs/reference/built-in-tools

<a id="kr-ag-026"></a>
### KR-AG-026 [MEDIUM] Kiro Agent Hook Timeout Field or Unit Mismatch
**Requirement**: Object-form hooks SHOULD set `timeout_ms` (milliseconds); array-form hooks SHOULD set `timeout` (seconds)
**Detection**: `timeout` in an object-form entry (ignored by 2.x and dropped by V3), `timeout_ms` in an array-form entry (ignored), a `timeout_ms` below 100 (likely seconds), and an array `timeout` that is a multiple of 1000 (likely milliseconds)
**Fix**: Use the field and unit of the hook form
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/hooks/actions, kiro.dev/docs/cli/2x-reference

<a id="kr-ag-027"></a>
### KR-AG-027 [MEDIUM] Kiro Agent Hook Field Ignored
**Requirement**: Agent hook entries SHOULD use only fields the targeted engines read
**Detection**: Unknown keys in object-form entries (for example the IDE's `toolTypes`; `description` and `name` are accepted) or array-form entries (warning). For V3-only files, the CLI 2.x fields `timeout_ms`, `max_output_size` and `cache_ttl_seconds`, which V3 drops (info). Agent-type actions, which Kiro CLI 2.x skips when loading (info)
**Fix**: Remove the field or use the documented field for the hook form
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/cli/2x-reference, kiro.dev/docs/cli/v3/hooks-migration

<a id="kr-ag-028"></a>
### KR-AG-028 [MEDIUM] Agent File Not Loaded by a Targeted Kiro Engine
**Requirement**: An agent file SHOULD sit where the engines it is meant for read it
**Detection**: Kiro CLI 2.x reads only top-level `.json` files of `.kiro/agents/` (or of the `.amazonq/cli-agents/` fallback); V3 reads `.json` and `.md` at any depth under `.kiro/agents/` and never reads `.amazonq/cli-agents/`. Pinned to 2.x, a Markdown agent with frontmatter or a nested JSON agent is reported; pinned to 3.x, or unpinned (V3 becomes the default in CLI 3.0), an agent in `.amazonq/cli-agents/` is reported. When the pinned engine does not read the file no other rule runs on it, and findings never name an engine that does not read the file
**Fix**: Move the agent to `.kiro/agents/` as a top-level JSON file, or pin the engine you use
**Source**: kiro.dev/docs/cli/2x-reference, kiro.dev/docs/custom-agents, kiro.dev/docs/cli/v3/agent-config

<a id="kr-ag-029"></a>
### KR-AG-029 [LOW] Overly Broad Kiro Agent Resource Glob
**Requirement**: Agent `resources` SHOULD name the files the agent needs rather than the whole workspace
**Detection**: A `file://` resource of `**`, `*`, `**/*`, `**/**` or `**/*.*` (optionally after `./`), which loads every workspace file into context on each request (info)
**Fix**: List specific files or globs; use `skill://` resources or a knowledge base for large material
**Source**: kiro.dev/docs/cli/chat/context, kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-ag-030"></a>
### KR-AG-030 [LOW] Sub-agent Description Missing or Too Short
**Requirement**: An agent that another agent uses as a sub-agent SHOULD have a description that says what it does and when to use it
**Detection**: Another agent file in the same `.kiro/agents/` directory lists this agent (by name, V3 id or glob) in `toolsSettings.subagent.availableAgents` / `trustedAgents` or as a `subagent/<agent>` tool, and this agent has no `description` or one with fewer than four words (info). Kiro picks sub-agents by their description; agents nobody lists are not reported, since the configuration reference calls the field primarily for human readability
**Fix**: Describe the agent's purpose and the requests it handles
**Source**: kiro.dev/docs/custom-agents/subagents, kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-hk-005"></a>
### KR-HK-005 [HIGH] Invalid Kiro Agent Hook Trigger
**Requirement**: Agent hook triggers MUST be names the targeted engines accept
**Detection**: An object-form `hooks` key other than `agentSpawn`, `userPromptSubmit`, `preToolUse`, `postToolUse` or `stop` skips the agent in Kiro CLI 2.x; V3 converts the object form and runs the hook if the key is a V3 trigger or exact-case alias (`PreToolUse`, `sessionStart`, ...), otherwise skips the hook. An array-form `trigger` that is not a V3 trigger or alias (case-sensitive; `AgentSpawn` is not an alias) makes V3 skip that hook (warning). `SubagentStop` in an array requires Kiro CLI 3.6.0; an older pin gets an info diagnostic. This does not add a legacy object key.
**Fix**: [AUTO-FIX, unsafe] Rename a case variant or V3 name of a CLI 2.x trigger key to its camelCase form (when that key is not already present and no other key leads to the same form), or an array trigger to its canonical V3 name; the hook then runs
**Source**: kiro.dev/docs/cli/2x-reference, kiro.dev/docs/hooks/types, kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-hk-006"></a>
### KR-HK-006 [HIGH] Invalid Kiro Agent Hook Entry
**Requirement**: Each agent hook entry MUST be valid for the targeted engines
**Detection**: Object form: each trigger value must be an array of objects with a string `command` (both engines), a string `matcher` and integer `timeout_ms`, `max_output_size` and `cache_ttl_seconds` (2.x); an empty command fails V3 and a blank one is a warning. Array form: each entry needs a non-empty `name` (V3) and `trigger`, an `action` of type `command` with a non-empty `command` or `agent` with a non-empty `prompt`, a string `matcher` (from 3.12.0 a session hook also takes the `session_type` object of KR-HK-017), a whole non-negative `timeout`, a boolean `enabled` and a valid Stop `confirm` object. A single invalid inline hook skips the whole agent in V3
**Fix**: Correct the hook entry
**Source**: kiro.dev/docs/cli/2x-reference, kiro.dev/docs/hooks, kiro.dev/docs/custom-agents/configuration-reference

<a id="amp-sk-001"></a>
### AMP-SK-001 [MEDIUM] Amp Skill Uses Unsupported Field
**Requirement**: Skills in `.agents/skills/` when Amp is the one selected tool that reads it SHOULD use only the frontmatter fields Amp reads: the Agent Skills fields plus `mcpServers` ("MCP Servers in Skills") and `builtin-tools` for plugin-bundled skills. `.agents/skills/` is shared by Codex, Amp, Cline, Devin Desktop, Copilot, OpenCode, Cursor and Gemini, so with no single reader selected no client's field list applies.
**Detection**: Top-level keys of the parsed frontmatter (unparseable frontmatter is left to AS-016). A field another skill client acts on is a warning; plain extra data (`version`, `tags`, `author`, ...) is info.
**Fix**: [AUTO-FIX, safe/unsafe] Move a single-line scalar field under `metadata` (into an existing block mapping, or by creating the block in place), quoting numbers and booleans so `metadata` stays a string map; safe for plain data no skill client reads, unsafe for another client's field. Other values (lists, maps, multi-line scalars) are an unsafe deletion of the whole entry. Every fix is applied to a copy and re-parsed and is offered only when the frontmatter parses to the intended mapping (the old fix deleted only the key line, leaving list items behind).
**Source**: ampcode.com/docs/customize/skills ("Skill Format", "MCP Servers in Skills"), ampcode.com/docs/plugin-api (bundled skills)

<a id="amp-sk-002"></a>
### AMP-SK-002 [LOW] Amp Skill Masked by an .agents/skills Copy
**Requirement**: A project SHOULD NOT define one skill name in both `.agents/skills/` and `.claude/skills/` with different content: "Amp uses the first skill with a given frontmatter `name`. The order is:" ... "4. `.agents/skills/` in the project and searched parent directories" "5. `.claude/skills/` in those directories" (skills, "Skill Sources and Precedence")
**Detection**: Info, at `name`, on `<dir>/.claude/skills/<skill>/SKILL.md` when `<dir>/.agents/skills/<skill>/SKILL.md` exists, is not byte-identical (identical copies are deliberate per-tool copies, and masking one is harmless) and has the same frontmatter `name`. A `.claude` copy whose text names the `.agents` copy (`.agents/skills/<skill>/SKILL.md`, a pointer stub such as "Read `.agents/skills/<skill>/SKILL.md` and follow it") is also not reported: Amp then uses the copy the stub points to. Not reported when the workspace or user settings next to the `.claude/skills/` root set `amp.skills.disableClaudeCodeSkills` to true. Claude Code reads only `.claude/skills/`, so a deliberate per-tool variant may want this rule off
**Fix**: No auto-fix - keep one copy, make the copies identical, or rename one
**Source**: ampcode.com/docs/customize/skills ("Skill Sources and Precedence")

<a id="amp-sk-003"></a>
### AMP-SK-003 [MEDIUM] Amp Skill Too Deep to Be Discovered
**Requirement**: A skill directory SHOULD be at most five directories below an Amp skills root: "Amp searches local skill directories recursively, up to five directories below each skills root. For example, it discovers `~/.agents/skills/something/deep/SKILL.md`; the directory containing `SKILL.md` is the skill directory." (skills, "Skill Sources and Precedence")
**Detection**: Warning on a SKILL.md whose directory is more than five directories below the nearest Amp skills root (`.agents/skills/`, `.claude/skills/`, `~/.config/agents/skills/`, `~/.agents/skills/`, `~/.config/amp/skills/`). Depth counts the directories from the root to the skill directory, so the docs example `something/deep` is depth 2 and `<root>/a/b/c/d/e/SKILL.md` (depth 5) is the deepest one found. Reading "five directories below" as the depth of the skill directory is agnix's interpretation of the example
**Fix**: No auto-fix - move the skill directory closer to the root
**Source**: ampcode.com/docs/customize/skills ("Skill Sources and Precedence")

<a id="amp-001"></a>
### AMP-001 [HIGH] Invalid Amp Check File
**Requirement**: A check MUST have frontmatter and instructions: "Each check must have valid YAML frontmatter with a non-empty `name`, followed by non-empty check instructions" and "Existing checks under `.agents/checks/` continue to apply if they use the format below." (review, "Check File Format"; checks now run through the `@amp/review-checks` plugin, "`amp review` is deprecated")
**Detection**: Error for a missing or unclosed frontmatter block, invalid YAML, frontmatter that is not a mapping, a missing, empty or non-string `name`, and no non-whitespace text after the frontmatter. Warning (at the key) for a key other than `name`, `description`, `severity-default` and `tools`, a non-string `description`, and a `tools` that is not a string or a list of strings. `tools` is not on the current page; whether the plugin still reads it is unverified, so it is accepted. Files: `.agents/checks/**/*.md` (any `.agents/checks/` in the tree) and the global `~/.config/agents/checks/` and `~/.config/amp/checks/` ("The plugin also finds global checks under `$XDG_CONFIG_HOME/agents/checks/` and `$XDG_CONFIG_HOME/amp/checks/`")
**Fix**: [AUTO-FIX, unsafe] Remove an unknown key with its value lines, a list at the key's own indentation included (the plugin may read keys the page does not document). Offered only when re-parsing the edited frontmatter shows that nothing but this key is gone. A comment line after the value stays
**Source**: ampcode.com/docs/review ("Check File Format", "Migrating From `amp review`")

<a id="amp-002"></a>
### AMP-002 [MEDIUM] Invalid Amp severity-default
**Requirement**: `severity-default` MUST be one of the documented values when present: "`severity-default` is optional. Its value must be `low`, `medium`, `high`, or `critical`." (review, "Check File Format")
**Detection**: Warning, at the value, for a non-string or a value other than `low`, `medium`, `high`, `critical`. A missing field is not reported
**Fix**: [AUTO-FIX, unsafe] Replace the value with the closest valid one (for example `High` with `high`), keeping its quotes
**Source**: ampcode.com/docs/review ("Check File Format")

<a id="amp-003"></a>
### AMP-003 [MEDIUM] Invalid globs in a File AGENTS.md Mentions
**Requirement**: `globs` frontmatter of a file that an agent file @-mentions SHOULD be valid glob patterns: "To provide guidance that only applies when working with certain files, you can specify `globs` in YAML front matter of mentioned files." "Mentioned files with `globs` will only be included if Amp has read a file matching any of the globs" and "Globs are implicitly prefixed with `**/` unless they start with `../` or `./`, in which case they refer to paths relative to the mentioned file." (agents-md, "Granular Guidance")
**Detection**: Follows the @-mentions of AGENTS.md, AGENTS.local.md and AGENTS.override.md outside fenced and inline code ("@-mentions in code blocks are ignored"), relative to the mentioning file ("Relative paths are interpreted relative to the agent file containing the mention"), literal Markdown paths and glob mentions such as `@doc/*.md` or `@.agent/**/*.md` (expanded inside the project root, at most 64 files and 4096 directory entries per agent file; `.git`, `node_modules` and `target` are skipped). `@~/` and absolute mentions are not followed. For each mentioned Markdown file with frontmatter `globs`, warning on that file at `globs` when the value is not a string or a list of strings, or a pattern (after the implicit `**/` prefix) is not a valid glob. Each file is checked once per agent file. `globs` on AGENTS.md itself is not reported: Amp documents it only for mentioned files (unverified whether Amp ignores it on AGENTS.md)
**Fix**: No auto-fix - correct the glob syntax
**Source**: ampcode.com/docs/customize/agents-md ("Writing AGENTS.md Files", "Granular Guidance")

<a id="amp-004"></a>
### AMP-004 [HIGH] Invalid Amp Settings Configuration
**Requirement**: Amp settings files MUST parse and SHOULD use the keys and types of the official schema: "All settings use the `amp.` prefix." and "Before distributing a managed settings file, validate it against the Amp settings JSON Schema" (settings, "Configuration", "Managed Settings"). The schema (cli-settings.schema.json) lists `$schema` and 21 `amp.` properties with `"additionalProperties": false` and `"patternProperties": { "^amp\\.": true }`; the settings page also names `amp.url`, `amp.proxy`, `amp.workspaces` and `amp.mcpTrustedServers`
**Detection**: Files: workspace `.amp/settings.json` / `.amp/settings.jsonc` ("the nearest `.amp/settings.json` or `.amp/settings.jsonc`"), user `~/.config/amp/settings.json(c)`, and `managed-settings.json` in `/Library/Application Support/ampcode/`, `/etc/ampcode/` or `%ProgramData%\ampcode\`. Both names are parsed as JSONC (Amp documents `settings.jsonc` and shows `//` comments in its examples; whether `settings.json` accepts comments is unverified, so comments are not reported). Error for a parse error or a non-object top level. Warning, at the key, for a key without the `amp.` prefix other than `$schema` (outside the schema). Info for an undocumented `amp.` key (the schema accepts any `amp.` key through `patternProperties`, so it may be a typo or a setting of another Amp client), with a "did you mean" hint for close spellings. Warning, at the value, for a value of the wrong schema type: booleans, `amp.fuzzy.alwaysIncludePaths` and `amp.tools.disable` (string arrays), `amp.skills.path` and `$schema` (strings), `amp.keymap` (object of string, string array or null), `amp.defaultVisibility` (object of `private`, `workspace`, `group`), `amp.mcpServers` (object), `amp.updates.mode` (`auto`, `warn`, `disabled`) and `amp.admin.compatibilityDate` (`YYYY-MM-DD`). `amp.admin.compatibilityDate` outside `managed-settings.json` is info: "Both the local file and the workspace document support one additional field" (managed settings only; the page does not say what a workspace or user file does with it). `amp.mcpPermissions` is AMP-007 and `amp.mcpServers` entries AMP-006 and AMP-010. `.amp/settings.local.json` is documented nowhere and is not validated (it is not Claude Code's `settings.local.json` either)
**Fix**: [AUTO-FIX, unsafe] Remove an unknown key with its comma, keeping the JSON valid (Amp may read keys its schema leaves out)
**Source**: ampcode.com/docs/cli/settings ("Configuration", "Settings", "Managed Settings"), ampcode.com/cli-settings.schema.json

<a id="amp-005"></a>
### AMP-005 [MEDIUM] Amp Skill Defines MCP Servers Twice
**Requirement**: A skill SHOULD define its MCP servers in one place: "A skill can define MCP servers in a sibling `mcp.json` file or in the `mcpServers` field of its `SKILL.md` frontmatter. If both are present, Amp uses `mcpServers` and ignores `mcp.json`." (skills, "MCP Servers in Skills")
**Detection**: Warning, at `mcpServers`, on a SKILL.md below an Amp skills root (`.agents/skills/`, `.claude/skills/`, `~/.config/agents/skills/`, `~/.agents/skills/`, `~/.config/amp/skills/`) whose frontmatter has a non-null `mcpServers` while a sibling `mcp.json` exists. The servers of that ignored `mcp.json` are not checked by AMP-006, AMP-008 or AMP-010
**Fix**: No auto-fix - move the servers into one place
**Source**: ampcode.com/docs/customize/skills ("MCP Servers in Skills")

<a id="amp-006"></a>
### AMP-006 [HIGH] Amp ID Token Outside HTTPS Headers
**Requirement**: `${amp:id-token}` MUST appear only in headers of an HTTPS server without OAuth: "`${amp:id-token}` works only in headers of HTTPS servers without OAuth configuration. Amp rejects it in URLs and in the command, arguments, and environment of local servers." (mcp, "Amp ID Tokens")
**Detection**: Error, at the value, for `${amp:id-token}` in `url`, `command`, an `args` item or an `env` value, and in a `headers` value of a server with an `oauth` object or a literal `url` that does not start with `https://`. A `url` built from a variable (`${SRC_ENDPOINT}/...`) is not judged. Checked in `amp.mcpServers` of Amp settings files, skill `mcp.json` files and SKILL.md `mcpServers` frontmatter (positions in YAML are found by key text and are approximate for flow-style values)
**Fix**: No auto-fix - send the token in a header of an https:// server, or let a local server run `amp orb id-token` itself
**Source**: ampcode.com/docs/customize/mcp ("Amp ID Tokens")

<a id="amp-007"></a>
### AMP-007 [MEDIUM] Invalid amp.mcpPermissions Rule
**Requirement**: `amp.mcpPermissions` MUST be a list of rules with an object `matches` and an `allow`/`reject` action: "In `amp.mcpPermissions`, each rule's `matches` must be an object, such as `{"command":"*"}`, not a string. The workspace settings editor rejects invalid MCP permissions without changing the saved policy." and "For a remote MCP server, use the `url` key to match the server endpoint. For a local MCP server, use the `command` and `args` keys to match an executable command and its arguments." (settings, "Settings", "Managed Settings"). Schema: items `required: ["matches", "action"]`, `additionalProperties: false`, `action` enum `allow`, `reject`
**Detection**: Warning for an `amp.mcpPermissions` value that is not an array, a rule that is not an object, a rule key other than `matches` and `action`, a missing `matches`, a `matches` that is not an object, a `matches` key other than `command`, `args` and `url`, a `matches` that combines `url` with `command` or `args` (no server has both, so the rule never matches), and a missing or invalid `action`. Warnings, not errors: the editor rejects such a policy, but how the CLI treats an invalid rule in a file is not documented
**Fix**: No auto-fix
**Source**: ampcode.com/docs/cli/settings ("Settings", "Managed Settings"), ampcode.com/cli-settings.schema.json

<a id="amp-008"></a>
### AMP-008 [LOW] Amp Skill MCP Server Without includeTools
**Requirement**: Skill MCP servers SHOULD list the tools they expose: "`includeTools` (`string[]`, optional but recommended) contains tool names or glob patterns used to choose which tools are exposed." (skills, "MCP Servers in Skills"); "Too many available tools can reduce model performance" (mcp, "MCP Best Practices")
**Detection**: Info, at the server name, for a skill `mcp.json` entry or a SKILL.md `mcpServers` entry with `command` or `url` and no `includeTools`. Not reported for `amp.mcpServers` in settings files (the recommendation is for skill servers). A server with a handful of tools may not need the filter; the rule stays informational
**Fix**: No auto-fix - add `includeTools` with the tools the skill needs
**Source**: ampcode.com/docs/customize/skills ("MCP Servers in Skills"), ampcode.com/docs/customize/mcp ("MCP Best Practices")

<a id="amp-010"></a>
### AMP-010 [HIGH] Invalid Amp MCP Server Configuration
**Requirement**: MCP server entries MUST have the shape Amp reads: "MCP servers use the same configuration fields as MCP servers in skills—`command`/`args`/`env` for local servers, `url`/`headers` for remote." (mcp, "MCP"); skills, "MCP Servers in Skills": "`command` (`string`) is the command to run.", "`args` (`string[]`, optional) contains the command arguments.", "`env` (`object`, optional) contains the environment variables.", "`url` (`string`) is the server endpoint.", "`headers` (`object`, optional) contains the HTTP headers to send with requests."; the settings schema types the entries as `stdioMCPServer` (`command` required) or `httpMCPServer` (`url` required, `transport` `http`/`sse`/`http-first`, `oauth` with `clientId`, `authUrl`, `tokenUrl` required)
**Detection**: Skill `mcp.json` (`<skills root>/<skill>/mcp.json`, Amp's flat shape with server names at the top level; detected as its own file type, so the generic MCP rules no longer misread a `url` entry as a stdio server): error for a parse error or a non-object top level (Amp cannot load the servers; JSONC is accepted). Warning, in skill `mcp.json` and SKILL.md `mcpServers`, for an entry that is not an object, has neither or both of `command` and `url`, a non-string `command` or `url`, `args` or `includeTools` that is not a string array, `env` or `headers` that is not an object of strings, an unknown `transport`, and an `oauth` that is not an object or lacks `clientId`, `authUrl` or `tokenUrl`; also a SKILL.md `mcpServers` that is not a mapping. In settings `amp.mcpServers` only the Amp-specific checks run (both `command` and `url`, `transport`, `oauth`); the generic MCP server checks cover the rest there. Other entry keys are not reported: the schema rejects them, but the MCP page says skill fields (such as `includeTools`) also apply to settings entries
**Fix**: No auto-fix
**Source**: ampcode.com/docs/customize/skills ("MCP Servers in Skills"), ampcode.com/docs/customize/mcp ("MCP"), ampcode.com/cli-settings.schema.json

---

## CLAUDE CODE RULES (HOOKS)

<a id="cc-hk-001"></a>
### CC-HK-001 [HIGH] Invalid Hook Event
**Requirement**: Event MUST be one of 35 valid names (case-sensitive)
**Valid**: PreToolUse, PermissionRequest, PostToolUse, PostToolUseFailure, Notification, MessageDisplay, UserPromptSubmit, UserPromptExpansion, Stop, SubagentStart, SubagentStop, TeammateIdle, TaskCompleted, TaskCreated, PreCompact, PostCompact, PreModelSwitch, PostModelSwitch, Setup, SessionStart, SessionEnd, InstructionsLoaded, ConfigChange, CwdChanged, DirectoryAdded, FileChanged, WorktreeCreate, WorktreeRemove, Elicitation, ElicitationResult, PermissionDenied, PostToolBatch, StopFailure, PreSkillShellCommand, Interrupt
**Detection**: `!VALID_EVENTS.contains(event)`, or the name is an event the pinned Claude Code version predates. `PreSkillShellCommand` (v2.1.332): "Requires Claude Code v2.1.332 or later" and "on 2.1.331 and older, a settings file naming it opens a dialog at start" (hooks reference). `Interrupt` (v2.1.335): "Added an `Interrupt` hook event that fires when a turn is interrupted and says whether a person, another session or the system stopped it" (release notes). The hooks reference now has an `Interrupt` section (re-read 2026-12-13) that says "Requires Claude Code v2.1.335 or later", matching that floor. The 2.1.335 floor rests on that release note and on the binaries: the v2.1.334 binary has no such event and its hook loader reports "unknown hook event; entry ignored", so the message for a pin below 2.1.335 says only that the hook never runs there. The type declarations (`mods/types/claude-code.d.ts`, `InterruptHookInput`) do not date the event, since they already carry it at tag v2.1.334. An unpinned run takes the latest release, and the pin path carries no auto-fix. Suggestions and typo fixes exclude events unavailable on that pin.
**Fix**: [AUTO-FIX] Replace with closest matching valid event name. The fix replaces the event's own key under `hooks`, never an earlier key of the same name elsewhere in the file. No edit when the valid name is already an event of the file, or when two unknown events lead to the same name (the map would hold that key twice)
**Source**: code.claude.com/docs/en/hooks, github.com/anthropics/claude-code/releases/tag/v2.1.219, github.com/anthropics/claude-code/releases/tag/v2.1.251, github.com/anthropics/claude-code/releases/tag/v2.1.332, github.com/anthropics/claude-code/releases/tag/v2.1.335

<a id="cc-hk-002"></a>
### CC-HK-002 [HIGH] Hook Type on Unsupported Event
**Requirement**: `type: "prompt"` and `type: "agent"` MUST only appear on events supported by that hook type, `type: "http"` MUST NOT appear on SessionStart or Setup, and `type: "mcp_tool"` MUST NOT appear on Setup. `PermissionRequest` permits prompt hooks but skips agent hooks.
**Prompt-supported**: PreToolUse, PostToolUse, PostToolUseFailure, PostToolBatch, PermissionRequest, PermissionDenied, UserPromptSubmit, UserPromptExpansion, Stop, SubagentStop, TaskCreated, TaskCompleted, TeammateIdle
**Agent-supported**: PreToolUse, PostToolUse, PostToolUseFailure, PostToolBatch, PermissionDenied, UserPromptSubmit, UserPromptExpansion, Stop, SubagentStop, TaskCreated, TaskCompleted, TeammateIdle
**Vendor text**: "`Setup` supports only `command` hooks. `SessionStart` supports only `command` and `mcp_tool` hooks" (hooks, "Prompt-based hooks") and "Only `type: "command"` hooks run on `Setup`. A `type: "mcp_tool"` hook on `Setup` is always skipped" (hooks, "Setup")
**Detection**: `hook.type == "prompt" && !PROMPT_EVENTS.contains(event)` OR `hook.type == "agent" && !AGENT_EVENTS.contains(event)` OR `hook.type == "http" && event in [SessionStart, Setup]` OR `hook.type == "mcp_tool" && event == Setup`. An `mcp_tool` hook on SessionStart is not reported: Claude Code skips it at launch, but "When `SessionStart` fires again later in the session, after `/clear` or a compaction, its `mcp_tool` hooks run."
**Reach**: settings files, a plugin's `hooks/hooks.json`, inline hooks in a Claude Code plugin manifest, and `hooks` in skill and subagent frontmatter, which is written "in the same configuration format as settings-based hooks". The manifest `hooks` key "takes a `.json` file path, an inline hooks object in the same shape as `hooks` in `settings.json`, or an array mixing both", and "An inline object is the event map itself, with no wrapper." All CC-HK rules run on an inline object in `.claude-plugin/plugin.json` as they do on the plugin's `hooks/hooks.json` (plugin origin, so CC-HK-010, CC-HK-034 and CC-PL-025 apply). In an object written directly as `hooks`, a finding that has a position in a hooks file has the same one, and a finding that a hooks file shows at line 1 (CC-HK-001, CC-HK-005, CC-HK-012 and CC-HK-025 among them) points at the manifest's `hooks` key; a fix is kept only when it lies inside the `hooks` value. A finding in an object inside an array points at the array element and carries no fix. An inline object that wraps the events in another `hooks` key, the shape a hooks file uses, is reported as CC-HK-012 with a message that says so.
**Fix**: Change to `type: "command"` for unsupported events
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-003"></a>
### CC-HK-003 [LOW] Matcher Hint for Tool Events
**Requirement**: Tool events support an optional matcher field; omitting it matches all tools
**Detection**: `["PreToolUse", "PermissionDenied", "PostToolUse", "PostToolUseFailure", "PreSkillShellCommand"].contains(event) && matcher.is_none()`. A PermissionRequest group without a matcher is reported by CC-HK-035 instead.
**Fix**: Consider adding `"matcher": "Bash"` or `"*"` to target specific tools
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-005"></a>
### CC-HK-005 [HIGH] Missing Type Field
**Requirement**: Hook MUST declare `type`: `command`, `prompt`, `agent`, `http`, or `mcp_tool`
**Detection**: `hook.type.is_none()`
**Fix**: Manual - add `"type"` with the handler type the hook is meant to be; the type cannot be inferred, so no automatic edit is offered
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-006"></a>
### CC-HK-006 [HIGH] Missing Command Field
**Requirement**: `type: "command"` REQUIRES `command` field
**Detection**: `hook.type == "command" && hook.command.is_none()`
**Fix**: Add command field
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-007"></a>
### CC-HK-007 [HIGH] Missing Prompt Field
**Requirement**: `type: "prompt"` and `type: "agent"` REQUIRE `prompt` field
**Detection**: `matches!(hook.type, "prompt" | "agent") && hook.prompt.is_none()`
**Fix**: Add prompt field
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-008"></a>
### CC-HK-008 [HIGH] Script File Not Found
**Requirement**: Hook command script MUST exist on filesystem. Script paths in the exec-form `args` vector are checked too, since that is where the script sits when `command` names an interpreter.
**Detection**: Check if script paths in `command` and in each `args` element exist (resolve $CLAUDE_PROJECT_DIR)
**Fix**: Show error with correct path
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-009"></a>
### CC-HK-009 [MEDIUM] Dangerous Command Pattern
**Requirement**: Hook commands SHOULD be reviewed for destructive or remote-execution patterns. Vendor text: "Command hooks execute shell commands with your full user permissions. They can modify, delete, or access any files your user account can access. Review and test all hook commands before adding them to your configuration." (hooks, "Security considerations")
**Patterns**: `rm -rf /`, `rm -rf *`, `rm -rf ..`, `git reset --hard`, `git clean -fd`, `git push --force`, `drop database`, `drop table`, `truncate table`, `curl ... | sh`, `wget ... | sh`, `chmod 777`, writes to block devices, `mkfs.`, `dd ... of=/dev/`. The list is an agnix heuristic; the vendor names no patterns. `|| true` and `2>/dev/null` are no longer reported: they are not destructive, and Anthropic's own plugins use `|| true` on PostToolUse hooks.
**Detection**: Regex match against dangerous patterns
**Fix**: Warn, suggest safer alternative
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-010"></a>
### CC-HK-010 [MEDIUM] SessionEnd Hook Timeout Above Budget
**Requirement**: A SessionEnd hook timeout SHOULD stay within the SessionEnd budget. Vendor text: "`SessionEnd` hooks share a 1.5-second budget; if your settings set a longer per-hook `timeout`, Claude Code raises the budget to match, up to 60 seconds" (hooks, "Common fields") and "Timeouts set on plugin-provided hooks don't raise the budget." (hooks, "SessionEnd")
**Detection**:
  - Settings files and frontmatter hooks: SessionEnd `timeout > 60` (warning)
  - Plugin `hooks/hooks.json`: SessionEnd `timeout > 1` (info), since a plugin timeout never raises the 1.5-second budget
**Not reported**: a missing timeout, or a timeout above the event default. The hooks reference documents only defaults ("Defaults: 600 for `command`, `http`, and `mcp_tool`; 30 for `prompt`; 60 for `agent`.") and its own agent-hook example sets `"timeout": 120`.
**Fix**: Manual; `CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS` sets the budget explicitly
**Source**: code.claude.com/docs/en/hooks, code.claude.com/docs/en/hooks-guide

<a id="cc-hk-011"></a>
### CC-HK-011 [HIGH] Invalid Timeout Value
**Requirement**: timeout MUST be positive integer
**Detection**: `timeout <= 0`
**Fix**: Set to 30
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-012"></a>
### CC-HK-012 [HIGH] Hooks Parse Error
**Requirement**: Hooks configuration MUST be valid JSON
**Detection**: JSON parse error on settings.json. `.vscode/settings.json` (VS Code editor settings, which allow comments and trailing commas) and the `hooks/hooks.json` of a Gemini CLI extension or Codex plugin are not Claude Code files and get no CC-HK rules.
**Fix**: Fix JSON syntax errors in hooks configuration
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-013"></a>
### CC-HK-013 [HIGH] Async on Non-Command Hook
**Requirement**: `async: true` MUST only appear on `type: "command"` hooks
**Detection**: Check for `async` field on prompt or agent hook types
**Fix**: Auto-fix (safe) - remove the `async` member of the reported hook, located in the parsed file, with one separating comma so the file still parses (the whole line when the member is alone on it). Not offered when `async` repeats in the hook
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-014"></a>
### CC-HK-014 [MEDIUM] Once Outside Skill Frontmatter
**Requirement**: `once` field SHOULD only appear in skill frontmatter hooks; Claude Code ignores it in settings files and agent frontmatter
**Detection**: Check for `once` in settings and agent hooks
**Fix**: Manually remove the ignored field. No automatic edit is applied.
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-015"></a>
### CC-HK-015 [MEDIUM] Model on Command Hook
**Requirement**: `model` field MUST only appear on prompt or agent hooks
**Detection**: Check for `model` field on command hook types
**Fix**: Auto-fix (safe) - remove the `model` member of the reported hook, located in the parsed file, with one separating comma so the file still parses (the whole line when the member is alone on it). Not offered when `model` repeats in the hook
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-016"></a>
### CC-HK-016 [HIGH] Unknown Hook Type
**Requirement**: Hook `type` MUST be one of the five handler types. Vendor text: "There are five types" - `command`, `http`, `mcp_tool`, `prompt`, `agent` (hooks, "Hook handler fields")
**Detection**: `type` is not one of the five strings, or is not a string
**Fix**: Auto-fix (unsafe) - replace unknown hook type with the closest valid type
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-018"></a>
### CC-HK-018 [LOW] Matcher on Ignored Event
**Requirement**: Matchers on no-matcher events are silently ignored
**Events**: UserPromptSubmit, PostToolBatch, Stop, TeammateIdle, TaskCreated, TaskCompleted, WorktreeCreate, WorktreeRemove, MessageDisplay, CwdChanged
**Detection**: Check for matcher field on events listed in `NO_MATCHER_EVENTS`
**Fix**: Auto-fix (safe) - remove the `matcher` member of the reported group, located in the parsed file, with one separating comma so the file still parses (the whole line when the member is alone on it). Not offered when `matcher` repeats in the group
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-020"></a>
### CC-HK-020 [HIGH] HTTP Hook Missing URL
**Requirement**: HTTP hooks (type: "http") MUST have a url field
**Detection**: Check for type:"http" entries missing url key
**Fix**: Manual - add url field
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-021"></a>
### CC-HK-021 [HIGH] Invalid If Field
**Requirement**: `if` MUST only appear on tool events and MUST hold one permission rule. Vendor text: "Only evaluated on `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PermissionRequest`, `PermissionDenied`, and `PreSkillShellCommand`. On other events, a hook with `if` set doesn't run" and "The `if` field holds exactly one permission rule. There is no `&&`, `||`, or list syntax for combining rules; to apply multiple conditions, define a separate hook handler for each." (hooks, "Common fields")
**Tool events**: PreToolUse, PermissionRequest, PermissionDenied, PostToolUse, PostToolUseFailure, PreSkillShellCommand
**Detection**:
  - `if` on any other event: error at the `if` key (the hook never runs)
  - `&&`, `||` or a `,` list outside the rule's parentheses: warning (how Claude Code treats a combined string is not documented). Text inside `Tool(...)`, such as a Bash pattern with `&&`, is the rule's own argument and is not reported.
  - empty or non-string `if`: warning
**Fix**: Manual
**Source**: code.claude.com/docs/en/hooks, github.com/anthropics/claude-code/releases/tag/v2.1.332

<a id="cc-hk-022"></a>
### CC-HK-022 [MEDIUM] Invalid Shell Value
**Requirement**: shell field SHOULD be "bash" or "powershell"
**Detection**: Check shell field value
**Fix**: Manual
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-023"></a>
### CC-HK-023 [LOW] Once Field Not Boolean
**Requirement**: once field MAY be present and must be boolean
**Detection**: Check once field type
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-024"></a>
### CC-HK-024 [MEDIUM] Headers Missing AllowedEnvVars
**Requirement**: HTTP hook headers with $VAR interpolation SHOULD have allowedEnvVars
**Detection**: Check for $ patterns in headers without allowedEnvVars
**Fix**: Manual - add allowedEnvVars array
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-025"></a>
### CC-HK-025 [MEDIUM] Invalid Matcher Value
**Requirement**: Matcher values SHOULD name a value the event can match. Lifecycle events have documented value sets, and tool-event matchers are case-sensitive: "Check that the matcher pattern matches the tool name exactly. Matchers are case-sensitive" (hooks-guide, "Hook not firing")
**Detection**: Check exact matcher tokens against event-specific allowlists. Preserve match-all and JavaScript-regex paths; exact alternatives use the documented separators. StopFailure uses its narrower exact alphabet and pipe separator. Explicit older versions (before v2.1.234, 2026-08-17) retain the removed SessionEnd value `bypass_permissions_disabled`. Notification values follow an explicit pin the same way: "The `quota_auto_resume_fired`, `quota_auto_resume_stale`, and `quota_auto_resume_disabled` types require Claude Code v2.1.234 or later. The `auth_storage_failure` type requires v2.1.288 or later.", so a full version older than that is told the value is unknown; a release line such as `2.1` or an unreadable pin behaves like no pin. On tool events, an exact alternative that equals a built-in tool name only when case is ignored (`bash`, `edit`) is reported.
**Notification values**: permission_prompt, idle_prompt, auth_success, auth_storage_failure ("requires v2.1.288 or later"), elicitation_dialog, elicitation_url_dialog, elicitation_complete, elicitation_response, agent_needs_input, agent_completed, quota_auto_resume_fired, quota_auto_resume_stale, quota_auto_resume_disabled, plugin_notification
**DirectoryAdded values**: slash_command, register_repo_root; this event supports matcher filtering
**StopFailure values**: rate_limit, authentication_failed, oauth_org_not_allowed, account_on_hold, verification_required, billing_error, invalid_request, model_not_found, server_error, max_output_tokens, cloud_credential_error, unknown. `verification_required` is not on the hooks reference: the 2.1.337 build assigns it and lists it in the `/hooks` menu, and the type of `StopFailureHookInput.error` in the v2.1.337 type declarations has it. `overloaded` is reported, with or without a version pin, with a message that names `server_error`. The hooks reference listed it until November 2026 and now says "For an HTTP `529` overloaded response, the value is `server_error`". The shipped program was traced in three builds read on 2026-12-06: 2.1.78, where StopFailure arrived, 2.1.250 and 2.1.337. In each, StopFailure takes `error` from the failed assistant message (`g=e.error??"unknown"` in 2.1.337). In 2.1.250 and 2.1.337 every message handed to the StopFailure dispatcher comes from one creator function, and every call of that function with an object literal (73 and 115 distinct calls) passes `error` as a string literal other than `overloaded`, or leaves it out. In 2.1.78 the dispatcher is given the assistant message of the turn; the function that builds API error messages there has 33 calls, each with such a literal or none, and the quoted string `"overloaded"` occurs three times in the file, all for fast mode. In 2.1.250 and 2.1.337 the value is produced only outside that field: by the classifier that feeds retry events (`return"overloaded"` for status 529) and by fallback, cooldown, stream failure and telemetry values; in 2.1.337 the message for "Repeated 529 Overloaded errors" is built with `error:"server_error"`. This is a reading of minified code, not a run, and it covers those three builds: eleven others between 2.1.100 and 2.1.325 were searched only for the assignment `error:"overloaded"`, without a match. The searched forms and counts are recorded under `binary_probes` in `knowledge-base/rules.json`. `overloaded` is also listed where no value is produced: in `SDKAssistantMessageError`, the declared type of `StopFailureHookInput.error`, and in the `/hooks` menu of 2.1.337. When the matcher names another unknown value beside `overloaded`, that value gets its own finding
**Interrupt values**: user, session, system. Neither part comes from the hooks reference, which has no `Interrupt` section yet: the matcher field, `source`, is read from the v2.1.336 and v2.1.337 binaries (`case"SessionStart":case"Interrupt":return e.source`), and the value set is the type of `source` in the type declarations (`'user' | 'session' | 'system'`, `InterruptHookInput` in `mods/types/claude-code.d.ts`)
**Fix**: Manual
**Source**: code.claude.com/docs/en/hooks, code.claude.com/docs/en/hooks-guide, github.com/anthropics/claude-code/blob/v2.1.337/mods/types/claude-code.d.ts

<a id="cc-hk-026"></a>
### CC-HK-026 [HIGH] MCP Tool Hook Missing Server
**Requirement**: A hook with `type: "mcp_tool"` MUST include a `server` field that is a non-empty string naming an already-connected MCP server
**Detection**: Walk `hooks.*[*].hooks[*]`; for entries with `type == "mcp_tool"`, flag when `server` is absent, not a string, or the empty string
**Fix**: Manual (add `"server": "<configured-server-name>"`)
**Source**: code.claude.com/docs/en/hooks#mcp-tool-hook-fields (Claude Code v2.1.118+)

<a id="cc-hk-027"></a>
### CC-HK-027 [HIGH] MCP Tool Hook Missing Tool
**Requirement**: A hook with `type: "mcp_tool"` MUST include a `tool` field that is a non-empty string naming the tool to invoke on the server
**Detection**: Walk `hooks.*[*].hooks[*]`; for entries with `type == "mcp_tool"`, flag when `tool` is absent, not a string, or the empty string
**Fix**: Manual (add `"tool": "<tool-name>"`)
**Source**: code.claude.com/docs/en/hooks#mcp-tool-hook-fields (Claude Code v2.1.118+)

<a id="cc-hk-028"></a>
### CC-HK-028 [HIGH] Rejected user_config Interpolation in Shell-Form Command
**Requirement**: A **shell-form** command hook's `command` string MUST NOT contain `${user_config.*}` interpolation. Claude Code v2.1.207 rejects it at load time as a shell-injection fix; values must be read inside the script via `$CLAUDE_PLUGIN_OPTION_<KEY>` (plugin hooks) or passed through the environment. Exec form is explicitly permitted - "Plugin hooks additionally substitute `${user_config.*}` values, in exec form only" - and exec form is what the presence of `args` selects.
**Detection**: Walk command-type hook entries; flag (error) when `args` is absent AND the `command` string contains the substring `${user_config.`.
**Fix**: Manual - replace `${user_config.<key>}` with `$CLAUDE_PLUGIN_OPTION_<KEY>` read inside the script, or restructure to pass the value via the environment.
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.207 (shell-injection fix rejecting `${user_config.*}` in shell-form commands)

<a id="cc-hk-029"></a>
### CC-HK-029 [MEDIUM] Invalid or Ineffective onFailure
**v2.1.328 refresh**: `onFailure` now also takes effect on `mcp_tool` hooks: "Added `"onFailure": "block"` for `mcp_tool` hooks, as for command and HTTP hooks: a hook whose call fails blocks the action" (v2.1.328 release notes, published 2026-11-19; the hooks reference "MCP tool hook fields" table now has an `onFailure` row). A pinned version below 2.1.328 keeps the no-effect note, now naming the mcp_tool minimum.
**Requirement**: `onFailure` MUST be `"continue"` or `"block"`, and SHOULD only be set where it has an effect. Vendor text: "`onFailure` | no | Whether the action that triggered the hook goes ahead when the hook fails: `"continue"` or `"block"`" and "The field has no effect on these hooks: ... `Stop`, `SubagentStop`, `TaskCompleted`, and `TeammateIdle` hooks ... Background command hooks: command hooks that set `async` or `asyncRewake`" (hooks, "Command hook fields", "Block the action when a hook fails"). "Requires Claude Code v2.1.295 or later."
**Detection**:
  - value other than `continue` or `block`: warning at the value
  - info when it has no effect: on a hook type other than `command`, `http` or `mcp_tool` (mcp_tool since v2.1.328), on Stop, SubagentStop, TaskCompleted or TeammateIdle, on an `async` or `asyncRewake` command hook, or when the pinned Claude Code version is older than 2.1.295 (released 2026-10-08), or older than 2.1.328 for an `mcp_tool` hook (released 2026-11-19)
**Fix**: Manual
**Source**: code.claude.com/docs/en/hooks, github.com/anthropics/claude-code/releases/tag/v2.1.328

<a id="cc-hk-030"></a>
### CC-HK-030 [MEDIUM] Unquoted Path Placeholder in Shell-Form Hook
**Requirement**: A shell-form command hook SHOULD quote each path placeholder. Vendor text: "Prefer exec form for any hook that references a path placeholder. In shell form, wrap each placeholder in double quotes." (hooks, "Reference scripts by path") and "If you leave one of these variables outside quotes in a shell-form command in a hooks file, `claude plugin validate` warns about it unless the hook sets `shell` to `"powershell"`." (plugins manifest reference, "Quoting and path separators")
**Detection**:
  - command hook without `args`, `shell` not `powershell`, whose `command` has `${CLAUDE_PROJECT_DIR}`, `$CLAUDE_PROJECT_DIR`, `${CLAUDE_PLUGIN_ROOT}` (or the `$` spelling) or `${CLAUDE_PLUGIN_DATA}` outside double quotes: warning at the command. Single-quoted text counts as quoted.
  - LOW branch (info): a script run by a relative path (`./x.sh`, `.claude/hooks/x.py`) in a settings file or plugin hooks file. Hooks-guide: "If you see "command not found", use absolute paths or `${CLAUDE_PROJECT_DIR}` to reference scripts." Skill and subagent frontmatter hooks are exempt, because the hooks reference's own frontmatter example runs `./scripts/security-check.sh`.
**Fix**: Manual - quote the placeholder or switch to exec form with `args`
**Source**: code.claude.com/docs/en/hooks, code.claude.com/docs/en/plugins/manifest-reference, code.claude.com/docs/en/hooks-guide

<a id="cc-hk-031"></a>
### CC-HK-031 [HIGH] Exec-Form Command With Embedded Arguments
**Requirement**: In exec form, `command` MUST be the executable only. Vendor text: "If `command` is a bare name with no path separator and contains whitespace alongside `args`, Claude Code logs a warning because the spawn will fail: there is no executable named `node script.js`. Move the extra tokens into `args`." and `shell` is "Ignored when `args` is set" (hooks, "Exec form and shell form", "Command hook fields")
**Detection**: command hook with `args` whose `command` contains whitespace and no `/` or `\` (error). `shell` set together with `args` is an info note.
**Fix**: Manual - move the extra words into `args`
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-032"></a>
### CC-HK-032 [HIGH] PowerShell Hook Placeholder Not Expanded
**Requirement**: A `shell: "powershell"` shell-form hook MUST reference the placeholders in a form PowerShell expands. Vendor text: "Don't write the bare `$CLAUDE_PROJECT_DIR` spelling in a PowerShell hook. PowerShell parses it as an undefined local variable and resolves it to `$null`, which leaves the script path without its project-root prefix." and "the placeholder works inside double-quoted strings but not inside single-quoted strings" (hooks, "Windows PowerShell tool")
**Detection**: shell-form hook with `shell: "powershell"` whose `command` has `$CLAUDE_PROJECT_DIR`, `$CLAUDE_PLUGIN_ROOT` or `$CLAUDE_PLUGIN_DATA` without braces (not `$env:`), or a `${CLAUDE_...}` placeholder inside a single-quoted string
**Fix**: Manual - write `${CLAUDE_PROJECT_DIR}` or `$env:CLAUDE_PROJECT_DIR` inside double quotes
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-033"></a>
### CC-HK-033 [HIGH] MCP Matcher Without Wildcard
**Requirement**: A tool-event matcher for an MCP server's tools MUST include the tool segment. Vendor text: "To match every tool from a server, append `.*` to the server prefix. The `.*` is required: a matcher like `mcp__memory` or `mcp__brave-search` contains only exact-match characters, so it is compared as an exact string and matches no tool." (hooks, "Match MCP tools")
**Detection**: on PreToolUse, PostToolUse, PostToolUseFailure, PermissionRequest and PermissionDenied, an exact-path matcher (only letters, digits, `_`, `-`, spaces, `,` and `|`) with an alternative `mcp__<server>` that has no second `__`
**Fix**: Auto-fix (unsafe) for a single-alternative matcher: change it to `mcp__<server>__.*`. The hook starts firing on that server's tools, so the fix changes behavior and requires opt-in.
**Source**: code.claude.com/docs/en/hooks

<a id="cc-hk-034"></a>
### CC-HK-034 [HIGH] Plugin Hook Names Own MCP Server by Bare Key
**Requirement**: A plugin's hooks MUST name the plugin's own MCP servers by their scoped names. Vendor text: "Tools from a plugin-bundled MCP server use a scoped server segment that includes the plugin name: `mcp__plugin_<plugin-name>_<server-name>__<tool>`. A matcher written against the bare server key never fires for these tools." (hooks, "Match MCP tools") and `server` "For a plugin-bundled server, this is the scoped name `plugin:<plugin-name>:<server-name>`, such as `plugin:my-plugin:db`, not the bare server key" (hooks, "MCP tool hook fields")
**Detection**: in a plugin's `hooks/hooks.json` (the plugin root has `.claude-plugin/`), collect the server keys from `.mcp.json` and inline `plugin.json` `mcpServers`; flag a matcher or `if` rule that names `mcp__<key>` and an `mcp_tool` hook whose `server` is a bare key
**Fix**: Manual - use `mcp__plugin_<plugin>_<server>__...` and `plugin:<plugin>:<server>`
**Source**: code.claude.com/docs/en/hooks, code.claude.com/docs/en/plugins/components

<a id="cc-hk-035"></a>
### CC-HK-035 [MEDIUM] Broad PermissionRequest Matcher
**Requirement**: A PermissionRequest hook SHOULD have a narrow matcher. Vendor text: "Keep the matcher as narrow as possible. Matching on `.*` or leaving the matcher empty would auto-approve every tool permission prompt, including file writes and shell commands." (hooks-guide, "Auto-approve specific permission prompts")
**Detection**: PermissionRequest group with no matcher, `""`, `*` or `.*`, unless every hook in the group is `async`/`asyncRewake` (background hooks can't decide)
**Fix**: Manual
**Source**: code.claude.com/docs/en/hooks-guide

---

## CLAUDE CODE RULES (SUBAGENTS)

> **Scope note (Claude Code v2.1.116 / v2.1.117)**: agent-frontmatter `hooks` and `mcpServers` fields are loaded both for subagent spawning and for main-thread sessions launched via `claude --agent <name>`. The validators below check the structure of those fields regardless of which execution mode loads them.

<a id="cc-ag-001"></a>
### CC-AG-001 [HIGH] Missing Name Field
**Requirement**: Local agent frontmatter REQUIRES a `name` field. Vendor text: "No `name`: Claude Code treats the file as documentation kept beside your agents." (sub-agents, "Subagent files Claude Code skips"). A file with agent frontmatter but no `name` is therefore not loaded as a subagent.
**Detection**: Parse frontmatter of a `.claude/agents/` file, check for `name`
**Fix**: [AUTO-FIX, unsafe] Add `name: agent-name` (from the file name) as the first line of the frontmatter. The line gets the indentation of the keys already there, and is offered only when re-parsing the edited frontmatter shows it with `name` added: not next to an empty `name:` key
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-002"></a>
### CC-AG-002 [HIGH] Missing Description Field
**Requirement**: Agent frontmatter REQUIRES `description` field
**Detection**: Parse frontmatter, check for `description`
**Fix**: [AUTO-FIX, unsafe] Add a `description: TODO - add agent description` placeholder as the first line of the frontmatter. The line gets the indentation of the keys already there, and is offered only when re-parsing the edited frontmatter shows it with `description` added: not next to an empty `description:` key
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-003"></a>
### CC-AG-003 [HIGH] Invalid Model Value
**Requirement**: model MUST be `sonnet`, `opus`, `haiku`, `fable`, a full `claude-*` model ID, or `inherit`. The sub-agents reference no longer says this field accepts every `--model` alias. `default`, `best`, `opusplan`, `sonnet[1m]`, and `opus[1m]` stay valid on skills (CC-SK-001) and are rejected here.
**Detection**: `!VALID_MODELS.contains(model) && !model.starts_with("claude-")`. The subagent list is separate from CC-SK-001.
**Fix**: Replace with valid value. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `model` changed: not for a value on several lines. A nested `model` or a `model:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/sub-agents, code.claude.com/docs/en/model-config

<a id="cc-ag-004"></a>
### CC-AG-004 [HIGH] Invalid Permission Mode
**Requirement**: permissionMode MUST be one of the six documented modes - `default`, `acceptEdits`, `plan`, `auto`, `dontAsk`, `bypassPermissions` - or `manual`: the `permissionMode` row lists "`manual` as an alias for `default`", and the permission-modes page says "The CLI accepts `manual` as an alias for `default` wherever you type the value" (neither page gives a minimum version for the alias any more). `delegate` is not a documented mode and is rejected.
**Detection**: `!VALID_PERMISSION_MODES.contains(permission_mode)`
**Fix**: Replace with valid value. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `permissionMode` changed: not for a value on several lines. A nested `permissionMode` or a `permissionMode:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/sub-agents, code.claude.com/docs/en/permission-modes

<a id="cc-ag-005"></a>
### CC-AG-005 [MEDIUM] Preloaded Skill Not Found or Not Preloadable
**Requirement**: Skills listed in `skills` SHOULD be ones Claude Code preloads. Claude Code skips missing or disabled skills with a debug warning, and the sub-agents reference says: "The full content of each listed skill is injected into the subagent's context at startup, up to the first 32 distinct names in the list." and "You can't preload skills that set `disable-model-invocation: true`" (sub-agents, "Preload skills into subagents")
**Detection**: Check project and user `.claude/skills/{name}/SKILL.md`, and for a plugin agent the plugin's own `skills/{name}/SKILL.md`. Reported at the `skills` key. Plugin-qualified references are left to plugin resolution; unresolved unqualified names get a warning because an enabled plugin may supply them. Also warn when the list has more than 32 distinct names, and when a project skill it names sets `disable-model-invocation: true`.
**Fix**: Check enabled plugins or add the skill to project or user skills; trim the list or drop `disable-model-invocation`.
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-006"></a>
### CC-AG-006 [MEDIUM] Tool/Disallowed Overlap
**Requirement**: Overlapping entries SHOULD be intentional. Claude Code applies disallowedTools first and removes tools listed in both fields.
**Detection**: Warn when `tools` intersects `disallowedTools`.
**Fix**: Remove redundant entries if unintended.
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-007"></a>
### CC-AG-007 [HIGH] Agent Parse Error
**Requirement**: Local agent frontmatter MUST begin on the first line and be valid YAML. Vendor text: "YAML that doesn't parse: Claude Code reads no fields from the file, skips it" and "An opening `---` that isn't the file's first line: Claude Code reads the file as having no frontmatter and treats it as documentation." (sub-agents, "Subagent files Claude Code skips"). Plugin agents with missing or malformed frontmatter load under their filename. `tools`/`disallowedTools` accept a comma/space-separated **string** (the canonical sub-agent form `tools: Read, Glob, Grep`) **or** a YAML list - both parse without error.
**Detection**: YAML parse error on agent frontmatter (error). One-line values that Claude Code quotes and reads on a second try (see AS-016), such as `description: Use when: asked`, are not an error. A local agents-directory file with no frontmatter on its first line, such as `agents/README.md`, gets an info note that Claude Code treats it as documentation.
**Fix**: Fix YAML syntax errors in agent frontmatter
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-008"></a>
### CC-AG-008 [HIGH] Invalid Memory Scope
**Requirement**: `memory` field MUST be `user`, `project`, or `local`
**Detection**: Check `memory` value against allowed list
**Fix**: Auto-fix (unsafe) - replace with closest valid memory scope. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `memory` changed: not for a value on several lines. A nested `memory` or a `memory:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-009"></a>
### CC-AG-009 [HIGH] Invalid Tool Name in Tools List
**Requirement**: Tool names in `tools` MUST match known Claude Code tools
**Detection**: Check each tool name against known tools list; MCP tools are accepted in both documented forms - server-only `mcp__<server>` and fully qualified `mcp__<server>__<tool>` (case-sensitive lowercase prefix), with globs allowed in the tool segment only
**Fix**: Use a known Claude Code tool name
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-010"></a>
### CC-AG-010 [HIGH] Invalid Tool Name in DisallowedTools
**Requirement**: Tool names in `disallowedTools` MUST match known Claude Code tools
**Detection**: Check each disallowed tool name against known tools list; MCP tools are accepted in both documented forms - server-only `mcp__<server>` and fully qualified `mcp__<server>__<tool>` (case-sensitive lowercase prefix), with globs allowed in the tool segment only
**Fix**: Use a known Claude Code tool name
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-011"></a>
### CC-AG-011 [HIGH] Invalid Hooks in Agent Frontmatter
**Requirement**: `hooks` object MUST follow the same schema as settings.json hooks
**Detection**: Validate hook types, required fields and event names for the pinned Claude Code version (`PreSkillShellCommand` requires v2.1.332).
**Fix**: Ensure hooks follow the settings.json hooks schema
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-012"></a>
### CC-AG-012 [MEDIUM] Bypass Permissions Warning
**Requirement**: Review `permissionMode: bypassPermissions`; since Claude Code 2.1.267 it takes effect only when the parent session already bypasses permissions and cannot escalate the parent mode
**Detection**: Check if permissionMode equals `bypassPermissions`
**Fix**: Review manually; no automatic rewrite of intent or permission behavior.
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-014"></a>
### CC-AG-014 [MEDIUM] Invalid Effort Value
**Requirement**: effort SHOULD be low, medium, high, xhigh, or max
**Detection**: Check effort field value
**Fix**: Auto-fix (unsafe) - replace with the closest valid effort value. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `effort` changed: not for a value on several lines. A nested `effort` or a `effort:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-015"></a>
### CC-AG-015 [MEDIUM] Invalid Isolation Value
**Requirement**: isolation SHOULD be "worktree"
**Detection**: Check isolation field value
**Fix**: Auto-fix (unsafe) - replace with `worktree`. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `isolation` changed: not for a value on several lines. A nested `isolation` or a `isolation:` line inside a block scalar is not what gets edited
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-017"></a>
### CC-AG-017 [MEDIUM] Invalid MaxTurns Value
**Requirement**: maxTurns SHOULD be a positive integer
**Detection**: Check maxTurns is > 0
**Fix**: Manual
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-019"></a>
### CC-AG-019 [MEDIUM] Unknown or Ignored Agent Frontmatter Field
**Requirement**: Agent frontmatter fields SHOULD be fields Claude Code reads, with values it accepts. Vendor text: "Multi-word field names use camelCase, such as `maxTurns` and `disallowedTools`, and must match the table exactly: Claude Code ignores a field it doesn't recognize without reporting an error." and, for `autoCompactWindow`, "set `autoCompactWindow` in its frontmatter to a token count of `100000` or more" and "Write the value as a plain integer such as `200000`, because in frontmatter Claude Code reads `200k` as 200, which is below the minimum. The subagent still loads and compacts as if the field were absent." (sub-agents, "Frontmatter reference", "Set the auto-compact window for one subagent")
**Detection**: keys not in the known agent fields (with a specific hint for a top-level `cacheTtl`, which belongs inside `experimental`), except that Cursor's documented `readonly` and `is_background` field names are accepted when Cursor is a selected tool, with their boolean values checked by CUR-014; an `autoCompactWindow` that is not an integer of at least 100000 (no upper bound is documented; a string such as `200k` is reported as ignored, not as a parse error). `experimental.cacheTtl` recognizes `5m` and `1h`; Claude Code ignores other values, so those are accepted; a non-map `experimental` value is a CC-AG-007 parse error. `mode` is reported like any other unknown key: the frontmatter table has no such row, and the 2.1.337 build checks agent frontmatter against a strict schema without it and names it in the table of keys it reports as "frontmatter keys Claude Code does not recognize or apply" (`["mode",null]`: reported, with no suggested spelling). `permissionMode` is the field that sets the permission mode.
**Fix**: Manual - remove or fix typo; write `autoCompactWindow` as a plain integer
**Source**: code.claude.com/docs/en/sub-agents, cursor.com/docs/subagents

<a id="cc-ag-020"></a>
### CC-AG-020 [HIGH] Invalid Local Agent Name
**Requirement**: Local Claude Code agent names MUST NOT start with `-`, contain `:`, or exceed 256 characters.
**Detection**: For local agents, flag a leading hyphen, reserved colon, or name longer than 256 characters. Plugin agents may use filename fallback.
**Fix**: Manual - use a local agent name of at most 256 characters without a leading hyphen or colon
**Source**: github.com/anthropics/claude-code/releases/tag/v2.1.218, code.claude.com/docs/en/sub-agents

<a id="cc-ag-021"></a>
### CC-AG-021 [MEDIUM] Subagent Descriptions Over Startup Budget
**Requirement**: The project's subagent descriptions SHOULD stay under the combined budget. Vendor text: "When the combined descriptions of your subagents, except the built-in ones, exceed 15,000 tokens, Claude Code shows a warning at startup with the total token count. Trim the `description` fields of your subagents, and move detail into each subagent's system prompt, which only loads when that subagent runs." (sub-agents) and "Each agent counts its name plus its `description` frontmatter." (errors)
**Detection**: sum of `name` plus `description` over the `.md` files in the `.claude/agents/` tree, estimated as characters / 4 (agnix's estimate; Claude Code's own count can differ, and user or plugin agents are not visible to a project lint). The first agent file in the tree reports the total once.
**Fix**: Manual
**Source**: code.claude.com/docs/en/sub-agents, code.claude.com/docs/en/errors

<a id="cc-ag-022"></a>
### CC-AG-022 [LOW] Subagent Inherits All Tools
**Requirement**: A subagent SHOULD get only the tools it needs. Vendor text: "Limit tool access: grant only necessary permissions for security and focus" (sub-agents, "Example subagents") and `tools` "Inherits every tool available to subagents if omitted."
**Detection**: agent with a `name` and neither `tools` nor `disallowedTools` (info)
**Fix**: Manual
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-023"></a>
### CC-AG-023 [MEDIUM] Duplicate Subagent Name
**Requirement**: Subagent names SHOULD be unique in a `.claude/agents/` tree. Vendor text: "Keep `name` values unique across subfolders. If two files under the same `.claude/agents/` directory declare the same name, Claude Code loads only one of them." (sub-agents, "Choose the subagent scope")
**Detection**: another `.md` file in the same tree (with frontmatter on its first line) declares the same top-level `name`; each duplicate is reported and names the others
**Fix**: Manual - rename all but one
**Source**: code.claude.com/docs/en/sub-agents

<a id="cc-ag-024"></a>
### CC-AG-024 [MEDIUM] disallowedTools Specifier Removes the Whole Tool
**Requirement**: `disallowedTools` SHOULD list whole tools. Vendor text: "A `disallowedTools` entry with a specifier, such as `Bash(git push *)`, still removes the whole tool from the subagent, not only the matching commands. To keep Bash and block specific commands, add a Bash deny rule such as `Bash(git push *)` to `permissions.deny` in your settings." and "The `Agent(agent_type)` allowlist syntax applies only to an agent running as the main thread with `claude --agent`. In a subagent definition, listing `Agent` in `tools` lets that subagent spawn subagents of its own while the depth limit allows it, but any type list inside the parentheses is ignored." (sub-agents, "Restrict which tools a subagent can use", "Restrict which subagents can be spawned")
**Detection**: a `disallowedTools` entry of the form `Tool(...)` (warning); an `Agent(...)` or `Task(...)` entry with a type list in `tools` (info, since agnix can't tell whether the file runs as the main thread), unless the agent sets `initialPrompt`, which only applies to a main session agent
**Fix**: Manual - move the pattern to `permissions.deny`
**Source**: code.claude.com/docs/en/sub-agents

---

## CLAUDE CODE RULES (OUTPUT STYLES)

Output-style files (`.claude/output-styles/*.md` or `~/.claude/output-styles/*.md`) customise Claude's response tone/format. The `keep-coding-instructions` frontmatter field was added in Claude Code v2.1.94. The output-styles page lists the fields `name`, `description`, `keep-coding-instructions`, and `force-for-plugin` ("Plugin output styles only"), and says: "All fields are optional, and field names use lowercase words separated by hyphens. A misspelled field is ignored without an error. If the YAML doesn't parse, the style still loads under its file name with no fields set".

<a id="cc-os-001"></a>
### CC-OS-001 [LOW] Output Style Missing Description
**Requirement**: Best practice: give the style a `description`. The field is optional ("All fields are optional"), but it is the text "shown in the `/config` picker".
**Detection**: Frontmatter parse - flag if `description` absent or whitespace-only
**Fix**: Manual - add a one-sentence summary
**Source**: code.claude.com/docs/en/output-styles

<a id="cc-os-002"></a>
### CC-OS-002 [HIGH] Output Style Invalid keep-coding-instructions Type
**Requirement**: `keep-coding-instructions` MUST be a YAML boolean (`true` or `false`): "Set to `true` to keep Claude Code's section of built-in software engineering instructions". Any other value does not keep them.
**Detection**: Frontmatter parse - reject string `"yes"`, number `1`, `null`, etc.
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: code.claude.com/docs/en/output-styles

<a id="cc-os-003"></a>
### CC-OS-003 [MEDIUM] Output Style Unknown Frontmatter Key
**Requirement**: Top-level frontmatter keys SHOULD be one of `name`, `description`, `keep-coding-instructions`: "A misspelled field is ignored without an error." `force-for-plugin` is reported with its own message, because it applies to "Plugin output styles only" and this rule sees only `.claude/output-styles/`.
**Detection**: Line scan - flag any other top-level key
**Fix**: Manual - remove or rename
**Source**: code.claude.com/docs/en/output-styles

<a id="cc-os-004"></a>
### CC-OS-004 [MEDIUM] Output Style Empty Body
**Requirement**: Output styles SHOULD have instructions after the closing `---` ("frontmatter for metadata, then the instructions for Claude"). An empty custom style adds nothing, and without `keep-coding-instructions: true` it also leaves out "Claude Code's section of built-in software engineering instructions".
**Detection**: Body lines after frontmatter are all whitespace
**Fix**: Manual - add the style's instructions
**Source**: code.claude.com/docs/en/output-styles

<a id="cc-os-006"></a>
### CC-OS-006 [HIGH] Invalid Output Style Frontmatter Syntax
**Requirement**: Output-style frontmatter MUST be valid YAML between two `---` delimiters: "If the YAML doesn't parse, the style still loads under its file name with no fields set".
**Detection**: YAML parse error or unclosed frontmatter. One-line values that Claude Code quotes and reads on a second try (see AS-016) are not an error.
**Fix**: Manual - fix the YAML syntax (close frontmatter, escape special chars, etc.)
**Source**: code.claude.com/docs/en/output-styles

<a id="cc-os-007"></a>
### CC-OS-007 [MEDIUM] outputStyle Case Mismatch
**Requirement**: The settings key `outputStyle` MUST match a style name exactly: "The value is case-sensitive, so write the built-in names as `Proactive`, `Concise`, `Explanatory`, and `Learning`. A value that doesn't match a style name exactly, such as `explanatory`, gives you the Default style."
**Detection**: In Claude settings files, flag a string `outputStyle` that equals a built-in style name (or `default`) case-insensitively but not exactly, or the name or file stem of an output style in the project's `.claude/output-styles/` with different case. Unknown names are not reported, because user-level and plugin styles are not visible.
**Fix**: [AUTO-FIX, unsafe] Replace the value with the exact style name. It selects that style instead of Default, so it changes behavior.
**Source**: code.claude.com/docs/en/output-styles

---

## CLAUDE CODE RULES (MEMORY)

<a id="cc-mem-001"></a>
### CC-MEM-001 [HIGH] Invalid Import Path
**Requirement**: @import paths MUST exist on filesystem. Both relative and absolute paths are allowed, including home-directory imports such as `@~/.claude/my-project-instructions.md` (the documented way to share personal instructions across worktrees); Claude Code gates external imports behind a one-time approval dialog rather than rejecting them. Path shape is only rejected for non-memory files (REF-001), where no spec sanctions escaping the project root. A relative path that leaves the project by `..` or through a symlink is an external import too: "An import in a project-level memory file is external when its path resolves outside your working directory". A backslash-escaped space is part of the path: "To import a file whose path contains spaces, put a backslash before each space."
**Detection**: Extract `@path` references (code spans and fences skipped, `\ ` read as a space), check existence. A relative path is resolved from the folder of the importing file only: "Relative paths resolve relative to the file containing the import, not the working directory." For a target outside the project this rule and REF-001 check only that it exists. CC-MEM-014 and CC-MEM-022 read it to measure its size. The `@` starts an import at the start of a text, after whitespace, after an emphasis marker (`**@a.md**`) or after an HTML tag, as in Claude Code 2.1.358. After a quote, a bracket or any other character it is text, so `"@babel/core.js"`, `(@a.md)` and `\@a.md` are not imports
**Fix**: Show error with resolved path
**Source**: code.claude.com/docs/en/memory

<a id="cc-mem-002"></a>
### CC-MEM-002 [HIGH] Circular Import
**Requirement**: @imports MUST NOT create circular references
**Detection**: Build import graph, detect cycles
**Fix**: Show cycle path
**Source**: code.claude.com/docs/en/memory

<a id="cc-mem-003"></a>
### CC-MEM-003 [HIGH] Import Depth Exceeds 4
**Requirement**: @import chain MUST NOT exceed 4 hops - "Imported files can recursively import other files, with a maximum depth of four hops."
**Detection**: Track import depth during resolution
**Fix**: Flatten import hierarchy
**Source**: code.claude.com/docs/en/memory

<a id="cc-mem-004"></a>
### CC-MEM-004 [MEDIUM] Invalid Command Reference
**Requirement**: npm scripts referenced in CLAUDE.md or CLAUDE.local.md SHOULD exist in package.json. The memory page's prompt audit looks for "references to files or commands that don't exist".
**Detection**: Extract `npm run <script>`, check the package.json of the project the memory file belongs to (the parent of `.claude/` for `.claude/CLAUDE.md`)
**Fix**: Show available scripts
**Source**: code.claude.com/docs/en/memory ("Audit your instruction files")

<a id="cc-mem-010"></a>
### CC-MEM-010 [MEDIUM] README Duplication
**Requirement**: Best practice: CLAUDE.md SHOULD NOT repeat the README. Claude Code's best practices: "the file works best when it only holds what Claude couldn't work out from the code itself" and "Only write down what Claude can't find by reading the repo, or what it would otherwise spend time rediscovering every session."; the memory page says `/doctor` "cuts content Claude can derive from the codebase". The 40 percent word-overlap threshold is an agnix heuristic.
**Detection**: Word-set Jaccard similarity between CLAUDE.md (or CLAUDE.local.md) and the project's README.md above 40 percent
**Fix**: Remove duplicated sections
**Source**: code.claude.com/docs/en/best-practices, code.claude.com/docs/en/memory

<a id="cc-mem-011"></a>
### CC-MEM-011 [HIGH] Invalid Paths Glob in Rules
**Requirement**: Glob patterns in `.claude/rules/**/*.md` frontmatter `paths` MUST be valid. `paths` "Accepts a YAML list or a comma-separated string". "A pattern with a `[` that can't be read as a bracket expression, such as `photos [2024/**`, is invalid: it matches nothing". Frontmatter that does not parse is reported too: "If the YAML between the markers doesn't parse, Claude Code ignores the frontmatter and loads the rule as if it had no `paths`."
**Detection**: Parse YAML frontmatter; split a scalar `paths` string on commas outside brace groups; validate each pattern. Backslash escapes such as `photos \[2024/**` are valid. An unquoted one-line glob such as `paths: **/*.ts` is valid too: Claude Code quotes it and parses again (see AS-016). As a list item (`- **/*.ts`) it is not recovered, and the rule loads everywhere.
**Fix**: Manual - fix glob syntax
**Source**: code.claude.com/docs/en/memory

<a id="cc-mem-012"></a>
### CC-MEM-012 [MEDIUM] Rules File Unknown Frontmatter Key
**Requirement**: `.claude/rules/*.md` frontmatter SHOULD only contain known keys: "`paths` is the only field Claude Code reads from a rule; any other field is ignored without an error."
**Detection**: Parse YAML frontmatter, flag keys not in known set
**Fix**: Auto-fix (unsafe) - remove the unknown key with every line of its value (block scalar, nested map, list). Offered only when re-parsing the edited frontmatter shows that nothing but this key is gone; not for a repeated key. A comment line after the value stays
**Source**: code.claude.com/docs/en/memory

<a id="cc-mem-014"></a>
### CC-MEM-014 [MEDIUM] Instruction File Exceeds 200 Lines
**Requirement**: Each instruction file SHOULD stay under 200 lines: "**Size**: target under 200 lines per CLAUDE.md file. Longer files consume more context and reduce adherence." The "My CLAUDE.md is too large" section adds: "Files over 200 lines consume more context and may reduce adherence." That sentence names no file type; applying the number to each rules file and `@path` import is agnix's reading. Splitting does not help on its own: "Imports help you organize a long file but don't reduce its context cost, because imported files load together with the CLAUDE.md that imports them."
**Detection**: Count all lines (blank lines included) of CLAUDE.md, `.claude/CLAUDE.md`, CLAUDE.local.md and `.claude/rules/**/*.md`, and of files a memory file imports with `@path`. Block-level HTML comments in CLAUDE.md ("stripped before the content is injected"; a comment without its `-->` is not stripped) and rule frontmatter ("Claude Code removes the frontmatter before loading the rule") are not counted. An oversized import is reported at its `@path` line.
**Fix**: Manual - move part-of-codebase guidance into path-scoped `.claude/rules/` files and multi-step procedures into skills
**Source**: code.claude.com/docs/en/memory

<a id="cc-mem-015"></a>
### CC-MEM-015 [LOW] Always-Loaded Instructions Exceed Combined Size
**Requirement**: Instruction files loaded at launch SHOULD stay within a combined size: "You also see a warning when files under that size add up past a combined limit." Here "that size" is the per-file warning, which "starts at 40,000 characters per file" with a 200K context window. Claude Code does not document the combined limit; its changelog only says that the notice now also counts "instruction files together, so many mid-sized files and @-imports are caught". The 400-line threshold is an agnix heuristic.
**Detection**: For each project directory, sum the lines of CLAUDE.md, `.claude/CLAUDE.md`, CLAUDE.local.md, every `.claude/rules/**/*.md` without `paths` ("Rules without `paths` frontmatter are loaded at launch with the same priority as `.claude/CLAUDE.md`."), and the files they import (four hops, each file once). Report on the directory's first memory file when at least two files total more than 400 lines.
**Fix**: Manual - give part-of-codebase rules a `paths` field, move procedures into skills, trim content Claude can derive from the code
**Source**: code.claude.com/docs/en/memory ("My CLAUDE.md is too large")

<a id="cc-mem-016"></a>
### CC-MEM-016 [MEDIUM] MEMORY.md Exceeds Load Limit
**Requirement**: A MEMORY.md index MUST fit the load limit: "While auto memory is on, the first 200 lines or 25KB of `MEMORY.md`, whichever comes first, load at session start." and "everything past the limit is dropped on the next load". Subagent memory loads the same way: "The subagent's system prompt also includes the first 200 lines or 25KB of `MEMORY.md`". The docs do not say whether 25KB is 25,000 or 25,600 bytes; agnix uses 25,600.
**Detection**: `MEMORY.md` under `.claude/agent-memory/<agent>/`, `.claude/agent-memory-local/<agent>/` or `.claude/projects/<project>/memory/` with more than 200 lines or 25,600 bytes. Reported at the first line that is not loaded.
**Fix**: Manual - keep one line per entry, move detail into topic files, merge or drop stale entries
**Source**: code.claude.com/docs/en/memory, code.claude.com/docs/en/sub-agents

<a id="cc-mem-017"></a>
### CC-MEM-017 [LOW] Emphasis Overuse
**Requirement**: Best practice: write instructions plainly instead of piling on emphasis. Claude Code's best practices list "Add IMPORTANT or ALL CAPS to instructions Claude keeps missing" as advice to stop following: "Older models sometimes needed the emphasis. Current ones follow a plainly worded line, and piling on emphasis mostly makes Claude over-apply the rule. If it's a rule that can't bend, turn it into a hook or a deny rule. If the line is getting lost in a long file, the file needs to be shorter." Anthropic's prompting guide adds: "The fix is to soften any aggressive language. Where you might have said "CRITICAL: You MUST use this tool when...," you can use more normal prompting such as "Use this tool when..." instead." The earlier advice to emphasize the one line Claude keeps skipping is on neither page any more. The threshold of more than 5 emphasized lines is an agnix heuristic for piling on; a file with a few emphasized lines is not reported.
**Detection**: In CLAUDE.md, CLAUDE.local.md and `.claude/rules/**/*.md`, count lines outside code and HTML comments with an all-caps IMPORTANT, CRITICAL, MUST, NEVER, ALWAYS, MANDATORY or DO NOT. Documents that cite RFC 2119 or RFC 8174 are skipped.
**Fix**: Manual - write the instructions plainly; turn a rule that can't bend into a hook or a deny rule, and shorten a file in which lines get lost
**Source**: code.claude.com/docs/en/best-practices, platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices

<a id="cc-mem-018"></a>
### CC-MEM-018 [LOW] AGENTS.md Not Imported
**Requirement**: A CLAUDE.md SHOULD import AGENTS.md rather than tell Claude to read it: "**A `CLAUDE.md` that tells Claude in words to read `AGENTS.md`**: Claude sees `AGENTS.md` only if it decides to open the file. Delete the `CLAUDE.md` so Claude reads `AGENTS.md` directly, or replace the sentence with an `@AGENTS.md` import." A CLAUDE.local.md alone also hides AGENTS.md: "Because `CLAUDE.local.md` counts, adding one to keep your own uncommitted instructions in a project that relies on `AGENTS.md` stops Claude from reading `AGENTS.md` for you."
**Detection**: An AGENTS.md sits in the memory file's project directory and the file has no `@AGENTS.md` import. For CLAUDE.md: prose such as "Read AGENTS.md" or "see the `AGENTS.md` file" outside code blocks. For CLAUDE.local.md: no CLAUDE.md or `.claude/CLAUDE.md` in that directory or any directory above it.
**Fix**: Manual - add `@AGENTS.md`, or set Project instructions to `claude-md-and-agents-md`
**Source**: code.claude.com/docs/en/memory

<a id="cc-mem-019"></a>
### CC-MEM-019 [MEDIUM] Import Path Quoted or Split by a Space
**Requirement**: An import path with spaces MUST escape them: "Without the backslashes, the path ends at the first space, even when the import is on a line of its own. A path wrapped in quotes isn't imported at all, with or without the backslashes."
**Detection**: Outside code and comments: `@"path"` or `@'path'` whose path exists; `@name more words` where `name` does not exist but the name joined with the following words does.
**Fix**: Manual - remove the quotes and write `@Design\ Docs/api-conventions.md`
**Source**: code.claude.com/docs/en/memory ("Import additional files")

<a id="cc-mem-020"></a>
### CC-MEM-020 [LOW] Personal Claude File Not Gitignored
**Requirement**: Personal files SHOULD be gitignored: "Add `CLAUDE.local.md` to your `.gitignore` so it isn't committed." For a hand-made `.claude/settings.local.json`: "If you created the file by hand and Claude Code hasn't written to it yet, add it to `.gitignore` yourself." Local subagent memory in `.claude/agent-memory-local/` "shouldn't be checked into version control".
**Detection**: Inside a git repository, CLAUDE.local.md, `.claude/agent-memory-local/<agent>/MEMORY.md` or `.claude/settings.local.json` that no `.gitignore` from the repository root down, `.git/info/exclude`, or global Git excludes file (`core.excludesFile`) ignores.
**Fix**: Manual - add the file to `.gitignore`
**Source**: code.claude.com/docs/en/memory, code.claude.com/docs/en/settings, code.claude.com/docs/en/sub-agents

<a id="cc-mem-021"></a>
### CC-MEM-021 [LOW] Directory Tree or File Listing in CLAUDE.md
**Requirement**: Best practice: leave out content Claude can derive from the code. The best-practices page lists "Describe your architecture and file layout in `CLAUDE.md`" among advice that no longer holds ("Claude reads the repo itself. Only write down what isn't in there."), and `/doctor` "cuts content Claude can derive from the codebase, such as directory layouts, dependency lists, and architecture overviews". A short layout note is fine ("project layout" is among the facts to keep), so the thresholds (a 20-line tree, a 15-item file listing) are agnix heuristics.
**Detection**: In CLAUDE.md, the longest run of directory-tree lines (`├──`, `└──`, `│`, `|-- `) of at least 20 lines, or at least 15 consecutive list items of the form `` - `path/file.ext` - description ``
**Fix**: Manual - keep pitfalls, rationale and conventions; cut the listing
**Source**: code.claude.com/docs/en/best-practices, code.claude.com/docs/en/memory

<a id="cc-mem-022"></a>
### CC-MEM-022 [MEDIUM] Instruction File Exceeds Character Limit
**Requirement**: An instruction file SHOULD stay within Claude Code's per-file character limit: "When a subdirectory `CLAUDE.md` or a rules file that loads on demand is over a per-file size limit, Claude receives only the start of it." The limit follows the context window: 40,000 characters at 200K; at 1M, "200,000 characters on Claude Opus 4.6 and Claude Sonnet 4.6, and 150,000 characters on later models". A file that loads at launch is not on that list; for it, "With a 200K context window, the warning starts at 40,000 characters per file" in `/status`.
**Detection**: Count the characters (Unicode code points; a line ending, LF or CRLF, counts as one) of CLAUDE.md, `.claude/CLAUDE.md`, CLAUDE.local.md and `.claude/rules/**/*.md`, and of files a memory file imports with `@path`, directly or through other imports ("a maximum depth of four hops"). An import is reported at the `@path` line in the memory file that leads to it. Over 150,000 is a warning; 40,001 to 150,000 is an info, because current models default to a 1M window and only 200K sessions are affected. Teams on a 200K window can raise it with `[rules.severity]`. Block-level HTML comments in CLAUDE.md and rule frontmatter are not counted, as in CC-MEM-014. A comment without its `-->` is counted: the 2.1.112 source strips only closed comments, and the docs do not cover the case. The docs also do not say whether the limit applies before or after comments and frontmatter are removed, so the count can be lower than `wc -m`, which also counts CRLF as two. Not reported when `[tool_versions] claude_code` pins a release before 2.1.309, which "didn't apply this limit to files that load on demand"; the docs give no version for the `/status` threshold, so older pins get no launch-time finding either. CC-MEM-014 can report the same file: it checks the 200-line advice, not this limit.
**Fix**: Manual - trim the file, or move part of it into separate `.claude/rules/` files, "which each count against the limit on their own"
**Source**: code.claude.com/docs/en/memory ("Claude ignores the end of my subdirectory CLAUDE.md", "My CLAUDE.md is too large"), code.claude.com/docs/en/model-config

---

## AGENTS.MD RULES (CROSS-PLATFORM)

<a id="agm-001"></a>
### AGM-001 [MEDIUM] Valid Markdown Structure
**Requirement**: AGENTS.md is "just standard Markdown". An unclosed code fence is defined Markdown, not a syntax error (CommonMark: "the code block contains all of the lines after the opening code fence until the end of the containing block (or document)"), but it is almost always a mistake: every later line is read as code. A warning.
**Detection**: Fences follow CommonMark: three or more backticks or tildes with at most three spaces of indentation, closed by a fence of the same character, at least as long, with no info string. Also reports `[text](` links with no closing parenthesis.
**Fix**: [AUTO-FIX, unsafe] Append a closing fence matching the opening one at the end of the file (this keeps the current reading; the right place is usually earlier)
**Source**: agents.md, spec.commonmark.org/0.31.2 (Fenced code blocks)

<a id="agm-002"></a>
### AGM-002 [LOW] Missing Section Headers
**Requirement**: A long AGENTS.md SHOULD group instructions under headings. agents.md makes headings optional ("Use any headings you like"; "Are there required fields? No.") and suggests sections ("Add sections that help an agent work effectively with your project."); Claude Code: "Organized sections are easier for Claude to follow than dense paragraphs." The 50-line threshold is an agnix heuristic.
**Detection**: More than 50 non-blank lines and no Markdown heading. Info level.
**Fix**: Add headings for the main sections
**Source**: agents.md, code.claude.com/docs/en/memory

<a id="agm-004"></a>
### AGM-004 [LOW] Missing Project Context
**Requirement**: The repository-root AGENTS.md SHOULD describe the project: "Project overview" is among the agents.md "Popular choices"; Copilot: "Provide an overview of the project you're working on, including its purpose, goals, and any relevant background information." Nested AGENTS.md files describe a package and are not checked.
**Detection**: Root AGENTS.md (the lint root or a directory holding `.git`) without a project, overview or about heading and without phrases such as "this project". Info level.
**Fix**: Add a short overview of the project and its tech stack
**Source**: agents.md, docs.github.com Copilot response customization

<a id="agm-007"></a>
### AGM-007 [LOW] Root AGENTS.md Lists No Build or Test Command
**Requirement**: The repository-root AGENTS.md SHOULD list the commands agents run: "Build and test commands" is among the agents.md "Popular choices", and agents run the checks a file lists ("Yes—if you list them."). Amp: "Amp looks in `AGENTS.md` files for guidance on codebase structure, build/test commands, and conventions."
**Detection**: Root AGENTS.md (the lint root or a directory holding `.git`) next to a build manifest or task file (`package.json`, `Cargo.toml`, `pyproject.toml`, `go.mod`, a Makefile or justfile, `pom.xml`, a `.sln`, ...; a notes or knowledge-base repository has nothing to build) with no heading about build, test, setup, commands or development, no common runner command (`npm test`, `cargo test`, `pytest`, `make`, `go test`, ...) and no link or @-mention of CONTRIBUTING.md, DEVELOPMENT.md, a Makefile or package.json. Empty files are left to other rules. Info level.
**Fix**: No auto-fix - add a Build and test section
**Source**: agents.md, ampcode.com/docs/customize/agents-md

<a id="agm-008"></a>
### AGM-008 [LOW] Legacy AGENT.md Without AGENTS.md
**Requirement**: A legacy AGENT.md SHOULD be renamed to AGENTS.md: "Rename existing files to AGENTS.md and create symbolic links for backward compatibility" (`mv AGENT.md AGENTS.md && ln -s AGENTS.md AGENT.md`). Amp reads AGENT.md only when a directory has no AGENTS.md; the other AGENTS.md readers do not read it. A migration note.
**Detection**: Project-level: an `AGENT.md` in a directory with no `AGENTS.md`. Info level.
**Fix**: No auto-fix - rename the file and keep a symbolic link for older tools
**Source**: agents.md, ampcode.com/docs/customize/agents-md

<a id="agm-009"></a>
### AGM-009 [LOW] Nested AGENTS.md Without a Root AGENTS.md
**Requirement**: A repository with nested AGENTS.md files SHOULD also have one at the root: "Create an AGENTS.md file at the root of the repository." and "Place another AGENTS.md inside each package".
**Detection**: Project-level, when the lint root holds `.git`: at least one nested AGENTS.md and no AGENTS.md or AGENTS.override.md at the root. Reported on the shallowest nested file. Info level.
**Fix**: No auto-fix - add a root AGENTS.md with the project-wide guidance
**Source**: agents.md

## CLAUDE CODE RULES (PLUGINS)

<a id="cc-pl-001"></a>
### CC-PL-001 [HIGH] Plugin Manifest Not in .claude-plugin/
**Requirement**: The manifest is optional. When present, plugin.json MUST be in `.claude-plugin/`: "Save the manifest at `.claude-plugin/plugin.json` under the plugin root." (plugins manifest reference, "Manifest file"). GitHub Copilot reads a `plugin.json` at the plugin root: "Agent Plugins requires the manifest at the plugin root" and "Legacy plugins: `.plugin/plugin.json`, `plugin.json`, `.github/plugin/plugin.json`, or `.claude-plugin/plugin.json` (checked in this order)" (Copilot CLI plugin reference, "`plugin.json`", "File locations"); VS Code lists the Copilot format as a root `plugin.json` and "The Copilot format is used as the default when no other format marker is found" (agent plugin reference, "Plugin formats").
**Detection**: A plugin.json outside `.claude-plugin/` (the Codex, Copilot and Cursor manifest directories have their own rules). No CC-PL rule runs on it when it is an Agent Plugins or Copilot manifest: its `$schema` starts with `https://agent-plugins.org/schemas/` ("Copilot CLI recognizes the canonical `$schema` values for Agent Plugins ... opting a plugin into Agent Plugins semantics"); a `.claude-plugin/plugin.json` sits beside it; a `com.github.copilot/` directory sits beside it ("Copilot CLI reads its client-specific components from the `com.github.copilot` directory"); a root `mcp.json` declares an Agent Plugins `$schema` ("The root `mcp.json` must declare a recognized Agent Plugins `$schema` version"); or it has a field only Copilot documents (`extensions`, `category`, `tags`) and none only Claude Code documents. It is an error when the file is a Claude Code manifest: it has a field only Claude Code documents (`userConfig`, `channels`, `settings`, `dependencies`, `optionalDependencies`, `defaultEnabled`, `displayName`, `outputStyles`, `workflows`, `experimental`, `themes`, `monitors`, `types`, `metadata` or a directory listing field), or the run selects Claude Code and not GitHub Copilot (`tools`, or the deprecated `target = "ClaudeCode"`); the other CC-PL checks then run too. Otherwise it is a warning and the other CC-PL checks are skipped, because GitHub Copilot may read the file under its own rules.
**Fix**: Move a Claude Code manifest to `.claude-plugin/plugin.json`; leave a GitHub Copilot manifest where it is
**Source**: code.claude.com/docs/en/plugins/manifest-reference, docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference, code.visualstudio.com/docs/agents/reference/agent-plugin-reference

<a id="cc-pl-002"></a>
### CC-PL-002 [HIGH] Components in .claude-plugin/
**Requirement**: No component directory may be inside `.claude-plugin/`: "Put every other plugin file at the plugin root, not inside `.claude-plugin/`. That includes `skills/`, `commands/`, and `hooks/`." The checked set is eight of the default locations in the "Standard layout" table, which also lists `bin/`, the manifest and the `.mcp.json` and `.lsp.json` files: `commands/`, `agents/`, `skills/`, `workflows/`, `output-styles/`, `themes/`, `monitors/`, and `hooks/`.
**Detection**: Check for each of those eight directories under `.claude-plugin/`
**Fix**: Move to plugin root
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-003"></a>
### CC-PL-003 [LOW] Invalid Semver
**Requirement**: Semver is an optional interoperability recommendation for plugins consumed through version-constrained dependencies. Claude Code accepts arbitrary version strings and does not check manifest versions against semver.
**Detection**: Warn when a non-empty version string does not parse as semver, including prerelease and build forms. This is advice, not a loader rejection.
**Fix**: Suggest valid semver. Partial versions can be normalized with an unsafe autofix because changing a version string can change dependency resolution.
**Source**: code.claude.com/docs/en/plugins/manifest-reference#version, code.claude.com/docs/en/plugins/dependencies#tag-plugin-releases-for-version-resolution

<a id="cc-pl-004"></a>
### CC-PL-004 [HIGH] Missing Required Plugin Field
**Requirement**: plugin.json REQUIRES name ("`name` is the only required key.")
**Detection**: Parse JSON and report a missing, empty or non-string name as an error
**Fix**: Add the name field
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-005"></a>
### CC-PL-005 [HIGH] Empty Plugin Name
**Requirement**: name field MUST NOT be empty
**Detection**: `name.trim().is_empty()`
**Fix**: Auto-fix (unsafe) - set a blank `name` to the placeholder `my-plugin`, on the top-level `name` where the parsed manifest has it (also next to an `author.name`). Otherwise add the name by hand
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-006"></a>
### CC-PL-006 [HIGH] Plugin Parse Error
**Requirement**: plugin.json MUST be valid JSON
**Detection**: JSON parse error on plugin.json
**Fix**: Fix JSON syntax errors in plugin.json
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-007"></a>
### CC-PL-007 [HIGH] Invalid Component Path
**Requirement**: Paths in every documented path-bearing manifest field MUST be relative to the plugin root, start with `./`, stay inside the plugin root and exist. Vendor text: "Every component path in a manifest is relative to the plugin root and must start with `./`. A path such as `commands/foo.md` fails validation.", "`agents` entries must be `.md` files, and `skills` entries must be directories." and "Every component path must resolve inside the plugin root and must exist." (plugins manifest reference, "Path rules", "Path-only fields", "Containment and existence"). The full set is `commands`, `agents`, `skills`, `workflows`, `hooks`, `mcpServers`, `outputStyles`, `lspServers`, `experimental.themes`, and `experimental.monitors`. Claude Code 2.1.221+ explicitly accepts `skills: "."` for a root-level `SKILL.md`. `mcpServers` also accepts a valid HTTPS URL ending in `.mcpb` or `.dxt`. agnix conservatively limits its URL exception to this field and literal bundle endpoints without query or fragment suffixes; this scope does not establish whether upstream loads URLs with those suffixes.
**Detection**: Check path fields for absolute paths (`/`, `C:\`), parent traversal (`..`), or a missing `./` prefix; exempt the documented `skills: "."` root path. For a manifest in `.claude-plugin/`, also report `agents` entries that are not `.md` paths (directories and inline objects), `skills` entries that name a `.md` file, and `./` paths that don't exist under the plugin root (paths with `$` placeholders are skipped).
**Fix**: Prepend `./` to relative paths other than the root `skills: "."` form [safe autofix]. The edit is made on the reported string where the parsed manifest has it: the value of the field, or the entry of a list. A string written with escapes gets no edit
**Source**: code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.221

<a id="cc-pl-008"></a>
### CC-PL-008 [HIGH] Component Inside .claude-plugin
**Requirement**: Component paths in manifest MUST NOT point inside `.claude-plugin/` directory
**Detection**: Check if path fields reference `.claude-plugin/` subdirectories
**Fix**: Suggest moving components to plugin root
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-009"></a>
### CC-PL-009 [MEDIUM] Invalid Author Object
**Requirement**: If `author` field is present, `author.name` SHOULD be a non-empty string
**Detection**: Check `author.name` exists and is non-empty when `author` is present. Since Claude Code v2.1.326 a malformed display field such as `author` is ignored with a note ("Added a note in `/plugin` and `claude plugin list` when a malformed `plugin.json` field such as `author` or `homepage` is ignored"), and "enabled plugins that were refused for a malformed `plugin.json` display field ... now load, with their hooks and MCP servers"; the finding stays a warning because the broken field still surfaces to administrators.
**Fix**: Manual fix required
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-010"></a>
### CC-PL-010 [MEDIUM] Invalid Homepage URL
**Requirement**: If `homepage` is present, it MUST parse as a URL. Vendor text: "Documentation URL. Must parse as a URL" (plugins manifest reference, "Fields"; the row ended "or the plugin fails to load" in the 2026-11-19 capture and no longer does). Claude Code v2.1.326 changed the failure: "Changed enabled plugins that were refused for a malformed `plugin.json` display field: they now load, with their hooks and MCP servers", with a note naming the ignored field. The practical effect on current CLI is a broken documentation link, so the rule is a warning (matching CC-PL-009's display-field class), not a load failure.
**Detection**: `url::Url::parse(homepage)` fails, or `homepage` is not a string (warning). A URL that parses but isn't `http` or `https` gets an info note, since the doc only says "parse as a URL". An empty string is not reported.
**Fix**: Manual fix required
**Source**: code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.326

<a id="cc-pl-011"></a>
### CC-PL-011 [HIGH] LSP Server Missing Required Fields
**Requirement**: LSP servers MUST have command and extensionToLanguage
**Detection**: Check lspServers entries for required fields
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-012"></a>
### CC-PL-012 [MEDIUM] Invalid UserConfig Key
**Requirement**: userConfig keys SHOULD be valid identifiers
**Detection**: Check keys match identifier pattern
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-013"></a>
### CC-PL-013 [MEDIUM] Channel Missing Server Reference
**Requirement**: channels entries SHOULD have server field
**Detection**: Check each channel has server key
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-014"></a>
### CC-PL-014 [MEDIUM] Plugin Agent Field Ignored
**Requirement**: Plugin agent files SHOULD NOT set fields Claude Code ignores for plugin agents. Vendor text: "Ignored fields: `permissionMode`, `hooks`, `mcpServers`, and `initialPrompt`. An agent file can't add hooks or MCP servers on its own, so add those as plugin hooks and MCP servers instead" (plugins components, "Frontmatter fields in plugin agents")
**Detection**: frontmatter of an agent Markdown file under a plugin's `agents/` directory (the plugin root has `.claude-plugin/`) sets `permissionMode`, `hooks`, `mcpServers` or `initialPrompt`. Inline agent objects in `plugin.json` are not a documented shape ("`agents` entries must be `.md` files") and are reported by CC-PL-007.
**Fix**: Manual - remove the field, or declare hooks and MCP servers at plugin level
**Source**: code.claude.com/docs/en/plugins/components, code.claude.com/docs/en/sub-agents

<a id="cc-pl-015"></a>
### CC-PL-015 [MEDIUM] Default Component Folder Shadowed by Manifest
**Requirement**: If a root default component folder for a **replace-semantics** field exists, `plugin.json` SHOULD include that folder in the matching manifest field or avoid overriding that field. Per the "How each key combines with its default location" section of the plugins reference, only `commands`, `agents`, `workflows`, `outputStyles`, `experimental.themes`, and `experimental.monitors` replace their default. `skills` **adds** to the default scan (the default `skills/` directory is always scanned), and `hooks`/`mcpServers`/`lspServers` have their own merge rules, so none of those can shadow and none are checked.
**Detection**: Check `.claude-plugin/plugin.json` for a replace-semantics component field while the matching root folder exists and none of the configured paths is that folder or lies inside it. A path inside the folder means it is in use: "`"commands": ["./commands/deploy.md"]` names a file in the default folder and produces no warning". Folder names differ from manifest keys for `outputStyles` (`output-styles/`) and the `experimental.*` keys (`themes/`, `monitors/`).
**Fix**: Manual - use the folder in the manifest field (`./commands`, `./output-styles`, `./themes`), an `.md` file in it for `agents`, or `./monitors/monitors.json` for `experimental.monitors`; or move the files into a configured component path.
**Source**: code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.140

---

<a id="cc-pl-016"></a>

### CC-PL-016 [MEDIUM] Plugin Name Not Kebab-Case
**Requirement**: A plugin manifest `name` SHOULD be a kebab-case identifier - lowercase letters, digits, and hyphens, with no spaces, no leading or trailing hyphen, and no doubled hyphen.
**Detection**: Reject spaces, `@`, `:`, path separators, control and invisible characters. Warn for other accepted names that are not kebab-case, such as uppercase letters or underscores.
**Fix**: Manual - rename the plugin.
**Source**: code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.247

<a id="cc-pl-017"></a>
### CC-PL-017 [MEDIUM] Unknown Plugin Manifest Field
**v2.1.323 refresh**: Accept the new `engines` top-level field: "Added `engines[\"claude-code\"]` to `plugin.json`: plugins outside their stated Claude Code version range are not installed, updated or loaded" (v2.1.323 release notes; the manifest reference table now has an `engines` row: "Requires Claude Code v2.1.323 or later").
**v2.1.331 refresh**: Accept the new `optionalDependencies` top-level field: "Added `optionalDependencies` to plugin manifests: plugins that install with the plugin listing them and can be disabled or uninstalled on their own" (v2.1.331 release notes; the manifest reference has not caught up yet).
**v2.1.328 refresh (2026-12-02)**: Accept the `network` top-level field: "| `network` | Object | The hosts your plugin reaches, such as `"network": { "hosts": ["api.example.com"] }`, in `sandbox.network.allowedDomains` syntax. `claude plugin validate` lists them. The field doesn't allow or block any host. Requires Claude Code v2.1.328 or later |" (manifest reference, read 2026-12-02; the v2.1.328 release notes do not name it). Test `claude_code_021328_accepts_plugin_network_field`. The key also joins `CLAUDE_ONLY_FIELDS`, so a manifest outside `.claude-plugin/` whose only distinctive Claude Code field is `network` is classified as Claude Code's (the location check CC-PL-001 runs) - GitHub Copilot's plugin reference documents no `network` key.
**Requirement**: Manifest keys SHOULD match the documented top-level fields. Claude Code strips unknown keys at load time.
**Detection**: Warn for keys outside the manifest reference, including misspellings such as `homepag`.
**Fix**: Correct the key spelling or remove it.
**Source**: code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.323, github.com/anthropics/claude-code/releases/tag/v2.1.331

<a id="cc-pl-018"></a>
### CC-PL-018 [HIGH] Reserved Plugin Name
**Requirement**: A plugin name MUST NOT pass as one of Anthropic's own. Vendor text: "`claude plugin validate` also checks that the name doesn't pass as one of Anthropic's own plugins. The check ignores case and treats any run of separators as one", with "Starts with `claude-`, `anthropic-`, `anthropics-`, or `cc-plugin-` | Error", "Is `claude`, `anthropic`, `anthropics`, `claude-code`, or `claude-mods` | Error", "Puts `official` beside `claude` or `anthropic`, such as `official-claude-tools` | Error" and "Has `claude`, `anthropic`, or `anthropics` as a whole word anywhere else, such as `mcp-for-claude` | Warning". "`claude plugin init` and `claude plugin tag` refuse a name that draws the error. Claude Code still installs and loads a plugin whose name they refuse." (plugins manifest reference, "`name`")
**Detection**: the `plugin.json` `name`, split into words on any non-alphanumeric run and lowercased: the error set is an error, the warning set a warning. Plugins whose `author` is Anthropic, or that sit in a marketplace owned by Anthropic, are exempt. Marketplace entry names get the same check under CC-MP-002.
**Fix**: Manual - rename the plugin
**Source**: code.claude.com/docs/en/plugins/manifest-reference, code.claude.com/docs/en/plugins/marketplace-reference

<a id="cc-pl-019"></a>
### CC-PL-019 [MEDIUM] Invalid Dependency Version Range
**Requirement**: A dependency `version` MUST be a semantic-version range. Vendor text: "`version` | A semantic-version range such as `~2.1.0`, `^2.0`, `>=1.4`, or `=2.1.0`. For a git-backed dependency, check that its maintainer tags releases, and see how a constraint resolves against tags." (plugin dependencies, "Declare a dependency with a version constraint")
**Detection**: `dependencies[i].version` or `optionalDependencies[i].version` (v2.1.331) that is not a node-semver range: `||` alternatives of comparators (`<`, `<=`, `>`, `>=`, `=`, `~`, `~>`, `^`, X-ranges) or a hyphen range
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/dependencies, code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.331

<a id="cc-pl-020"></a>
### CC-PL-020 [MEDIUM] Unbraced Plugin Variable in Plugin Content
**Requirement**: Plugin skill, command and agent content SHOULD write path variables in braces. Vendor text: "The variables aren't present in the environment of commands Claude runs through the Bash tool, in the main session or in a subagent. In skill, command, and agent content, write the `${...}` reference in the Markdown body instead, and Claude Code substitutes the path inline when it loads the content." (plugins manifest reference, "Where each variable resolves")
**Detection**: the body of a plugin skill (SKILL.md under a plugin root) or plugin agent contains `$CLAUDE_PLUGIN_ROOT`, `$CLAUDE_PLUGIN_DATA` or `$CLAUDE_PROJECT_DIR` without braces. The reference lists these three as the path variables plugin components get. Hook commands get the variables from their environment, so lines that mention hooks, fenced JSON blocks and inline code spans holding only the variable name are skipped. Plugin command files are not detected as a file type.
**Fix**: Manual - write the braced form, such as `${CLAUDE_PLUGIN_ROOT}`
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-021"></a>
### CC-PL-021 [MEDIUM] Plugin Settings Key Dropped
**v2.1.323 refresh**: Claude Code "Removed the `subagentStatusLine` setting: subagent rows always use the default look, and settings files that still hold the key load as before" (v2.1.323 release notes), and the plugins components and manifest reference pages no longer document a plugin `settings` key taking effect. The same release deprecated the plugin `agent` setting ("it still applies, and now warns at startup, in `claude plugin list` and in `claude plugin validate`"), so `agent` remains the one key that takes effect.
**Requirement**: A plugin's settings SHOULD only use the keys that take effect. Earlier vendor text: "Only two keys take effect from a plugin, `agent` and `subagentStatusLine`; every other key is dropped." (plugins components); since v2.1.323 only `agent` takes effect.
**Detection**: keys other than `agent` (and `$schema`) in a `settings.json` beside `.claude-plugin/`, or in the manifest `settings` object
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/components, code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.323

<a id="cc-pl-022"></a>
### CC-PL-022 [HIGH] Monitor Command References user_config
**Requirement**: A monitor `command` MUST NOT reference `${user_config.*}`. Vendor text: "`command` gets the path variables and `${ENV_VAR}` from the environment, but never `${user_config.*}`. A monitor that references one doesn't start, and monitor processes don't receive `CLAUDE_PLUGIN_OPTION_<KEY>` either" (plugins components, "Monitors")
**Detection**: monitor entries inline in `experimental.monitors` (or a top-level `monitors` array), in the file `experimental.monitors` names, or in the default `monitors/monitors.json`
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/components, code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-023"></a>
### CC-PL-023 [HIGH] Invalid Key or Value in Strict Manifest Object
**Requirement**: Strict manifest objects MUST only use their documented keys, and `userConfig` options MUST follow the options rules. Vendor text: "Strict objects: `userConfig` options, `channels` entries, `lspServers` configs, and `monitors` entries are strict. An unknown key inside one is an error, and the plugin doesn't load" (plugins manifest reference, "Unrecognized fields") and "`options` applies to a `string` field that isn't `multiple` or `sensitive`. Set `default` to one of the listed values, or set `required: true` so the user must pick one. Each option is a plain label of 1 to 64 characters ... A plugin whose `options` break these rules fails to load." ("Limit a field to fixed options")
**Detection**: unknown keys in `userConfig` options (top level and inside `channels[].userConfig`), `channels` entries, inline `lspServers` configs and `.lsp.json`/listed LSP files, and monitor entries; `options` on a non-string, `multiple` or `sensitive` field, labels that are not 1-64-character strings, and a `default` outside `options` without `required: true`
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-pl-024"></a>
### CC-PL-024 [LOW] Plugin Ships a Top-Level bin Folder
**Requirement**: A plugin meant for claude.ai or Cowork SHOULD NOT keep files in a top-level `bin/` folder: "claude.ai and Cowork don't install a plugin that has this directory, including one you distribute through claude.ai organization settings" (plugin manifest reference, "Standard layout", and the components page). Claude Code itself loads the plugin and puts `bin/` on the Bash tool's `PATH`, which is why this is LOW.
**Detection**: reported on `.claude-plugin/plugin.json` when `<plugin root>/bin/` holds at least one file at any depth. An empty `bin/` folder is not reported. This follows `claude plugin validate`, which warns from v2.1.336 ("Added a `claude plugin validate` warning for a plugin with files in its `bin/` folder, which claude.ai refuses; `--strict` now fails on such a plugin"). Checked on the 2.1.337 binary on 2026-12-05: a file, a dotfile and a file in a nested folder each produce "claude.ai refuses a plugin with files in its bin/ folder, though Claude Code loads it", and an empty folder produces nothing.
**Fix**: Manual - move the files to another folder and run them by path
**Source**: code.claude.com/docs/en/plugins/manifest-reference, code.claude.com/docs/en/plugins/components, github.com/anthropics/claude-code/releases/tag/v2.1.336

<a id="cc-pl-025"></a>
### CC-PL-025 [MEDIUM] Plugin Hook Reaches Above the Plugin Root
**Requirement**: A plugin hook SHOULD NOT name a path above the plugin root: "Claude Code copies the plugin into `cache/<marketplace>/<plugin>/<version>/` at install and loads that copy. Files outside the plugin directory aren't copied, so when a script inside a copied plugin reads a path above the plugin root, such as `../shared`, it doesn't find them" (plugin loading reference, "In-place and copied plugins"); "A plugin works from its source directory with `--plugin-dir` but fails after install, with errors about a path such as `../shared-utils`" (plugin troubleshooting). In cloud sessions "a hook that reaches out of its plugin's folder with `../` fails there and can block shell commands" (v2.1.335 notes). A plugin loaded in place (`--plugin-dir`, a relative-path plugin in a local marketplace) still finds the files, so this is a warning.
**Detection**: in a Claude Code plugin's `hooks/hooks.json`, a hook `command` or `args` entry in which the plugin root (`${CLAUDE_PLUGIN_ROOT}` or `$CLAUDE_PLUGIN_ROOT`, optionally quoted) starts a path that climbs above the root once its `.` and `..` segments are resolved, such as `"${CLAUDE_PLUGIN_ROOT}"/../shared/run.sh` or `${CLAUDE_PLUGIN_ROOT}/scripts/../../shared/run.sh`. A `..` that stays inside the plugin (`${CLAUDE_PLUGIN_ROOT}/scripts/../run.sh`) is not reported, the words `CLAUDE_PLUGIN_ROOT` without the `$` are an ordinary directory name, and a relative `../` with no plugin root is not reported because it resolves against the session's working directory. CC-PL-007 covers `..` in manifest component paths; hook commands had no check.
**Fix**: Manual - move the files inside the plugin directory. A symlink inside the plugin helps only for a target elsewhere in the same marketplace: "Elsewhere within the same marketplace: the symlink is dereferenced. The target's content is copied into the cache in its place ... Outside the marketplace: the symlink is skipped for security", and for a plugin installed from a local path Claude Code "preserves only symlinks that resolve within the plugin's own directory and skips all others" (host a marketplace, "Share files within a marketplace with symlinks")
**Source**: code.claude.com/docs/en/plugins/loading, code.claude.com/docs/en/plugins/troubleshooting, code.claude.com/docs/en/plugins/host-marketplace, github.com/anthropics/claude-code/releases/tag/v2.1.335

<a id="cc-pl-026"></a>
### CC-PL-026 [LOW] Missing Recommended Plugin Field
**Requirement**: `description` and `version` are optional manifest fields, but `claude plugin validate` warns when either is missing. These warnings are separate from the required `name` error so they can be disabled independently.
**Detection**: Parse JSON and warn for each missing, empty or non-string `description` or `version`.
**Fix**: Manual - add the missing fields
**Source**: code.claude.com/docs/en/plugins/manifest-reference

---

## CLAUDE CODE RULES (CODE REVIEW)

> **Scope:** `REVIEW.md` at the repository root and in subdirectories, the review instructions of the Code Review service, Claude Code's managed pull request reviewer on GitHub. Only that service applies these rules: "The Code Review service and the local `/code-review` command are two separate tools, and they read different files. The service reads both `CLAUDE.md` and `REVIEW.md`. The `/code-review` command, which you run inside a Claude Code session on your own machine, reads your `CLAUDE.md` files and not `REVIEW.md`." agnix cannot see whether an organization has the service turned on, so every finding describes what the service does with the file. `REVIEW.md` is a common file name, so the rules run only where Claude Code is in use: it is a selected tool, or no tool is selected and a `.claude/` directory or a `CLAUDE.md` sits between the file and the repository root. The repository root is the project root of the run (the CLI takes the nearest directory with `.git` or `.agnix.toml` above the linted paths), or else the nearest directory above the file that holds `.git`. Only a `REVIEW.md` that was linted as generic Markdown before gets these rules: a file that a tool-specific directory claims (`.kiro/steering/`, `.claude/rules/`, `.cursor/rules/`, `agents/`) keeps that directory's rules, a file that path detection skips (under `docs/`, `wiki/`, `examples/`, `.github/` and the other documentation folders) stays skipped, and without Claude Code evidence the file stays an ordinary Markdown file. In an editor the language server shows only these rules on the file, not the generic Markdown findings the CLI also reports. Every quote below is from code.claude.com/docs/en/code-review-customize as read on 2026-12-05. Which branch a review reads `REVIEW.md` from depends on branch protection, which agnix cannot see, so no rule covers it.

<a id="cc-rv-001"></a>
### CC-RV-001 [LOW] REVIEW.md in a Skipped Test Directory
**Requirement**: Review rules for test code SHOULD NOT live in a `REVIEW.md` inside a test directory, which the Code Review service skips: "If a `REVIEW.md` is in or below a subdirectory named in this list, Code Review skips it. Each name matches a whole subdirectory name at any depth, ignoring case, so `Tests` matches and `integration-tests` doesn't". The list: `test`, `tests`, `__tests__`, `testdata`, `fixtures`, `__fixtures__`, `golden`, `corpus`, `snapshots`, `__snapshots__`; `example`, `examples`, `sample`, `samples`, `demo`, `demos`; `generated`; `vendor`, `third_party`, `third-party`, `thirdparty`, `node_modules`, `bower_components`, `external`, `extern`, `deps`, `godeps`, `pods`, `carthage`, `site-packages`, `contrib`.
**Detection**: a note (info) on a `REVIEW.md` below the repository root when every listed name on its path from the root is a test code directory (`test`, `tests`, `__tests__`, compared whole and without case), such as `services/billing/tests/REVIEW.md`. That is the case a team would want to know about: review rules written for its own tests that the service never reads. A path that also has one of the other listed names is not reported: those directories hold test data, examples, generated output or other people's code (`vendor/libfoo/REVIEW.md`, `tests/fixtures/project/REVIEW.md`), where the file is rarely this repository's own instructions and moving it is not the user's call. Either way a file the service skips gets no other CC-RV finding. The root `REVIEW.md` is never reported.
**Fix**: Manual - "Put checks for those subdirectories in the root `REVIEW.md`, or in a parent subdirectory's `REVIEW.md` that Code Review reads."
**Source**: code.claude.com/docs/en/code-review-customize ("When a subdirectory REVIEW.md doesn't apply", and the note on the service and the local `/code-review` command)

<a id="cc-rv-002"></a>
### CC-RV-002 [MEDIUM] REVIEW.md Over a Byte Limit
**Requirement**: Review instructions MUST fit the byte limits of the Code Review service. Subdirectory files: "For the paths a pull request changes, keep the subdirectory `REVIEW.md` files within 150,000 bytes in total, apart from the root file." Root file and includes: "keep `REVIEW.md` and the files it includes under 150,000 bytes combined. A file that would reach the byte limit is skipped whole, not cut short." Skill includes: "keep `SKILL.md` at 30,000 bytes or less, frontmatter included".
**Detection**: a subdirectory `REVIEW.md` larger than 150,000 bytes, which cannot fit the shared budget whatever else a pull request changes; in the root `REVIEW.md`, the include line whose file brings the running total (the root file plus the files included above it) to 150,000 bytes or more; and a skill include whose `SKILL.md` is over 30,000 bytes. A root `REVIEW.md` that is large by itself is not reported, since the page states no consequence for it. Several subdirectory files that only exceed the budget together are not reported either, because the budget applies per pull request.
**Fix**: Manual - shorten the file
**Source**: code.claude.com/docs/en/code-review-customize ("When a subdirectory REVIEW.md doesn't apply", "Include other files in REVIEW.md", "Include a skill file")

<a id="cc-rv-003"></a>
### CC-RV-003 [MEDIUM] REVIEW.md Include Line Not Applied
**Requirement**: An include line MUST be one the Code Review service applies: "To include a file, add a line to the root `REVIEW.md` with only `@` and the file name on it." What the page says is not applied: "Except for a skill file, a path into a subdirectory such as `@docs/review-rules.md` isn't included"; "match the file name exactly, including case ... A line whose name matches no file beside `REVIEW.md` stays in `REVIEW.md` as plain text, and the check run doesn't report it as a skipped include"; "An `@` line in an included file or in a subdirectory `REVIEW.md` stays as plain text"; "include at most eight different files" and "The skill file counts toward the limits of eight files"; for a skill line, "a path of this form that matches no file is skipped and counted" and "If the file or a folder in its path is a symbolic link, replace the link with a copy."
**Detection**: lines that start with `@` in the first column and hold one name without spaces, outside code and HTML comments. In the root `REVIEW.md`: a path into a subdirectory that names an existing file; a name that differs from a file beside `REVIEW.md` only by case; a name ending in `.md` with no file beside `REVIEW.md` (a bare handle such as `@alice` is a mention and is left alone); a `.claude/skills/<folder>/SKILL.md` line with no such file, or whose file or folder is a symbolic link; and the ninth include, counting different files and every skill line. In a subdirectory `REVIEW.md`: an `@` line that names an existing file, since includes work from the root file only. Lines whose handling the page does not state (`./` and absolute paths, any path with a `..` segment, names with spaces, indented lines) are not reported. Such a target is never looked up, so an include line cannot make agnix probe for a file outside the repository, and a file beside `REVIEW.md` that is a symbolic link is not read.
**Fix**: Manual - move the file beside the root `REVIEW.md`, fix the name, or list it in the root file
**Source**: code.claude.com/docs/en/code-review-customize ("Include other files in REVIEW.md", "Include a skill file")

<a id="cc-rv-004"></a>
### CC-RV-004 [MEDIUM] Too Many Repository Links in REVIEW.md
**Requirement**: The root `REVIEW.md` and its includes MUST stay within the link limit of the Code Review service: "keep Markdown links at 64 or fewer across `REVIEW.md` and the files it includes. Links to `http`, `https`, or `mailto` addresses and to `#` anchors don't count, and neither do links in a skill file. Past that limit, the review skips your whole root `REVIEW.md`, not only the included files."
**Detection**: more than 64 inline Markdown links (`[text](target)`, outside code) in the root `REVIEW.md` and the files it includes by name, leaving out `http`, `https` and `mailto` destinations, `#` anchors and skill files. Images and link reference definitions (`[label]: target`) are not counted: the page speaks of links, and a definition is a link only where the text uses it. The page does not say how the service counts those, so a file can be over the service's limit while agnix stays silent; a finding means at least 65 inline links.
**Fix**: Manual - remove links or state the paths in words
**Source**: code.claude.com/docs/en/code-review-customize ("Include other files in REVIEW.md")

---

## CLAUDE CODE RULES (PLUGIN MARKETPLACES)

> **Scope:** `.claude-plugin/marketplace.json` (a new file type). The rules mirror the `claude plugin validate` messages in the marketplace reference ("Validation messages") and the load-time failures it lists. Positions point at the field each message names.

<a id="cc-mp-001"></a>
### CC-MP-001 [HIGH] Marketplace Parse Error or Missing Required Field
**Requirement**: The marketplace file MUST parse and set the required fields. Vendor text: "`name`, `owner`, and `plugins` are required.", `owner` "`name` is required", and plugin entries: "`name` and `source` are required." (marketplace reference, "Top-level fields", "Plugin entries")
**Detection**: invalid JSON, a non-object root, a missing or empty `name` or `owner.name`, a missing `plugins` array, and entries that are not objects or lack `name` or `source`
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/marketplace-reference

<a id="cc-mp-002"></a>
### CC-MP-002 [HIGH] Invalid or Reserved Marketplace or Plugin Name
**v2.1.323 refresh**: "Fixed marketplaces named `npm`, `pip`, `uv`, `cargo`, `github` or `gh` being refused as reserved names" (v2.1.323 release notes), and the live marketplace reference "Reserved names" section no longer lists them, so these six names are no longer reserved.
**Requirement**: Marketplace and plugin entry names MUST be ids Claude Code accepts and MUST NOT be reserved. Vendor text: marketplace `name` "letters, digits, `.`, `_`, and `-`, starting with a letter or digit, and no `..`. `claude plugin validate` fails any other name, because Claude Code can't install plugins from a marketplace that uses one", and plugin entry `name` "letters, digits, `.`, `_`, and `-`, starting with a letter or digit. `claude plugin validate` fails other names, which Claude Code can't install" (marketplace reference, "Top-level fields", "Plugin entries"); "You can't give your marketplace any of the following names" ("Reserved names")
**Detection**:
  - marketplace `name`: control or bidirectional-formatting characters, non-ASCII ("any name containing a non-ASCII character"), spaces, `/`, `\`, `..` or `.`, other characters outside the id set, the `claudeai-` prefix, the official, community and directory names (unless the `owner` is Anthropic), another spelling of a reserved name (trailing dot, or a symbol other than `_` in place of `-`), `inline`, `builtin`, `skills-dir`, `synced`, `claude-plugin-test`, and JavaScript object member names. `npm`/`pip`/`uv`/`cargo`/`github`/`gh` were reserved before v2.1.323 and are no longer reported.
  - entry `name`: control characters, spaces, characters outside the id set, and the CC-PL-018 reserved-name table (error set as errors, warning set as warnings; skipped for an Anthropic owner or author)
  - not covered: the open-ended "Names that impersonate an official marketplace" heuristic beyond non-ASCII, and the `<owner>-<repo>` download-folder clash, which depends on what the user has registered
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/marketplace-reference, code.claude.com/docs/en/plugins/manifest-reference, github.com/anthropics/claude-code/releases/tag/v2.1.323

<a id="cc-mp-003"></a>
### CC-MP-003 [HIGH] Invalid Plugin Source, Duplicate Entry or Unresolved Rename
**Requirement**: Plugin sources, entry names and renames MUST validate. Vendor text: "`plugins.i.source: Invalid string: must start with "./"`", "`plugins[i].source: Path contains "..": <path>`", "`Duplicate plugin name "x" found in marketplace`", "`plugins.i.source: Invalid input`" and "`chain does not resolve (<reason>) — target must be a name in plugins[], a key in renames, or null`" are errors (marketplace reference, "Validation messages"); "On macOS and Linux, Claude Code refuses an entry path that contains a backslash anywhere after the leading `./`" ("Relative path plugin source")
**Detection**: a string `source` that contains `..`, has a backslash after `./`, or doesn't start with `./` (other than `.` or a bare name under `metadata.pluginRoot`); an object `source` whose `source` type is unknown, the `unsupported` placeholder, or missing its required field (`github` `repo`, `url` `url`, `git-subdir` `url` and `path`, `npm` `package`, `archive` `url`, `command` `command`); a duplicate entry `name`; a `renames` value that is not null, a plugin name in `plugins`, or a key in `renames`
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/marketplace-reference

<a id="cc-mp-004"></a>
### CC-MP-004 [HIGH] Marketplace Entry Fails to Load
**Requirement**: Marketplace entries MUST NOT use field forms that fail at load time. Vendor text: "Write the entry's `hooks` field as an inline object that maps hook event names to matcher arrays. If you write a file path or an array instead, Claude Code reports an error for the plugin, such as `not yet supported in a marketplace entry`. The `claude plugin validate` command still passes the entry." ("Hooks in an entry"); "`Plugin "x" sets headersHelper but is not "strict": false`" is an error ("Validation messages"); and with `strict: false`, plugin.json present and component fields on the entry, "The plugin fails to load with `Plugin <name> has conflicting manifests: both plugin.json and marketplace entry specify components`" ("Strict mode")
**Detection**: entry `hooks` that is a string or array; `headersHelper` without `"strict": false`; `"strict": false` with `commands`, `agents`, `skills`, `hooks`, `outputStyles` or `themes` on a relative-path entry whose directory has `.claude-plugin/plugin.json`
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/marketplace-reference, code.claude.com/docs/en/plugins/manifest-reference

<a id="cc-mp-005"></a>
### CC-MP-005 [LOW] Marketplace Field Ignored or Missing Metadata
**v2.1.328 refresh (2026-12-02)**: `plugins[i].network` is a known plugin-entry key: the manifest reference lists `network` as a `plugin.json` field from v2.1.328 ("The hosts your plugin reaches"), and the 2.1.333 binary's `claude plugin validate` accepts it on a marketplace entry without an unknown-field warning while suggesting `network` for the misspelling `netwrk`. The marketplace reference has not caught up. Test `claude_code_021328_accepts_plugin_network_field`.
**v2.1.331 refresh**: `plugins[i].optionalDependencies` is a known plugin-entry key: the 2.1.331 binary validates it on marketplace entries beside `dependencies`, so it is not reported as unknown (the marketplace reference has not caught up yet).
**Requirement**: Marketplace files SHOULD avoid fields Claude Code ignores and SHOULD describe the marketplace. Vendor text: "Claude Code ignores an unknown top-level key or plugin-entry key rather than rejecting it, so a typo loads silently. `claude plugin validate` reports each unknown key as a warning." ("Marketplace file"), plus the warnings "No marketplace description provided", "Marketplace has no plugins defined", "Entry declares version "x" but <path>/plugin.json says "y". At install time, plugin.json wins" and "sets headers/headersHelper, which only apply to "archive" sources; they have no effect on this entry." ("Validation messages")
**Detection**: unknown keys at the top level, under `metadata` and in entries (directory listing fields such as `icon` count as unknown in an entry); no `description` or `metadata.description`; an empty `plugins` array; an entry `version` that differs from the relative-path plugin's `plugin.json`; `headers` or `headersHelper` on a non-archive entry
**Fix**: Manual
**Source**: code.claude.com/docs/en/plugins/marketplace-reference, github.com/anthropics/claude-code/releases/tag/v2.1.331

## MCP RULES

> **Scope:** The server-level rules (MCP-009 to MCP-012, MCP-017 to MCP-019, MCP-021 to MCP-024, MCP-027 to MCP-029) also run on the servers a plugin manifest declares inline in `mcpServers`, with diagnostics at each server's key: `.claude-plugin/plugin.json` (Claude Code: "inline server configs keyed by name"; `claude plugin validate` "also checks each MCP server entry the plugin declares in `.mcp.json`, in a `.json` file that `mcpServers` names, or inline in `plugin.json`"), legacy Copilot manifests (a root `plugin.json`, `.github/plugin/plugin.json`, `.plugin/plugin.json`: "Path to an MCP configuration file (e.g., `.mcp.json`), or inline server definitions") and `.cursor-plugin/plugin.json` ("Path to MCP config file, inline MCP server config, or an array of either"). An inline map may also be an element of an `mcpServers` array. Agent Plugins manifests are skipped: "Component path fields such as `agents`, `skills`, `hooks`, `mcpServers`, and `lspServers` are not Agent Plugins 1.0 manifest fields." The protocol and tool-definition rules do not apply to a manifest.

<a id="mcp-001"></a>
### MCP-001 [HIGH] Invalid JSON-RPC Version
**Requirement**: MUST use JSON-RPC 2.0 ("All messages between MCP clients and servers **MUST** follow the JSON-RPC 2.0 specification")
**Detection**: `message.jsonrpc != "2.0"`
**Fix**: Set `"jsonrpc": "2.0"`
**Source**: modelcontextprotocol.io/specification/2026-07-28/basic

<a id="mcp-002"></a>
### MCP-002 [HIGH] Missing Required Tool Field
**Requirement**: Tool MUST have `name` and `inputSchema`. `description` is optional.
**Detection**: Parse tool definitions and check the required fields. Missing descriptions are informational advice under MCP-004, not schema errors.
**Fix**: Add missing required fields
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools

<a id="mcp-003"></a>
### MCP-003 [HIGH] Invalid JSON Schema
**Requirement**: `inputSchema` MUST be valid JSON Schema ("**MUST** be a valid JSON Schema object (not `null`)"; "Schemas **MUST** be valid according to their declared or default dialect")
**Detection**: Validate schema structure and field types
**Fix**: Correct JSON Schema structure errors
**Source**: modelcontextprotocol.io/specification/2026-07-28/basic, modelcontextprotocol.io/specification/2026-07-28/server/tools

<a id="mcp-004"></a>
### MCP-004 [LOW] Missing Tool Description
**Requirement**: Consider a clear description to help clients and models understand the tool. The field is optional in the MCP schema.
**Detection**: Missing, empty, or fewer than ten trimmed description characters. This heuristic emits informational advice only.
**Fix**: Add or improve the description manually
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools

<a id="mcp-006"></a>
### MCP-006 [LOW] Unknown Tool Annotation Key
**Requirement**: Tool annotation keys SHOULD be the `ToolAnnotations` hints: `title`, `readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`. Setting annotations is spec-conformant; "clients **MUST** consider tool annotations to be untrusted unless they come from trusted servers" is a duty of the client, so a tool that has annotations is not reported.
**Detection**: Unknown keys under `tools[].annotations`, listed in sorted order so the message is the same on every run. Info level.
**Fix**: Rename or remove the unknown keys
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools, schema/2026-07-28/schema.ts

<a id="mcp-007"></a>
### MCP-007 [HIGH] MCP Parse Error
**Requirement**: MCP files MUST be valid JSON: messages are JSON-RPC, and clients load their MCP config as JSON. VS Code reads `.vscode/mcp.json` as JSON with comments, so comments and trailing commas there are accepted.
**Detection**: JSON parse error on an MCP file (after blanking comments and trailing commas in `.vscode/mcp.json`)
**Fix**: Fix JSON syntax errors in MCP configuration
**Source**: modelcontextprotocol.io/specification/2026-07-28/basic, code.claude.com/docs/en/mcp, cursor.com/docs/mcp

<a id="mcp-008"></a>
### MCP-008 [MEDIUM] Protocol Version Mismatch
**Requirement**: MCP initialize messages SHOULD use the expected protocol version
**Detection**: Check `protocolVersion` in initialize request params or response result. A pinned revision requires an exact match; unpinned validation tolerates the current revision strings `2025-11-25` and `2026-07-28`.
**Fix**: Update protocolVersion to match expected version, or configure `mcp_protocol_version` in agnix config to match your target version
**Note**: This warning checks declarations on legacy initialization messages. MCP 2026-07-28 uses per-request `_meta` and `UnsupportedProtocolVersionError`, with no initialization handshake. Accepting its revision string here does not validate the modern protocol flow; per-request metadata and fallback behavior remain outside MCP-008's scope.
**Source**: modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle, modelcontextprotocol.io/specification/2026-07-28/basic/versioning
**Version-Aware**: When MCP protocol version is not pinned in `.agnix.toml [spec_revisions]`, an assumption note is added indicating default protocol version is being used. Pin the version with `mcp_protocol = "2025-11-25"` for explicit control.

<a id="mcp-009"></a>
### MCP-009 [HIGH] Missing command for stdio server
**Requirement**: Stdio MCP servers MUST have a `command`. The MCP specification defines no client configuration file; the `mcpServers` map and its fields are each client's format. Cursor: "**command** | Yes | Command to start the server executable."; Claude Code: "Claude Code reads an entry with no `type` as a stdio server, so a `url` entry without a `type` fails."
**Detection**: Server entry has `type: "stdio"` (or Copilot's `local`), or omits `type` and has no usable `command`. A URL-only entry is read as remote in `.cursor/mcp.json` (Cursor's documented remote form), inline servers of `.cursor-plugin/plugin.json` (Cursor Plugins "infer the transport from `command` or `url`"), a Kiro power `mcp.json`, an Amp skill's sibling `mcp.json`, and a Codex plugin's `.mcp.json` (next to `.codex-plugin/plugin.json`, not in a Claude Code plugin). Without a `type`, the message says the entry defaults to stdio, and for a `url` entry asks for a `type`. An empty entry (every field blank) is MCP-024's finding and is not reported here while MCP-024 is enabled.
**Fix**: Add a `command` field specifying the executable to run
**Source**: code.claude.com/docs/en/mcp, cursor.com/docs/mcp, code.visualstudio.com MCP configuration, geminicli.com/docs/tools/mcp-server

<a id="mcp-010"></a>
### MCP-010 [HIGH] Missing url for remote server
**Requirement**: Remote MCP servers (`http`, `streamable-http`, `sse`, `ws`) MUST have a `url`. The MCP specification defines no client configuration file; the `mcpServers` map and its fields are each client's format. VS Code: "| `url` | Yes | URL of the server |".
**Detection**: Server entry with a remote `type` but no non-empty `url`; URL-only entries in `.cursor/mcp.json` need no redundant `type`
**Fix**: Add a `url` field specifying the server endpoint
**Source**: code.claude.com/docs/en/mcp, cursor.com/docs/mcp, code.visualstudio.com MCP configuration

<a id="mcp-011"></a>
### MCP-011 [HIGH] Invalid MCP server type
**Requirement**: An MCP server `type` MUST be one the client that reads the file accepts. The MCP specification defines no client configuration file; the `mcpServers` map and its fields are each client's format. Claude Code: stdio, http, `streamable-http` ("accepts `streamable-http` as an alias for `http`"), sse, ws; GitHub Copilot: "accepts `local`, `stdio`, `http`, or `sse`"; Codex plugins: stdio, http, streamable-http; Cursor: stdio, http, sse, streamable-http; Cline: `streamableHttp`, sse. Claude Code "skips a `"type": "sdk"` entry" (only an Agent SDK host registers it), a warning.
**Detection**: The valid set is the union of the types the file's readers accept: `.mcp.json` (Claude Code, Copilot, Codex plugins), `.cursor/mcp.json` (Cursor), `.vscode/mcp.json`, `.github/mcp.json` and `mcp-config.json` (Copilot); for inline manifest servers, `.claude-plugin/plugin.json` (Claude Code, Copilot), other Copilot manifests (Copilot) and `.cursor-plugin/plugin.json` (Cursor), narrowed to the selected tools when `tools` names some of them. A file no specific client owns accepts every client's values.
**Fix**: [AUTO-FIX, unsafe] Replace with the closest valid type
**Source**: code.claude.com/docs/en/mcp, docs.github.com Copilot MCP servers, code.visualstudio.com MCP configuration, cursor.com/docs/mcp, docs.cline.bot/mcp/mcp-overview

<a id="mcp-012"></a>
### MCP-012 [MEDIUM] Deprecated SSE transport
**Requirement**: HTTP+SSE SHOULD be replaced with Streamable HTTP: the deprecated-features registry lists "HTTP+SSE transport" with replacement "Streamable HTTP" ("A Deprecated feature remains part of the specification but is scheduled for removal: new implementations **SHOULD NOT** adopt it"). A warning: Claude Code, Cline and Gemini still load SSE servers.
**Detection**: Server entry has `type: "sse"`
**Fix**: [AUTO-FIX, unsafe] Change `type` from `"sse"` to `"http"` (the server may not support Streamable HTTP)
**Source**: modelcontextprotocol.io/specification/2026-07-28/deprecated

<a id="mcp-013"></a>
### MCP-013 [MEDIUM] Invalid Tool Name Format
**Requirement**: Tool names SHOULD be 1-128 characters of `[A-Za-z0-9_.-]` ("Tool names **SHOULD** be between 1 and 128 characters in length (inclusive)."; "Tool names **SHOULD NOT** contain spaces, commas, or other special characters."). A warning.
**Detection**: Check `tools[].name` length (characters) and allowed characters
**Fix**: [AUTO-FIX, unsafe] Rename the tool to a compliant identifier (clients call tools by name)
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools

<a id="mcp-014"></a>
### MCP-014 [HIGH] Invalid outputSchema Definition
**Requirement**: `outputSchema` MUST be valid JSON Schema when provided ("`outputSchema`: Optional JSON Schema defining expected output structure")
**Detection**: Validate `tools[].outputSchema` object structure/types
**Fix**: Correct `outputSchema` to valid JSON Schema
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools

<a id="mcp-015"></a>
### MCP-015 [HIGH] Missing Resource Required Fields
**Requirement**: Resource definitions MUST include `uri` and `name` ("`uri`: Unique identifier for the resource", "`name`: The name of the resource.")
**Detection**: Check each `resources[]` entry for missing/empty `uri` or `name`
**Fix**: Add required fields
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/resources

<a id="mcp-016"></a>
### MCP-016 [HIGH] Missing Prompt Required Name
**Requirement**: Prompt definitions MUST include `name` ("`name`: Unique identifier for the prompt")
**Detection**: Check each `prompts[]` entry for missing/empty `name`
**Fix**: Add non-empty `name`
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/prompts

<a id="mcp-017"></a>
### MCP-017 [MEDIUM] Non-HTTPS Remote HTTP Server URL
**Requirement**: Remote MCP endpoints SHOULD use HTTPS outside loopback: "MCP clients **SHOULD** require HTTPS for all OAuth-related URLs in production environments" and "Reject `http://` URLs except for loopback addresses"; "All authorization server endpoints **MUST** be served over HTTPS." A warning.
**Detection**: For HTTP and Streamable HTTP servers, flag `http://` URLs whose host is not localhost or loopback
**Fix**: [AUTO-FIX, unsafe] Change the URL to `https://` (the server may not serve TLS)
**Source**: modelcontextprotocol.io/docs/2026-07-28/tutorials/security/security_best_practices, modelcontextprotocol.io/specification/2026-07-28/basic/authorization/security-considerations

<a id="mcp-018"></a>
### MCP-018 [MEDIUM] Potential Plaintext Secret in MCP Env
**Requirement**: Secret-like env vars SHOULD NOT hold literal secrets: "**Keep long-lived secrets out of plaintext config.**" and "**Pass secrets per server, not globally.**"; Cursor: "Use environment variables for secrets, never hardcode them".
**Detection**: In a local server's `env` (`environment` in OpenCode), keys containing `API_KEY`, `APIKEY`, `SECRET`, `TOKEN`, `PASSWORD`, `PASSWD`, `PRIVATE_KEY`, `ACCESS_KEY` or `CREDENTIAL` with a literal value. References (`${VAR}`, `${env:VAR}`, `{env:VAR}`, `$VAR`, `%VAR%`, `${input:...}`, `${{ secrets.X }}`), variable names, values under 8 characters and placeholders are skipped. A `$` or `%` right after a letter or a digit does not start a reference: `pa$sword9912` is a literal password. Runs on generic MCP files and on the MCP servers in OpenCode, Gemini (settings, extensions and agent frontmatter `mcpServers`/`mcp_servers`), Amp settings, Amp skills (SKILL.md `mcpServers` and the skill's `mcp.json`), Codex `config.toml` and Copilot custom agents. XP-SK-003 does not repeat a credential this rule or MCP-028 reports in a skill's servers.
**Fix**: Reference an environment variable or secret store
**Source**: modelcontextprotocol.io/docs/2026-07-28/tutorials/security/local-server-security, cursor.com/docs/mcp

<a id="mcp-019"></a>
### MCP-019 [MEDIUM] Potentially Dangerous Stdio Command
**Requirement**: Stdio server commands SHOULD avoid risky shell patterns ("Highlight potentially dangerous command patterns (e.g., commands containing `sudo`, `rm -rf`, network operations, file system access")
**Detection**: Flag patterns like `curl|sh`, `wget|sh`, `sudo rm`, and simple exfiltration command signatures, in the same files as MCP-018
**Fix**: Replace with audited, explicit command execution flow
**Source**: modelcontextprotocol.io/docs/2026-07-28/tutorials/security/security_best_practices

<a id="mcp-020"></a>
### MCP-020 [MEDIUM] Unknown Capability Declaration Key
**Requirement**: Capability keys SHOULD use recognized core keys; this is advisory typo detection because implementations can declare additional capabilities.
**Detection**: Validate keys under `capabilities` against the `ClientCapabilities`/`ServerCapabilities` keys, including legacy `tasks` and modern `extensions`. Extension identifiers and settings inside `extensions` are not checked by this rule.
**Fix**: Remove or rename unknown capability keys
**Source**: schema/2026-07-28/schema.ts, modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle, modelcontextprotocol.io/specification/2026-07-28/basic/versioning

<a id="mcp-021"></a>
### MCP-021 [MEDIUM] Wildcard HTTP Interface Binding
**Requirement**: Local HTTP servers SHOULD avoid wildcard binds ("When running locally, servers **SHOULD** bind only to localhost (127.0.0.1) rather than all network interfaces (0.0.0.0).")
**Detection**: Flag `http://0.0.0.0...` and IPv6 wildcard binds
**Fix**: [AUTO-FIX, unsafe] Prefer localhost binding unless remote exposure is required
**Source**: modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http

<a id="mcp-022"></a>
### MCP-022 [HIGH] Invalid args Array Type
**Requirement**: `args` MUST be an array of strings when present. The MCP specification defines no client configuration file; the `mcpServers` map and its fields are each client's format. Gemini: "**`args`** (string[]): Command-line arguments"; Cursor: "**args** | No | Array of arguments passed to the command".
**Detection**: Validate `mcpServers.*.args` type and element types
**Fix**: Convert to array of string arguments
**Source**: geminicli.com/docs/tools/mcp-server, cursor.com/docs/mcp, code.visualstudio.com MCP configuration

<a id="mcp-023"></a>
### MCP-023 [HIGH] Duplicate MCP Server Names
**Requirement**: Server names in a server map SHOULD be unique: JSON object names "SHOULD be unique" (RFC 8259), and parsers keep only one of two duplicate keys, so the other server is silently dropped. VS Code: "an object that maps server names to their configurations. Each key is the server name".
**Detection**: Scan raw JSON for duplicate keys inside `mcpServers`
**Fix**: Rename duplicate server entries
**Source**: RFC 8259 section 4, code.visualstudio.com MCP configuration

<a id="mcp-024"></a>
### MCP-024 [HIGH] Empty MCP Server Configuration
**Requirement**: Each MCP server entry MUST define a transport. The MCP specification defines no client configuration file; the `mcpServers` map and its fields are each client's format. Gemini requires "one of the following" (`command`, `url`, `httpUrl`); Claude Code reads an entry with no `type` as stdio, so an empty entry has nothing to start.
**Detection**: Flag server entries in `mcpServers` with nothing in them: no fields, or only blank ones (`null`, `""`, `[]`, `{}`). An entry that holds another field, such as only `headers`, is not empty; MCP-009 or MCP-010 reports what it lacks.
**Fix**: Add at least one meaningful field (`type`, `command`, `url`, `args`, `env`)
**Source**: code.claude.com/docs/en/mcp, geminicli.com/docs/tools/mcp-server

---

## CLAUDE CODE RULES (MCP)

> **Scope:** Claude Code's own handling of MCP server entries. CC-MCP-001, -002, -004 and -005 run only on the MCP files Claude Code reads - a project `.mcp.json` and a plugin's `.mcp.json` (the directory has `.claude-plugin/`) - so other clients' MCP files (`.cursor/mcp.json`, `.vscode/mcp.json`, ...) don't get Claude Code facts. The servers a `.claude-plugin/plugin.json` declares inline in `mcpServers` are plugin servers: CC-MCP-001 and CC-MCP-004 run on them; CC-MCP-002 and CC-MCP-005 do not (plugin configurations "substitute `${CLAUDE_PROJECT_DIR}` directly", and plugin servers are named `plugin:<plugin>:<server>`). CC-MCP-003 runs on MCP tool listings. The generic MCP rules (MCP-*) still run on every MCP file.

<a id="cc-mcp-001"></a>
### CC-MCP-001 [HIGH] Credential Variable Reads as Empty in Remote MCP Server
**Requirement**: A remote server's `url` and `headers` MUST NOT reference the credential variables Claude Code reads as empty. Vendor text: "In a remote server's `url` and `headers`, Claude Code reads credential variables from your environment as empty rather than expanding them. ... If you write `Bearer ${ANTHROPIC_AUTH_TOKEN}`, the server receives `Bearer ` with no credential and rejects the request, usually with a `401`." and "A covered name reads as empty whether or not you have set the variable, and a `:-default` fallback on it is ignored." (mcp, "Credential variables that read as empty")
**Detection**: on servers with `type` `http`, `streamable-http`, `sse` or `ws`, a `${NAME}` or `${NAME:-...}` in `url` or a `headers` value, where NAME is one the page names: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `AWS_BEARER_TOKEN_BEDROCK`, `HTTPS_PROXY`, `NPM_TOKEN`. The page introduces them with "such as", so the list is the documented subset. `ANTHROPIC_BASE_URL` still expands and is not reported.
**Fix**: Manual - copy the value into a variable with a name of your own
**Source**: code.claude.com/docs/en/mcp

<a id="cc-mcp-002"></a>
### CC-MCP-002 [MEDIUM] CLAUDE_PROJECT_DIR Without Default in Project .mcp.json
**Requirement**: A project `.mcp.json` `command` or `args` MUST give `${CLAUDE_PROJECT_DIR}` a default. Vendor text: "This variable is set in the server's environment, not in Claude Code's own environment, so referencing it via `${VAR}` expansion in the `command` or `args` of a project-scoped `.mcp.json` entry or a local- or user-scoped server entry in `~/.claude.json` requires a default such as `${CLAUDE_PROJECT_DIR:-.}`. Plugin-provided MCP configurations substitute `${CLAUDE_PROJECT_DIR}` directly and don't need the default." (mcp, "Option 3: Add a local stdio server")
**Detection**: project `.mcp.json` (not a plugin's) server whose `command` or an `args` element contains `${CLAUDE_PROJECT_DIR}`
**Fix**: Manual - write `${CLAUDE_PROJECT_DIR:-.}`
**Source**: code.claude.com/docs/en/mcp

<a id="cc-mcp-003"></a>
### CC-MCP-003 [LOW] MCP Tool Description or Instructions Truncated
**Requirement**: MCP tool descriptions and server instructions SHOULD fit what Claude Code keeps. Vendor text: "**Server instructions, and the description of a tool that loads upfront**: 4,096 characters" and "Claude Code cuts a tool description or server instructions that run past these default limits, and Claude sees only the text before the cut." (mcp, "Tool search for MCP server authors")
**Detection**: a `tools[]` (or `result.tools[]`) description longer than 4,096 characters (16,384 when the tool sets `_meta["anthropic/alwaysLoad"]: false`), or `instructions` (or `result.instructions`) longer than 4,096 characters (info). With a pinned Claude Code version older than 2.1.296 (released 2026-10-09), the upfront limit is 2,048.
**Fix**: Manual
**Source**: code.claude.com/docs/en/mcp

<a id="cc-mcp-004"></a>
### CC-MCP-004 [MEDIUM] Non-boolean alwaysLoad in Claude Code MCP Config
**Requirement**: `alwaysLoad` MUST be a boolean when present. Vendor text: "If a server's tools should always be visible to Claude without a search step, set `alwaysLoad` to `true` in that server's configuration." and "To keep all of a server's tools behind tool search, set `"alwaysLoad": false`" (mcp, "Exempt a server from deferral")
**Detection**: string, number, array or object `alwaysLoad` on a server in a Claude Code `.mcp.json` or inline in `.claude-plugin/plugin.json` (JSON `null` counts as absent)
**Fix**: Opt-in unsafe autofix converts exact quoted `true` or `false` to a boolean. This can activate ignored settings or change security policy; plain `--fix` leaves them unchanged. Other invalid values require manual correction.
**Source**: code.claude.com/docs/en/mcp

<a id="cc-mcp-005"></a>
### CC-MCP-005 [HIGH] Reserved MCP Server Name
**Requirement**: MCP server names MUST NOT be names Claude Code reserves. Vendor text: "Claude Code reserves the names of its built-in servers, including `workspace`, `claude-in-chrome`, `computer-use`, `Claude Preview`, and `Claude Browser`. If your configuration defines a server with a reserved name, Claude Code skips it at load time and shows a warning asking you to rename it." (mcp, "Configuration warnings") and "Prompts from a server named `anthropic-skills` don't appear, because Claude Code reserves that name for skills synced from claude.ai. The server's tools still work."
**Detection**: top-level server keys of a project `.mcp.json`, compared case-sensitively with the five reserved names (error); `anthropic-skills` gets an info note. A plugin's servers are scoped as `plugin:<plugin>:<server>`, so plugin `.mcp.json` keys are not checked.
**Fix**: Manual - rename the server
**Source**: code.claude.com/docs/en/mcp

<a id="mcp-027"></a>
### MCP-027 [MEDIUM] Unpinned Stdio MCP Server Package
**Requirement**: A local MCP server SHOULD run a pinned version: "**Pin the version.** Install a specific version rather than `latest`"; "Pinning a package version with a launcher such as `npx` or `uvx` fixes only the top-level package"; "Pinning a container image by digest (`image@sha256:...`) freezes the entire dependency tree."
**Detection**: Local servers whose command is `npx`, `bunx`, `pnpx`, `pnpm dlx`, `yarn dlx`, `npm exec` (package without an exact `@x.y.z`, or with a tag or range), `uvx`, `uv tool run`, `pipx run` (no `==` or `@` version), or `docker`/`podman run` (no tag, `:latest`). Local paths, URLs and script files are skipped. Same files as MCP-018.
**Fix**: No auto-fix - pin an exact version or an image digest
**Source**: modelcontextprotocol.io/docs/2026-07-28/tutorials/security/local-server-security

<a id="mcp-028"></a>
### MCP-028 [MEDIUM] Plaintext Credential in MCP Server Headers, URL or OAuth Secret
**Requirement**: Remote MCP server credentials SHOULD NOT be literals in the config: "**Keep long-lived secrets out of plaintext config.**"; Cursor: "Use environment variables for Client ID and Client Secret instead of hardcoding them."; VS Code: "Do not commit tokens, passwords, or populated authentication headers."; Kiro: "Never hardcode API keys or tokens in configuration files"; OpenCode V2: "Store secrets in environment variables rather than in the file"; Gemini: "you should avoid hardcoding secrets".
**Detection**: `Authorization`/`Proxy-Authorization` headers of the form `Bearer|Basic|Token <12+ characters>`; headers named like api-key, token, secret or password with a literal of 16+ characters; URL `user:password@` or credential query parameters (`api_key`, `token`, `access_token`, `key`, `secret`, ...) with literal values; literal OAuth client secrets (`oauth.clientSecret`, `oauth.client_secret`, Cursor `auth.CLIENT_SECRET`) and Codex `bearer_token`. Reference syntaxes and placeholders are skipped as for MCP-018. Same files as MCP-018. A `clientSecret` in a Codex plugin's MCP file is left to CDX-PL-019, which reports that Codex rejects the field.
**Fix**: No auto-fix - reference an environment variable, input or secret store
**Source**: modelcontextprotocol.io/docs/2026-07-28/tutorials/security/local-server-security, cursor.com/docs/mcp, code.visualstudio.com MCP configuration

<a id="mcp-029"></a>
### MCP-029 [MEDIUM] MCP Server Given the Home Directory or Filesystem Root
**Requirement**: A local MCP server SHOULD get the narrowest root: "**Grant the narrowest root that works.** Configure filesystem-oriented servers with a specific project directory, passed explicitly through the server's configuration or tool parameters — never your home directory." "**Prefer read-only.**"
**Detection**: A positional argument (not the value of a flag) that is exactly `~`, `$HOME`, `${HOME}`, `%USERPROFILE%`, `${userHome}`, `/`, a drive root, or `/Users/<name>`, `/home/<name>`, `C:\Users\<name>` with no deeper segment (placeholder names skipped); or the source of a `docker`/`podman` volume or bind mount with such a value. Same files as MCP-018.
**Fix**: No auto-fix - pass a single project directory, read-only if the server supports it
**Source**: modelcontextprotocol.io/docs/2026-07-28/tutorials/security/local-server-security

<a id="mcp-030"></a>
### MCP-030 [MEDIUM] Duplicate Tool Names Within a Server
**Requirement**: "Tool names **SHOULD** be unique within a server."
**Detection**: Case-sensitive duplicate `name` values in a `tools` list (or a `tools/list` result). Reported on the second occurrence.
**Fix**: No auto-fix - give each tool a unique name
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools

<a id="mcp-031"></a>
### MCP-031 [HIGH] Invalid x-mcp-header Annotation
**Requirement**: `x-mcp-header` values MUST NOT be empty, MUST match HTTP field-name token syntax, MUST NOT contain control characters, MUST be case-insensitively unique in the `inputSchema`, MUST only be applied to `integer`, `string` or `boolean` parameters ("Parameters with type `number` are not permitted"), and MUST be statically reachable ("via a chain consisting solely of `properties` keys"). "Clients using the Streamable HTTP transport **MUST** reject tool definitions where any `x-mcp-header` value violates these constraints", dropping the tool from `tools/list`. Also: "Server developers **SHOULD NOT** mark sensitive parameters (passwords, API keys, tokens" - reported at info level.
**Detection**: Walk each tool's `inputSchema` for `x-mcp-header` and check the constraints; sensitive property names (`password`, `secret`, `token`, `api_key`) are info. Skipped when the project pins an MCP revision older than 2026-07-28.
**Fix**: No auto-fix - correct the header name or move it to a primitive, statically reachable property
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools, modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http

<a id="mcp-032"></a>
### MCP-032 [LOW] Deprecated MCP Capability Declared
**Requirement**: New implementations SHOULD NOT add Roots, Sampling or Logging: "Deprecate the Roots, Sampling, and Logging features" ... "new implementations should not add support for them". The registry also deprecates `includeContext: "thisServer"` and `"allServers"` ("Omit the field or use `"none"`"); removal is eligible from revisions released on or after 2027-07-28.
**Detection**: `roots`, `sampling` or `logging` under `capabilities` (top level, `params` or `result`), and `params.includeContext` set to `thisServer` or `allServers`. Skipped when the project pins an MCP revision older than 2026-07-28. Info level.
**Fix**: No auto-fix - follow the deprecated-features registry
**Source**: modelcontextprotocol.io/specification/2026-07-28/changelog, modelcontextprotocol.io/specification/2026-07-28/deprecated

<a id="mcp-033"></a>
### MCP-033 [LOW] No-Parameter Tool Accepts Arbitrary Properties
**Requirement**: A tool without parameters SHOULD say so: "`{ "type": "object", "additionalProperties": false }` - **Recommended**: explicitly accepts only empty objects". `{ "type": "object" }` is valid but accepts any object.
**Detection**: `inputSchema` that is exactly `{ "type": "object" }`. Info level.
**Fix**: No auto-fix - add `"additionalProperties": false`
**Source**: modelcontextprotocol.io/specification/2026-07-28/server/tools

---

## GITHUB COPILOT RULES

<a id="cop-001"></a>
### COP-001 [HIGH] Empty Copilot Instruction File
**Requirement**: Copilot instruction files MUST have non-empty content
**Detection**: `content.trim().is_empty()` after stripping frontmatter
**Fix**: Add meaningful instructions
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/add-custom-instructions/add-repository-instructions, code.visualstudio.com/docs/agent-customization/custom-instructions

<a id="cop-002"></a>
### COP-002 [HIGH] Scoped Instructions Without applyTo or Valid Frontmatter
**Requirement**: A path-specific instruction file (`.github/instructions/**/*.instructions.md`) MUST have valid YAML frontmatter and SHOULD set `applyTo`. GitHub.com and Copilot CLI apply the file only through it ("At the start of the file, create a frontmatter block containing the `applyTo` keyword"). VS Code documents `applyTo` as optional: "If you omit both `description` and `applyTo`, attach the file manually when you want to use it", and a `description` enables on-demand loading.
**Detection**: YAML parse error or unclosed frontmatter: error. No frontmatter or no `applyTo`: warning. No `applyTo` but a non-empty `description`: info (VS Code loads the file on demand; GitHub.com and Copilot CLI do not apply it).
**Fix**: Auto-fix (unsafe) - insert frontmatter with `applyTo: "**"` when the file has none (it changes which requests use the file)
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/add-custom-instructions/add-repository-instructions ("Creating path-specific custom instructions"), code.visualstudio.com/docs/agent-customization/custom-instructions ("Instructions file format")

<a id="cop-003"></a>
### COP-003 [HIGH] Invalid Glob Pattern in applyTo
**Requirement**: `applyTo` field MUST contain valid glob patterns. "You can specify multiple patterns by separating them with commas."
**Detection**: Split on commas outside brace and bracket groups, then parse each pattern; reported at the `applyTo` line
**Fix**: Correct the glob syntax
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/add-custom-instructions/add-repository-instructions

<a id="cop-004"></a>
### COP-004 [MEDIUM] Unknown Frontmatter Keys
**Requirement**: Scoped instruction frontmatter SHOULD only contain keys Copilot reads: `applyTo` and `excludeAgent` (GitHub), and `name` ("Display name shown in the UI") and `description` (VS Code)
**Detection**: Top-level frontmatter keys outside that set
**Fix**: [AUTO-FIX, safe] Remove the whole entry (key line and continuation lines); offered only when the edited frontmatter re-parses to the original mapping without the key
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/add-custom-instructions/add-repository-instructions, code.visualstudio.com/docs/agent-customization/custom-instructions

<a id="cop-005"></a>
### COP-005 [HIGH] Invalid excludeAgent Value
**Requirement**: The `excludeAgent` frontmatter field in scoped instruction files MUST be `"code-review"` or `"cloud-agent"` ("Use either `\"code-review\"` or `\"cloud-agent\"`"). `coding-agent`, which earlier agnix versions suggested, is accepted with a LOW note.
**Detection**: Parse frontmatter, validate `excludeAgent` value against allowed set
**Fix**: Auto-fix (unsafe) - replace with the closest documented value. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `excludeAgent` changed: not for a value on several lines. A nested `excludeAgent` or a `excludeAgent:` line inside a block scalar is not what gets edited
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/add-custom-instructions/add-repository-instructions, docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-custom-instructions

<a id="cop-006"></a>
### COP-006 [MEDIUM] Instruction File Over About 1,000 Lines
**Requirement**: A Copilot instruction file SHOULD stay within about 1,000 lines: "**Best practice**: Limit any single instruction file to a maximum of about 1,000 lines. Beyond this, the quality of responses may deteriorate."
**Detection**: `.github/copilot-instructions.md` and `.github/instructions/**/*.instructions.md` with more than 1,000 lines, reported at line 1,001. The earlier 4,000-character figure appears only inside a sample prompt of a 2025 GitHub blog post, not in the docs.
**Fix**: Remove redundant or generic instructions, or move language- and path-specific guidance into `*.instructions.md` files with `applyTo`
**Source**: docs.github.com/en/copilot/tutorials/customize-code-review ("Keep instructions short and focused")

<a id="cop-007"></a>
### COP-007 [HIGH] Custom Agent Missing Description
**Requirement**: Custom Copilot agent files MUST include a non-empty `description` frontmatter field ("`description` | **Required** string" on GitHub.com and in Copilot CLI). Agents with `target: vscode` are exempt: VS Code says "All fields in this table are optional."
**Detection**: Parse frontmatter and verify `description` exists and is non-empty, unless `target` is `vscode`
**Fix**: Add `description` to frontmatter
**Source**: docs.github.com/en/copilot/reference/custom-agents-configuration, code.visualstudio.com/docs/agents/reference/custom-agent-file-reference

<a id="cop-008"></a>
### COP-008 [MEDIUM] Custom Agent Unknown or Invalid Frontmatter Field
**Requirement**: Custom agent frontmatter SHOULD only use the documented fields with documented types: `name`, `description`, `target`, `tools`, `model`, `disable-model-invocation`, `user-invocable`, `infer`, `mcp-servers`, `metadata` (GitHub) and `argument-hint`, `agents`, `reasoning-effort`, `handoffs`, `hooks` (VS Code). VS Code types `model` as "String or array of strings" and `reasoning-effort` as "`low`, `medium`, `high`, `xhigh`, or `max`".
**Detection**: Unknown top-level keys; wrong types for `disable-model-invocation`, `user-invocable`, `metadata`, `model`, `tools`, `agents` (array of strings), `hooks` (mapping) and `reasoning-effort` (one of the five values)
**Fix**: [AUTO-FIX, safe] Remove an unknown field when the whole entry can be removed exactly (verified by re-parsing); value-type problems are not auto-fixed
**Source**: docs.github.com/en/copilot/reference/custom-agents-configuration, code.visualstudio.com/docs/agents/reference/custom-agent-file-reference

<a id="cop-009"></a>
### COP-009 [HIGH] Custom Agent Invalid Target
**Requirement**: Custom agent `target` MUST be `vscode` or `github-copilot`
**Detection**: Parse `target` and validate against allowed values
**Fix**: [AUTO-FIX] Set `target` to `vscode` or `github-copilot`. The automatic edit is offered only when re-parsing the edited frontmatter shows that exactly the top-level `target` changed: not for a value on several lines. A nested `target` or a `target:` line inside a block scalar is not what gets edited
**Source**: docs.github.com/en/copilot/reference/custom-agents-configuration, code.visualstudio.com/docs/agents/reference/custom-agent-file-reference

<a id="cop-010"></a>
### COP-010 [MEDIUM] Custom Agent infer Field Must Be Boolean
**Requirement**: Custom agent `infer` field MUST be a boolean when present
**Detection**: Parse custom agent frontmatter and validate that `infer` is boolean
**Fix**: Set `infer` to either `true` or `false`
**Source**: docs.github.com/en/copilot/reference/custom-agents-configuration, code.visualstudio.com/docs/agents/reference/custom-agent-file-reference

<a id="cop-011"></a>
### COP-011 [HIGH] Custom Agent Prompt Body Exceeds Length Limit
**Requirement**: Custom agent prompt body MUST be at most 30,000 characters ("The prompt can be a maximum of 30,000 characters.")
**Detection**: Count body characters after frontmatter and check `> 30000`
**Fix**: Reduce prompt body length
**Source**: docs.github.com/en/copilot/reference/custom-agents-configuration

<a id="cop-012"></a>
### COP-012 [LOW] Custom Agent Field Ignored on GitHub.com
**Requirement**: "The `argument-hint` and `handoffs` properties from VS Code and other IDE custom agents are currently not supported for Copilot cloud agent on GitHub.com. They are ignored to ensure compatibility." VS Code uses both, so an agent shared between GitHub.com and an IDE may keep them.
**Detection**: Info when an agent without `target: vscode` sets `argument-hint` or `handoffs`. `model` is a documented GitHub.com property and is not reported.
**Fix**: No auto-fix (deleting the fields changes VS Code behavior); set `target: vscode` for an IDE-only agent
**Source**: docs.github.com/en/copilot/reference/custom-agents-configuration

<a id="cop-013"></a>
### COP-013 [HIGH] Prompt File Empty Body
**Requirement**: Reusable prompt files (`.github/prompts/*.prompt.md`) MUST contain non-empty prompt body content ("The body contains the prompt text in Markdown format.")
**Detection**: Parse optional frontmatter and check body for non-whitespace content
**Fix**: Add prompt body content
**Source**: code.visualstudio.com/docs/agent-customization/prompt-files

<a id="cop-014"></a>
### COP-014 [MEDIUM] Prompt File Unknown Frontmatter Field
**Requirement**: Prompt file frontmatter SHOULD only use the documented fields `description`, `name`, `argument-hint`, `agent`, `model` and `tools`
**Detection**: Parse frontmatter and detect unknown top-level keys
**Fix**: [AUTO-FIX, safe] Remove the whole unknown entry when it can be removed exactly (verified by re-parsing)
**Source**: code.visualstudio.com/docs/agent-customization/prompt-files

<a id="cop-015"></a>
### COP-015 [LOW] Prompt File Agent Not Found
**Requirement**: The prompt file `agent` field SHOULD name "`ask`, `agent`, `plan`, or the name of a custom agent"
**Detection**: Info when `agent` is none of the three built-in values and the repository has a `.github/agents/` folder in which no agent matches by file ID (file name without `.agent.md` or `.md`) or `name` (`.claude/agents/` is searched too). Not reported when the repository has no `.github/agents/` folder, since user and organization agents are not visible. A case-only mismatch is named in the suggestion.
**Fix**: No auto-fix (the earlier fix rewrote valid values such as `agent` and `plan`)
**Source**: code.visualstudio.com/docs/agent-customization/prompt-files ("Prompt file format")

<a id="cop-017"></a>
### COP-017 [HIGH] Copilot Hook File Schema
**Requirement**: Copilot hook files MUST match the hooks reference. Copilot loads every `.github/hooks/*.json` file ("stored in your repository at `.github/hooks/*.json`") and the CLI also `~/.copilot/hooks/*.json`; "The JSON must contain a `version` field with a value of `1` and a `hooks` object containing arrays of hook definitions." Events are `agentStop`, `errorOccurred`, `notification`, `permissionRequest`, `postToolUse`, `postToolUseFailure`, `preCompact`, `preToolUse`, `sessionEnd`, `sessionStart`, `subagentStart`, `subagentStop`, `userPromptSubmitted` and `userPromptTransformed`, plus their documented PascalCase aliases. Command entries default to `type: "command"` ("Defaults to `\"command\"` when omitted") and need `bash`, `powershell`, `command` or `exec`; `http` entries need `url`; `prompt` entries need `prompt`. VS Code's native format ("PascalCase events without a numeric `version` property") is accepted with a note that Copilot CLI and cloud agent skip it. Inline `hooks` in `.github/copilot/settings.json` and `~/.copilot/settings.json` use the same entries and are strict: "any item-level validation error rejects the whole `hooks` field".
**Detection**: Parse JSON with spans; report invalid JSON, a missing or wrong `version`, a `hooks` value that is not an event map (the undocumented array form included), unknown events (with a near-miss suggestion), non-array event lists, malformed entries, a `command` written as an object, and wrongly typed fields, each at the offending key or value
**Fix**: Correct the hook file structure
**Source**: docs.github.com/en/copilot/reference/hooks-reference, docs.github.com/en/copilot/concepts/agents/hooks, code.visualstudio.com/docs/agent-customization/hooks

<a id="cop-018"></a>
### COP-018 [HIGH] Invalid copilot-setup-steps Job
**Requirement**: `copilot-setup-steps.yml` MUST define a job named `copilot-setup-steps` ("The job MUST be called `copilot-setup-steps` or it will not be picked up by Copilot.") on a supported runner: "Copilot cloud agent is only compatible with Ubuntu x64 and Windows 64-bit runners. Runners with macOS or other operating systems are not supported." Larger, self-hosted and ARC runner labels are documented.
**Detection**: Parse workflow YAML; report a missing `jobs.copilot-setup-steps` job and a `runs-on` label (string, list or `labels` of a group) that names macOS. Other labels and expressions are accepted; `steps` is optional.
**Fix**: Add or correct the `copilot-setup-steps` job in the workflow
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/customize-the-agent-environment

<a id="cop-019"></a>
### COP-019 [HIGH] Plugin Manifest Missing Required Fields
**Requirement**: A Copilot CLI plugin manifest MUST be valid JSON with a `name`. The legacy manifest's only required field is `name` (`description` and `version` are "Optional metadata fields"); an Agent Plugins 1.0 manifest requires `$schema` and `name`, and "If a plugin declares an Agent Plugins version that Copilot CLI doesn't support, the CLI rejects the plugin". Copilot CLI reads the manifest from "Agent Plugins (v1.0.0 or v1.1.0): `plugin.json` at the plugin root. A root manifest targeting Agent Plugins takes precedence over `.plugin/plugin.json` and `.claude-plugin/plugin.json` per spec §5.1. Legacy plugins: `.plugin/plugin.json`, `plugin.json`, `.github/plugin/plugin.json`, or `.claude-plugin/plugin.json` (checked in this order)" (CLI plugin reference, "File locations"). "A manifest without one of these exact values uses the legacy format and loads as before", and the `com.github.copilot` component locations "apply only to Agent Plugins 1.0 plugins", so an Agent Plugins layout whose manifest has no `$schema` loads without them (the legacy MCP files are `.mcp.json` and `.github/mcp.json`, not `mcp.json`).
**Detection**: The manifests Copilot CLI reads (also for COP-020 and COP-039): `.github/plugin/plugin.json` and `.plugin/plugin.json`; a root `plugin.json` when the run selects Copilot (`tools`) or the CC-PL-001 signals mark it as an Agent Plugins or Copilot manifest (an agent-plugins.org `$schema`; a `.claude-plugin/plugin.json` or a `com.github.copilot/` directory beside it; a root `mcp.json` with an Agent Plugins `$schema`; `extensions`, `category` or `tags` and no field only Claude Code documents), skipping a legacy one that has a `.plugin/plugin.json` beside it; and `.claude-plugin/plugin.json` only when the run selects Copilot and the plugin root has no `.plugin/plugin.json`, `plugin.json` or `.github/plugin/plugin.json`, because Claude Code owns that file and Copilot CLI reads it only as the last legacy location (an unscoped run gets no Copilot finding on it). The format follows the file's `$schema`. Errors: invalid JSON, a non-object root, a missing `name`, or an agent-plugins.org `$schema` other than the 1.0.0 and 1.1.0 schemas; on `.claude-plugin/plugin.json` the parse error and the missing name are left to CC-PL-006 and CC-PL-004 when those rules run. Warning: a root manifest without an Agent Plugins `$schema` beside a `com.github.copilot/` directory or an Agent Plugins `mcp.json`, unless it sets legacy component paths.
**Fix**: Manual
**Source**: docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference

<a id="cop-020"></a>
### COP-020 [MEDIUM] Plugin Invalid Field Types
**Requirement**: Plugin manifest fields SHOULD have the documented types: strings for `name`, `version`, `description`, `homepage`, `repository`, `license` and `category`; string arrays for `keywords` and `tags`; an object for `author`; "string | string[]" for the legacy component paths `agents`, `skills` and `commands`; "string | object" for `hooks`, `mcpServers` and `lspServers`
**Detection**: Check each present field's JSON type, at the value, in the manifests COP-019 covers; on `.claude-plugin/plugin.json` the types of `name`, `description` and `version` (CC-PL-004), `author` (CC-PL-009) and `homepage` (CC-PL-010) are left to Claude Code's rules when those run
**Fix**: Manual
**Source**: docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference

<a id="cop-025"></a>
### COP-025 [LOW] Agent File Wrong Location
**Requirement**: `.agent.md` files SHOULD be in a folder Copilot reads agents from: `.github/agents/` (any depth), `~/.copilot/agents/`, a root `agents/` folder (organization and enterprise agents in the `.github` or `.github-private` repository, and CLI plugin agents), or VS Code's profile `prompts/` folder
**Detection**: Info for a `*.agent.md` file outside every such folder (Claude Code agent folders and documentation folders are not checked)
**Fix**: Manual - move file
**Source**: docs.github.com/en/copilot/concepts/agents/copilot-cli/about-custom-agents, code.visualstudio.com/docs/agent-customization/custom-agents, docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference

<a id="cop-027"></a>
### COP-027 [LOW] Deprecated Infer Field
**Requirement**: Agents SHOULD replace `infer` with `disable-model-invocation` and `user-invocable`: GitHub marks it "**Retired**. Use `disable-model-invocation` and `user-invocable` instead." and VS Code "**Deprecated.**" VS Code still reads it, so this is a LOW migration note.
**Detection**: Check for infer key in .agent.md frontmatter
**Fix**: [AUTO-FIX, unsafe] Migrate an unambiguous boolean `infer` to `disable-model-invocation` (inverted) and default `user-invocable: true` independently of `infer`. Preserve explicit boolean replacement fields; refuse ambiguous or wrong-type fields. Review invocation behavior before applying.
**Source**: docs.github.com/en/copilot/reference/custom-agents-configuration, code.visualstudio.com/docs/agents/reference/custom-agent-file-reference

<a id="cop-028"></a>
### COP-028 [HIGH] Custom Agent MCP Secret Without COPILOT_MCP_ Prefix
**Requirement**: Secrets and variables referenced by a custom agent's `mcp-servers` MUST be named `COPILOT_MCP_*`: "Only Agents secrets and variables with names prefixed with `COPILOT_MCP_` will be available to your MCP configuration." and "Referenced names must start with `COPILOT_MCP_`."
**Detection**: In `mcp-servers.<server>.env` and `.headers` values: `${{ secrets.NAME }}` or `${{ vars.NAME }}` without the prefix is an error; `$NAME`, `${NAME}` or `${NAME:-default}` without the prefix is a warning (the CLI may read the variable from the local environment). Skipped for `target: vscode` agents, since `mcp-servers` is "Not used in VS Code and other IDE custom agents".
**Fix**: Manual - rename the Agents secret or variable
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/configure-mcp-servers, docs.github.com/en/copilot/reference/custom-agents-configuration

<a id="cop-029"></a>
### COP-029 [MEDIUM] copilot-setup-steps Job Setting Ignored
**Requirement**: The `copilot-setup-steps` job SHOULD use only the settings Copilot honors: "you can only customize the following settings of the `copilot-setup-steps` job. If you try to customize other settings, your changes will be ignored." The list is `steps`, `permissions`, `runs-on`, `services`, `snapshot` and `timeout-minutes` ("maximum value: `59`").
**Detection**: Warning for each other job key (a display `name` is not reported) and for `timeout-minutes` above 59, at the key's line
**Fix**: Manual - move job-level settings such as `env` into the steps
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/customize-the-agent-environment

<a id="cop-030"></a>
### COP-030 [MEDIUM] File Reference Copilot CLI Does Not Load
**Requirement**: `@` file references SHOULD be ones Copilot CLI loads: "Referenced files must remain within the repository, or within the custom instructions directory for local instructions. Absolute paths and paths beginning with `~/` are not loaded. File references are not expanded in `GEMINI.md` or `*.instructions.md` files."
**Detection**: In `.github/copilot-instructions.md`: `@` imports that are absolute, start with `~`, or resolve outside the project root. In `*.instructions.md`: any `@` import. AGENTS.md, CLAUDE.md and GEMINI.md are checked only when the run targets Copilot (`tools = ["copilot"]`), since Claude Code and Gemini CLI expand their own imports. Uses the shared import parser (code spans and fences excluded).
**Fix**: Manual - reference a repository file or copy the content
**Source**: docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-custom-instructions ("Referencing other files")

<a id="cop-031"></a>
### COP-031 [HIGH] Copilot Hook Entry Violates Documented Constraints
**Requirement**: Hook entries MUST respect the hooks reference: "By default, only `https://` URLs are allowed. Non-TLS `http://` requests are rejected, except for `http://localhost`, `http://127.*`, and `http://[::1]` when `COPILOT_HOOK_ALLOW_LOCALHOST=1` is set"; for `preToolUse` and `permissionRequest` the URL "must use `https://` because the response can grant tool permissions"; with `allowedEnvVars` "`url` must use `https://`"; prompt hooks "are only supported on `sessionStart`"; "Do not combine `exec` with `bash`, `powershell`, or `command`"; and a matcher "is compiled as `^(?:PATTERN)$` ... Invalid regexes cause the hook entry to be skipped".
**Detection**: Error for each violation, at the URL, key or matcher; info for an http localhost URL (allowed only with the environment opt-in). Matchers are compiled with an ECMAScript regex engine. PascalCase `PreToolUse` and `PermissionRequest` matchers follow Claude's semantics, so `*`, `**`, an empty value and `|`-separated names are not regexes there.
**Fix**: Manual
**Source**: docs.github.com/en/copilot/reference/hooks-reference ("HTTP hooks", "Prompt hooks", "Command hooks", "Matcher filtering")

<a id="cop-032"></a>
### COP-032 [LOW] Legacy Chat Mode File
**Requirement**: Chat mode files SHOULD be migrated: "Custom agents were previously known as custom chat modes." and "If you have existing `.chatmode.md` files, rename them to `.agent.md` and place them in one of the supported custom agent locations."
**Detection**: Any `*.chatmode.md` file; a LOW migration note only, the file is not validated as an agent
**Fix**: Manual - rename to `.agent.md` and move to `.github/agents/`
**Source**: code.visualstudio.com/docs/agent-customization/custom-agents ("Are custom agents different from chat modes?")

<a id="cop-033"></a>
### COP-033 [MEDIUM] Invalid Custom Agent Filename
**Requirement**: A custom agent file name MUST use only the documented characters: "the filename may only contain the following characters: `.`, `-`, `_`, `a-z`, `A-Z`, `0-9`."
**Detection**: Agent files in Copilot agent folders whose name, without `.agent.md` or `.md`, has any other character
**Fix**: Manual - rename the file
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/create-custom-agents

<a id="cop-034"></a>
### COP-034 [MEDIUM] Custom Agent MCP Server Tools List
**Requirement**: Each MCP server in a custom agent MUST list its `tools` ("Required keys for local and remote MCP servers"), and SHOULD allowlist specific tools: "We strongly recommend that you allowlist specific read-only tools, since the agent will be able to use these tools autonomously and will not ask you for approval first."
**Detection**: `mcp-servers.<server>` without `tools`: warning. `tools` containing `"*"`: info. Skipped for `target: vscode` agents.
**Fix**: Manual
**Source**: docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/configure-mcp-servers, docs.github.com/en/copilot/reference/custom-agents-configuration

<a id="cop-035"></a>
### COP-035 [MEDIUM] MCP File Uses Unsupported Feature or Wrong Server Key
**Requirement**: MCP files SHOULD use the features their format supports: "Portable files use a top-level `mcpServers` object. The VS Code format uses `servers`." and "Portable configurations don't support VS Code input variables or environment files. Servers requiring interactive inputs aren't forwarded to Copilot harness sessions." Workspace-root `.mcp.json` supports "stdio and HTTP" transports and no working directory.
**Detection**: `.vscode/mcp.json` with `mcpServers` and no `servers`; `~/.copilot/mcp-config.json` with `servers` and no `mcpServers`, `envFile`, or `${input:...}`; workspace `.mcp.json` (only when the run targets Copilot, since it is also Claude Code's file) with `servers`, `envFile`, `cwd`, `type: "sse"` (only while MCP-012, which reports SSE servers in every MCP file, is disabled) or `${input:...}`
**Fix**: Manual
**Source**: code.visualstudio.com/docs/agents/reference/mcp-configuration ("Configuration file"), code.visualstudio.com/docs/agent-customization/mcp-servers ("Choose a configuration destination")

<a id="cop-036"></a>
### COP-036 [LOW] Copilot Hook Skipped by Cloud Agent or Missing Script
**Requirement**: Repository hooks SHOULD run where they are deployed: under cloud agent "Only the `bash` field is honored; `powershell` entries are ignored. The cross-platform `command` field is honored as a fallback.", and the troubleshooting steps ask to "Verify the script you are calling from your hook is executable" and "Check that the script has a proper shebang".
**Detection**: Info for a `.github/hooks/*.json` command entry with only `powershell`; for a `bash` or `command` whose first word is a relative script path (`./x.sh`, `scripts/x.py`) that does not exist at the repository root (entries with `cwd` are skipped); and for such a script without a `#!` first line. The executable bit is not checked.
**Fix**: Manual
**Source**: docs.github.com/en/copilot/reference/hooks-reference ("Cloud agent execution environment"), docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/use-hooks ("Troubleshooting")

<a id="cop-037"></a>
### COP-037 [MEDIUM] Literal Secret in Copilot Hook
**Requirement**: Hook files SHOULD NOT hold credentials: "**Never log sensitive data, such as tokens or passwords**". Hook files in `.github/hooks/` are committed.
**Detection**: `env` and `headers` values whose key names a credential (token, secret, password, API key, authorization) and whose value is a literal secret rather than a variable reference or placeholder (shared plaintext-secret heuristic)
**Fix**: Manual - read the value from the environment
**Source**: docs.github.com/en/copilot/concepts/agents/hooks ("Security considerations"), docs.github.com/en/copilot/reference/hooks-reference

<a id="cop-038"></a>
### COP-038 [LOW] Code Review Instruction Points to an External Link
**Requirement**: Code review instructions SHOULD NOT depend on external links: "**Follow external links**" is listed under unsupported instruction types, for example "`Review this code according to the standards at https://example.com/standards`", with the workaround "Copy the relevant content directly into your instruction file instead".
**Detection**: Info for a line outside code fences that has an http(s) URL with a directive phrase (follow, according to, refer to, adhere to, comply with, as described at, standards/guidelines/conventions at) in `.github/copilot-instructions.md` and `*.instructions.md`, unless the file sets `excludeAgent: "code-review"`
**Fix**: Manual - copy the guidance in
**Source**: docs.github.com/en/copilot/tutorials/customize-code-review ("What not to do")

<a id="cop-039"></a>
### COP-039 [MEDIUM] Copilot Plugin Name or Manifest Constraints
**Requirement**: Plugin names and descriptions MUST meet the CLI plugin reference: the legacy `name` is a "Kebab-case plugin name (letters, numbers, and hyphens only). Maximum 64 characters."; an Agent Plugins 1.0 name must "Contain between 1 and 64 characters", "Contain only lowercase ASCII letters, digits, hyphens, and periods", "Start and end with an alphanumeric character" and "Not contain `--` or `..`"; `description` is "Max 1024 chars". The Agent Plugins 1.0 manifest is closed: "Unknown top-level fields are reported and ignored. Component path fields such as `agents`, `skills`, `hooks`, `mcpServers`, and `lspServers` are not Agent Plugins 1.0 manifest fields."
**Detection**: In the manifests COP-019 covers: warning for a name or description that breaks these limits; info for a field outside the Agent Plugins 1.0 schema in a manifest that declares it
**Fix**: Manual
**Source**: docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference ("Name constraints", "Optional metadata fields", "Agent Plugins 1.0 manifest fields")

---


## CURSOR PROJECT RULES

<a id="cur-001"></a>
### CUR-001 [HIGH] Empty Cursor Rule File
**Requirement**: Cursor .mdc rule files MUST have non-empty content
**Detection**: `content.trim().is_empty()` after stripping frontmatter
**Fix**: Add meaningful rules content
**Source**: cursor.com/docs/rules

<a id="cur-002"></a>
### CUR-002 [MEDIUM] Missing Frontmatter in .mdc File
**Requirement**: Cursor .mdc files SHOULD have YAML frontmatter with metadata
**Detection**: File doesn't start with `---` markers
**Fix**: Auto-fix (unsafe) - insert template frontmatter with description and globs fields
**Source**: cursor.com/docs/rules

<a id="cur-003"></a>
### CUR-003 [HIGH] Invalid YAML Frontmatter
**Requirement**: .mdc file frontmatter MUST be valid YAML
**Detection**: YAML parse error on frontmatter content
**Fix**: Fix YAML syntax errors in frontmatter
**Source**: cursor.com/docs/rules

<a id="cur-004"></a>
### CUR-004 [HIGH] Invalid Glob Pattern in globs Field
**Requirement**: `globs` field MUST contain valid glob patterns. The scalar form carries several patterns in one string - "Separate multiple patterns with commas", with `docs/**/*.md, docs/**/*.mdx` as the doc's own example.
**Detection**: Split on commas at brace/bracket depth 0, then parse each pattern. Validating the whole string was intermittently wrong: the doc's literal example happens to parse as one pattern, while `src/**, tests/**` does not.
**Fix**: Correct the glob syntax
**Source**: cursor.com/docs/rules

<a id="cur-005"></a>
### CUR-005 [MEDIUM] Unknown Frontmatter Keys
**Requirement**: .mdc frontmatter SHOULD only contain known keys (description, globs, alwaysApply)
**Detection**: Check for keys other than known keys in frontmatter
**Fix**: Remove unknown keys
**Source**: cursor.com/docs/rules

<a id="cur-006"></a>
### CUR-006 [LOW] Legacy .cursorrules File Detected
**Requirement**: Projects SHOULD migrate from `.cursorrules` to `.cursor/rules/*.mdc`: the file "is legacy and will be deprecated". Cursor still reads it, so this is a LOW migration note. Cline reads `.cursorrules` but not `.cursor/rules/` ("Cursor Rules | `.cursorrules` | Automatically detected"), so rules both tools should see belong in AGENTS.md.
**Detection**: File named `.cursorrules` (info)
**Fix**: Create `.cursor/rules/` and move the rules into .mdc files, or into AGENTS.md
**Source**: cursor.com/help/customization/rules ("How do I migrate from .cursorrules?"), cursor.com/docs/rules, docs.cline.bot/customization/cline-rules ("Supported Rule Types")

<a id="cur-007"></a>
### CUR-007 [MEDIUM] alwaysApply with Redundant globs
**Requirement**: When `alwaysApply: true`, the `globs` field SHOULD NOT be set (it is redundant)
**Detection**: Frontmatter has both `alwaysApply: true` and a `globs` field
**Fix**: [AUTO-FIX] Remove the `globs` field with every line of its value (safe). Offered only when re-parsing the edited frontmatter shows that nothing but `globs` is gone. A comment line after the value stays
**Source**: cursor.com/docs/rules

<a id="cur-008"></a>
### CUR-008 [HIGH] Invalid alwaysApply Type
**Requirement**: `alwaysApply` MUST be a boolean (`true`/`false`), not a quoted string
**Detection**: `alwaysApply` value is a string (e.g., `"true"` or `"false"`) instead of a boolean
**Fix**: Auto-fix (safe) - convert quoted string to unquoted boolean. Offered only when re-parsing the edited frontmatter shows that exactly the top-level `alwaysApply` changed, to the boolean
**Source**: cursor.com/docs/rules

<a id="cur-009"></a>
### CUR-009 [MEDIUM] Rule Applied Only When Mentioned
**Requirement**: A rule with none of `alwaysApply`, `globs` and `description` SHOULD say how it applies: the behavior table gives it "Included only when you `@`-mention the rule in chat.", and "For `Apply Intelligently`, ensure a description is defined." A rule that sets `alwaysApply: false` explicitly is manual on purpose and not reported.
**Detection**: Frontmatter has no `alwaysApply`, no `globs`, and no (or an empty) `description`
**Fix**: Add a `description` (Apply Intelligently), `globs` (Apply to Specific Files) or `alwaysApply: false` (manual on purpose)
**Source**: cursor.com/docs/rules ("Rule anatomy", "FAQ")

<a id="cur-010"></a>
### CUR-010 [HIGH] Invalid .cursor/hooks.json Schema
**Requirement**: `.cursor/hooks.json` MUST define an object `hooks` map and a `version` field. The per-file options table documents `version` as `| version | number | required | Config schema version. Must be a positive integer (use 1). |`, and every hooks.json example in the doc carries `"version": 1`. Zero, negative, fractional, and non-numeric values are invalid; `1.0` is accepted because JSON has one number type and its value is the integer 1.
**Detection**: Parse JSON, validate the `hooks` shape, report a missing `version`, and check that a present `version` is an integer >= 1
**Fix**: Add `"version": 1` and the `hooks` object; correct `version` if it is not a positive integer
**Source**: cursor.com/docs/hooks

<a id="cur-011"></a>
### CUR-011 [MEDIUM] Unknown Cursor Hook Event Name
**Requirement**: Hook event names in `.cursor/hooks.json` SHOULD use documented Cursor events, including `workspaceOpen`
**Detection**: Validate each `hooks.<event>` key against allowlisted event names
**Fix**: [AUTO-FIX, unsafe] Rename event keys to supported Cursor hook events. The key renamed is the member of the top-level `hooks` object in the parsed file, not the first key of that name in the text; no edit for a key written with escapes, when the supported name is already a key of `hooks`, or when two unknown events lead to the same name (the object would hold that key twice)
**Source**: cursor.com/docs/hooks

<a id="cur-012"></a>
### CUR-012 [HIGH] Hook Entry Missing Required Command Field
**Requirement**: Each hook entry MUST include a `command` field, except `type: "prompt"` entries. "Prompt hooks use an LLM to evaluate a natural language condition" and carry `prompt` instead - the doc's example has only `type`, `prompt` and `timeout`. CUR-018 checks `prompt` for those.
**Detection**: Parse `hooks.<event>[]` objects and check for missing `command`, skipping entries whose `type` is `prompt`
**Fix**: Add a non-empty command to each hook object
**Source**: cursor.com/docs/hooks

<a id="cur-013"></a>
### CUR-013 [HIGH] Invalid Cursor Hook Type Value
**Requirement**: Hook `type` MUST be `command` or `prompt` when present
**Detection**: Parse hook entries and validate `type` values
**Fix**: [AUTO-FIX, unsafe] Change invalid `type` values to supported values
**Source**: cursor.com/docs/hooks

<a id="cur-014"></a>
### CUR-014 [HIGH] Invalid Cursor Subagent Frontmatter
**Requirement**: `.cursor/agents/**/*.md` files MUST have valid YAML frontmatter. All fields are optional: `name` defaults to the filename and `model` defaults to `inherit`. Specific model IDs may append `[id=value]` parameter lists, including empty `[]`. In a plugin agent shared by Cursor and Claude Code, Cursor's `readonly` and `is_background` fields MUST be booleans.
**Detection**: Parse frontmatter and validate optional typed fields (`name`, `description`, `model`, `readonly`, `is_background`) when present. On a shared plugin agent, validate the two Cursor-specific boolean fields when Cursor is selected; CC-AG-019 accepts their names without weakening this type check.
**Fix**: Correct frontmatter keys, naming format, and value types
**Source**: cursor.com/docs/subagents

<a id="cur-015"></a>
### CUR-015 [MEDIUM] Empty Cursor Subagent Body
**Requirement**: `.cursor/agents/**/*.md` Cursor subagent markdown files SHOULD include body instructions after frontmatter
**Detection**: Parse file and check that body content is non-empty after frontmatter
**Fix**: Add clear subagent instructions below frontmatter
**Source**: cursor.com/docs/subagents

<a id="cur-016"></a>
### CUR-016 [HIGH] Invalid .cursor/environment.json Schema
**Requirement**: `.cursor/environment.json` MUST match the published schema at cursor.com/schemas/environment.schema.json. Comments are allowed, trailing commas are not, no root field is required, `build` needs `dockerfile` or `dockerfileContents` (the schema's `anyOf`) with an optional `context`, and unknown root/build fields are rejected except for the conventional root `$schema` association key. The optional `clone` object allows only `depth`, `shallowSince`, `singleBranch`, `tags`, `filter`, `bundleUri`, and `extraArgs`. Unknown fields, wrong types, out-of-range depths, strings outside the documented formats, and unsupported `extraArgs` are errors. An option cannot be set twice, including through `extraArgs`. Use at most one of `depth`, `shallowSince`, and `bundleUri`; `shallowSince` also conflicts with `singleBranch: false`. The root accepts the union of the schema's `common` and `container` definitions: `name`, `platform` (`ubuntu`, `windows`, or `macos`), `virtualization` (`default` or `nested`), `user`, `baseInstall`, `install`, `start`, `repositoryDependencies`, `disableAllMcpServers`, `mcpServerAllowlist`, `egressAllowlist` (array of strings), `egressMode` (`allow_all`, `parent_plus_network_settings`, `default_with_network_settings`, or `network_settings_only`), `chromeExecutablePath`, `enable_testing` (boolean or the strings `"true"`/`"false"`), `ports`, `terminals`, `build`, `image`, `snapshot`, and `agentCanUpdateSnapshot`, plus `shell` (`bash` or `powershell`) when `platform` is `windows` and `macos` (an object with an optional `xcode` version string matching the published pattern) when `platform` is `macos`. Each `mcpServerAllowlist` entry identifies an HTTP server by `serverUrl` or a stdio server by `command`, with an optional `toolAllowlist` array of strings. Terminal entries require only `command`; `name` and `description` are optional. `update` is not in the schema and is reported as renamed to `install`.
**Detection**: Strip JSON comments, parse JSON, enforce the root/build/MCP-server closed-field sets (including conditional `shell` and `macos` root keys), and validate platform, virtualization, setup strings, repository dependencies, MCP policy, egress policy, testing flag, ports, build fields, image and snapshot fields, macOS Xcode pin, and terminal entries
**Fix**: Correct field types; rename `update` to `install`
**Source**: cursor.com/docs/cloud-agent/setup

<a id="cur-017"></a>
### CUR-017 [MEDIUM] Invalid Hook Entry Field Types
**Requirement**: Hook entry fields SHOULD have correct types (timeout: positive number, loop_limit: number|null, failClosed: boolean, matcher: regex string where an empty string or `"*"` matches everything)
**Detection**: Check field types in hook entries
**Fix**: Manual
**Source**: cursor.com/docs/hooks

<a id="cur-018"></a>
### CUR-018 [MEDIUM] Invalid or Missing Prompt Hook Field
**Requirement**: Prompt-type hooks SHOULD have a non-empty string `prompt` field
**Detection**: Check for `type: "prompt"` without a non-empty string prompt
**Fix**: Manual
**Source**: cursor.com/docs/hooks

<a id="cur-019"></a>
### CUR-019 [LOW] Invalid Prompt Hook Model Type
**Requirement**: model field on prompt hooks MAY be validated as string
**Detection**: Check model field type
**Fix**: Manual
**Source**: cursor.com/docs/hooks

<a id="cur-020"></a>
### CUR-020 [HIGH] Ignored Plain Markdown Cursor Rule
**Requirement**: Project rules under `.cursor/rules/` MUST use the `.mdc` extension. Cursor explicitly ignores plain `.md` files in this directory.
**Detection**: Classify `.cursor/rules/**/*.md` so agnix can report the ignored extension before validating content
**Fix**: Rename the file with a `.mdc` extension
**Source**: cursor.com/docs/rules

<a id="cur-021"></a>
### CUR-021 [MEDIUM] Cursor Rule Over 500 Lines
**Requirement**: A project rule SHOULD stay under 500 lines: "Keep rules under 500 lines" and "Split large rules into multiple, composable rules" (docs), "Keep rules under 500 lines. Split large rules into smaller, focused files." (help)
**Detection**: `.cursor/rules/**/*.mdc` with more than 500 lines, reported at line 501. Legacy `.cursorrules` files get only the CUR-006 migration note.
**Fix**: Split the rule into focused rules and reference files instead of copying them
**Source**: cursor.com/docs/rules ("Best practices"), cursor.com/help/customization/rules

<a id="cur-022"></a>
### CUR-022 [HIGH] Project Hook Script Path Relative to the Wrong Base
**Requirement**: Script paths in a project `.cursor/hooks.json` MUST be relative to the project root: "Project hooks run from the **project root**, so use `.cursor/hooks/format.sh` (not `./hooks/format.sh`)" and "For project hooks, use paths like `.cursor/hooks/script.sh` (relative to project root), not `./hooks/script.sh` (which would look for `<project>/hooks/script.sh`)."
**Detection**: For each command hook whose first word is a relative path: an error when the path does not exist at the project root but does under `.cursor/`; a warning when it starts with `./hooks/` or `hooks/` and the project has no `hooks/` directory. The user file `~/.cursor/hooks.json`, which runs from `~/.cursor/`, is not checked.
**Fix**: [AUTO-FIX, unsafe] Prefix the path with `.cursor/` when that file exists (it changes which script runs)
**Source**: cursor.com/docs/hooks ("Project hooks (.cursor/)", "Configuration")

<a id="cur-023"></a>
### CUR-023 [LOW] Cursor Skill Uses Legacy globs
**Requirement**: Skills SHOULD scope files with `paths`: "The legacy `globs` field is still accepted as a fallback for older skills, but new skills should use `paths`."
**Detection**: A `globs` frontmatter key in a skill Cursor loads: `.cursor/skills/`, and `.agents/skills/` when the run targets Cursor (other tools read that folder too). A LOW migration note; when `paths` is also set, the note says `globs` is only a fallback.
**Fix**: [AUTO-FIX, unsafe] Rename `globs` to `paths` when `paths` is absent; offered only when the edited frontmatter re-parses to the same mapping with the key renamed
**Source**: cursor.com/docs/skills ("Scoping a skill to specific files")

<a id="cur-024"></a>
### CUR-024 [MEDIUM] MCP Field Not Supported for the Transport
**Requirement**: MCP server fields MUST match the transport: "The `envFile` option is only available for STDIO servers. Remote servers (HTTP/SSE) do not support `envFile`." and "Add an `auth` object to remote server entries that use `url`".
**Detection**: In `.cursor/mcp.json` and `~/.cursor/mcp.json`: `envFile` on a server with `url`, and `auth` on a stdio server (with `command` and no `url`), at the key
**Fix**: Manual - use `${env:NAME}` interpolation for remote servers
**Source**: cursor.com/docs/mcp ("STDIO server configuration", "Static OAuth for remote servers")

<a id="cur-025"></a>
### CUR-025 [MEDIUM] Cursor Permission Allows Everything
**Requirement**: Allowlists SHOULD name specific domains and tools. The CLI permissions reference marks "`WebFetch(*)` | Allow fetches from any domain (use with caution)" and "`Mcp(*:*)` | Allow all MCP tools (use with caution)"; for `permissions.json`, `*:*` matches "All tools from all servers" and "Allowlists and `autoRun` instructions are best-effort convenience. They are not a security guarantee."
**Detection**: Warning for `WebFetch(*)` and `Mcp(*:*)` in `permissions.allow` of `.cursor/cli.json` or `cli-config.json` (the CLI reads it from its config directory: `CURSOR_CONFIG_DIR`, else `$XDG_CONFIG_HOME/cursor`, else `~/.cursor`; agnix detects it inside a `.cursor` directory); info for `*:*` in a `permissions.json` `mcpAllowlist`
**Fix**: Manual
**Source**: web.archive.org/web/20261020102504/https://cursor.com/docs/cli/reference/permissions (archived capture, cited for the quoted rows: the documentation page moved, and on 2026-12-05 the live URL redirects to a Grok Build page that does not describe `cli.json` or `cli-config.json`), cursor.com/docs/reference/permissions; binary probe 2026-12-05: Cursor CLI 2026.12.04-3564be9, the build cursor.com/install distributes, still reads both files (`dist-package/index.js`: `(0,o.join)(t,".cursor","cli.json")` and `function m(){return(0,i.join)(a(),"cli-config.json")}`, where `a()` returns `process.env.CURSOR_CONFIG_DIR`, else `(0,i.join)(e,"cursor")` for `process.env.XDG_CONFIG_HOME`, else `(0,i.join)((0,s.homedir)(),".cursor")`)

<a id="cur-026"></a>
### CUR-026 [HIGH] Disallowed Key in a Project cli.json
**Requirement**: A project `.cursor/cli.json` MUST hold only `permissions`: "Only permissions can be configured at the project level. All other CLI settings must be set globally." Cursor CLI 2026.12.04-3564be9 checks every project file against a strict schema whose only key is `permissions`; for any other top-level key, `version` included, it reports `Invalid project config at <path>: schema validation failed` and exits with code 1.
**Detection**: Error for every top-level key of `.cursor/cli.json` other than `permissions`
**Fix**: Manual - move CLI settings to `cli-config.json` in the Cursor config directory (`CURSOR_CONFIG_DIR`, else `$XDG_CONFIG_HOME/cursor`, else `~/.cursor`) and remove any other key
**Source**: web.archive.org/web/20261008031741/https://cursor.com/docs/cli/reference/configuration ("File location"; archived capture, cited for the quoted sentences: the documentation page moved, and on 2026-12-05 the live URL redirects to a Grok Build page that does not describe `cli.json` or `cli-config.json`); binary probe 2026-12-05 of Cursor CLI 2026.12.04-3564be9, the build cursor.com/install distributes (downloads.cursor.com/lab/2026.12.04-3564be9/darwin/arm64/agent-cli-package.tar.gz, read as text, not run), `dist-package/index.js`: the project files are `(0,o.join)(t,".cursor","cli.json")` for each directory from the git root to the working directory; each is checked with `e=JSON.parse(t),a=l.r0.partial().safeParse(e)`, where `r0` is `J=i.rej(E.shape)`, `E=i.Ikc({permissions:c})` and `rej` is the zod strict object (`function de(t,e){return new ue({type:"object",shape:t,catchall:oe(),...s.A2(e)})}`); on failure the loader calls `r.onError(1,t)` with the message `Invalid project config at ${o}: schema validation failed. ${String(a.error)}`, and the CLI entry point passes `onError:(t,e)=>{(0,J.p2)(e),process.exit(t)}`

<a id="cur-027"></a>
### CUR-027 [MEDIUM] Ignored permissions.json Entry
**Requirement**: `permissions.json` entries MUST be in a form Cursor reads: "Entries that do not contain a `:` are ignored." (MCP allowlist), "Non-string entries inside either array are silently dropped.", "All fields are optional. Unknown keys are ignored.", and "If neither file is present, both are unparseable, or no file contains a given key, Grok Build falls back to the IDE allowlist for that key." (the page names the product Grok Build). Locations: the reference, which covers the Agents Window of the editor, names `~/.cursor/permissions.json` (per-user) and `<workspace>/.cursor/permissions.json` (per-repo); Cursor CLI 2026.12.04-3564be9 reads only `permissions.json` in its config directory (`CURSOR_CONFIG_DIR`, else `$XDG_CONFIG_HOME/cursor`, else `~/.cursor`).
**Detection**: In `.cursor/permissions.json` (JSONC, per-user or per-repo): an unparseable file, a non-object root, an unknown top-level key (with a near-miss suggestion), a non-array allowlist, a non-string entry, and an `mcpAllowlist` entry without `:` (warnings); a key that is `mcpAllowlist`, `terminalAllowlist`, `autoRun` or `autoReview` only when letter case is ignored (warning: the CLI matches these four keys without regard to case in its config directory only, while the editor's settings loader and the per-repository reader need the exact names; the entries are still checked). `autoReview` (the CLI and the editor read `autoReview ?? autoRun`) and `approvalMode` (read by the editor's settings loader) are accepted although the reference does not list them
**Fix**: Manual
**Source**: cursor.com/docs/reference/permissions ("File location", "Top-level fields", "MCP allowlist format", "Precedence"; re-read 2026-12-05); binary probes 2026-12-05, read as text, not run: Cursor CLI 2026.12.04-3564be9, the build cursor.com/install distributes, `dist-package/4610.index.js` (`getPermissionsFilePath(){return(0,o.join)((0,a.WI)(),"permissions.json")}`, `function u(e,t){const s=t.toLowerCase();for(const[t,n]of Object.entries(e))if(t.toLowerCase()===s)return n}`, `h=l(u(n,"autoReview")??u(n,"autoRun"))`); Cursor 3.33.23 desktop, `out/vs/workbench/workbench.desktop.main.js` (`function Qvh(e){const t=e.autoReview??e.autoRun;` and `approvalMode:Xvh(e.approvalMode),autoRun:o1l(t)`, with `e.mcpAllowlist` and `e.terminalAllowlist` read by their exact names)

<a id="cur-028"></a>
### CUR-028 [LOW] Cursor Subagent Without Description
**Requirement**: A subagent SHOULD have a description: "**Invest in descriptions** — The `description` field determines when Agent delegates to your subagent." (`description` itself is optional.)
**Detection**: Info for `.cursor/agents/**/*.md` without a non-empty string `description`
**Fix**: Manual - say what the subagent does and when to use it
**Source**: cursor.com/docs/subagents ("Best practices", "Configuration fields")

<a id="cur-029"></a>
### CUR-029 [LOW] Cursor Subagent Prompt Too Long
**Requirement**: Subagent prompts SHOULD be concise: "**Overly long prompts** — A 2,000-word prompt doesn't make a subagent smarter. It makes it slower and harder to maintain."
**Detection**: Info when the body of a `.cursor/agents/**/*.md` file has more than 2,000 whitespace-separated words outside code fences
**Fix**: Manual
**Source**: cursor.com/docs/subagents ("Anti-patterns to avoid")

<a id="cur-030"></a>
### CUR-030 [HIGH] Invalid Cursor Plugin Manifest
**Requirement**: A Cursor plugin manifest MUST be valid JSON with the required fields. `.cursor-plugin/plugin.json` requires `name`: "Plugin identifier. Lowercase, kebab-case (alphanumerics, hyphens, and periods). Must start and end with an alphanumeric character."; `author` needs "`name` (required)". `.cursor-plugin/marketplace.json` requires `name`, `owner` (with `name`) and `plugins`, and each plugin entry a `name`.
**Detection**: Invalid JSON, a non-object root, a missing or non-string `name`, a name outside the format, an `author` or `owner` without `name`, and missing marketplace fields
**Fix**: Manual
**Source**: cursor.com/docs/reference/plugins ("Required fields", "Optional fields", "Marketplace manifest fields")

<a id="cur-031"></a>
### CUR-031 [MEDIUM] Literal Secret in environment.json Command
**Requirement**: Cloud agent credentials SHOULD stay out of the repository: "The Secrets tab remains the recommended approach for security and management."
**Detection**: `baseInstall`, `install`, `start` and `terminals[].command` strings in `.cursor/environment.json` that assign a literal to a credential-named variable (`API_TOKEN=...`), pass one to a credential flag (`--token ...`), or contain a known token prefix (`sk-`, `ghp_`, `github_pat_`, `xox?-`, `AKIA`, `glpat-`); variable references and placeholders are skipped (shared plaintext-secret heuristic)
**Fix**: Manual - store the value in the Secrets tab
**Source**: cursor.com/docs/cloud-agent/setup ("Monorepos with multiple .env files")

<a id="cur-032"></a>
### CUR-032 [LOW] MCP Permission Hook Fails Open
**Requirement**: Security-critical MCP hooks SHOULD fail closed: "Crashes, timeouts, and non-zero exit codes other than `2` fail open by default ... Set `failClosed: true` on the hook definition to block on those failures too. This is recommended for security-critical `beforeMCPExecution` hooks."
**Detection**: Info for a project `beforeMCPExecution` command hook without `failClosed: true`
**Fix**: Manual - set `failClosed: true` if the hook enforces a policy
**Source**: cursor.com/docs/hooks ("beforeShellExecution / beforeMCPExecution")

<a id="cur-033"></a>
### CUR-033 [LOW] Hook Not Run by Cloud Agents
**Requirement**: Hooks meant for cloud agents SHOULD use what they run: "Cloud agents run **command-based hooks** only." and "Hooks not available in cloud agents": `sessionStart`, `sessionEnd`, `beforeMCPExecution`, `afterMCPExecution`, `beforeTabFileRead`, `afterTabFileEdit`, `workspaceOpen`.
**Detection**: Info for those events and for `type: "prompt"` entries in a project `.cursor/hooks.json`, only when the project has `.cursor/environment.json` (a sign it uses cloud agents)
**Fix**: Manual
**Source**: cursor.com/docs/hooks ("Cloud agent support")

<a id="cur-034"></a>
### CUR-034 [LOW] .cursorignore Negation Cannot Re-include
**Requirement**: Negations SHOULD NOT target files in a nested directory of a `dir/*` exclusion: "When using negation patterns (prefixed with `!`), you cannot re-include a file if a parent directory is excluded via \*." The workaround is to "Explicitly exclude nested directories".
**Detection**: Info for `!dir/sub/.../file` after `dir/*` without a `dir/sub/*` line
**Fix**: Manual - add the nested exclusion before the negation
**Source**: cursor.com/docs/reference/ignore-file ("Negation pattern limitations")

<a id="cur-035"></a>
### CUR-035 [LOW] Too Many Cursor Subagents
**Requirement**: A project SHOULD keep a small set of focused subagents: "Having 50+ subagents with vague instructions like "helps with coding" is ineffective." and "Start with 2-3 focused subagents."
**Detection**: Info, once per project on the first file in path order, when `.cursor/agents/` holds 50 or more `.md` files (the vendor's figure)
**Fix**: Manual - merge or remove overlapping subagents
**Source**: cursor.com/docs/subagents ("Anti-patterns to avoid")

<a id="cur-036"></a>
### CUR-036 [LOW] Long Code Block in a Cursor Rule
**Requirement**: Rules SHOULD reference code rather than copy it: "Reference files instead of copying their contents. This keeps rules short and prevents them from becoming stale as code changes." and "**Duplicating what's already in your codebase**: Point to canonical examples instead of copying code."
**Detection**: Info for a fenced code block of more than 40 lines in a `.cursor/rules/**/*.mdc` body. The 40-line threshold is an agnix heuristic; Cursor's own example rule has a 20-line block.
**Fix**: Manual - reference the example file
**Source**: cursor.com/docs/rules ("Best practices", "What to avoid in rules")

<a id="cur-037"></a>
### CUR-037 [LOW] Long-running Process in environment.json install
**Requirement**: `baseInstall` and `install` SHOULD finish: "Keep long-running processes out of `install`. Put Docker, databases, tunnels, and dev servers in startup commands." and `baseInstall` "Must terminate."
**Detection**: Info when `baseInstall` or `install` runs a dev server or watcher (`npm run dev`, `pnpm dev`, `next dev`, `python -m http.server`), `tail -f`, `sleep infinity`, `docker compose up` without `-d`, or ends with a background `&` (agnix heuristic patterns)
**Fix**: Manual - move the process to `start` or `terminals`
**Source**: cursor.com/docs/cloud-agent/setup ("How to decide what to put in your install script")

<a id="cur-039"></a>
### CUR-039 [HIGH] Invalid Cursor CLI Config
**Requirement**: Cursor CLI config files MUST be valid: "Pure JSON format (no comments)" and "Corrupted files are backed up as `.bad` and recreated"; `permissions.allow` and `permissions.deny` are string arrays of `Shell(commandBase)`, `Read(pathOrGlob)`, `Write(pathOrGlob)`, `WebFetch(domainOrPattern)` and `Mcp(server:tool)` tokens. A project `.cursor/cli.json` that sets `permissions` MUST hold both lists: the configuration reference has `permissions.allow` and `permissions.deny` in its "Required fields" table, and Cursor CLI 2026.12.04-3564be9 checks the project file against a schema in which only `permissions` itself is optional, so a missing list ends in `Invalid project config at <path>: schema validation failed` and exit code 1. In `cli-config.json` a missing list is not an error: the CLI merges the file over its defaults (`permissions:{allow:["Shell(ls)"],deny:[]}`) and checks the result.
**Detection**: In `.cursor/cli.json` and `cli-config.json` (the CLI reads it from its config directory: `CURSOR_CONFIG_DIR`, else `$XDG_CONFIG_HOME/cursor`, else `~/.cursor`; agnix detects it inside a `.cursor` directory): invalid JSON, comments or trailing commas, a non-object root, a non-object `permissions`, non-array lists and non-string entries (errors); an entry that is not one of the five token forms (warning, with a near-miss suggestion). In `.cursor/cli.json` only: a `permissions` object without `allow` or without `deny` (error, one finding per missing list, on the `permissions` key)
**Fix**: Manual
**Source**: web.archive.org/web/20261008031741/https://cursor.com/docs/cli/reference/configuration ("Notes"), web.archive.org/web/20261020102504/https://cursor.com/docs/cli/reference/permissions (archived captures, cited for the quoted text: the documentation pages moved, and on 2026-12-05 the live URLs redirect to Grok Build pages that do not describe `cli.json` or `cli-config.json`); binary probe 2026-12-05: Cursor CLI 2026.12.04-3564be9, the build cursor.com/install distributes, still reads both files (`dist-package/index.js`: `(0,o.join)(t,".cursor","cli.json")` and `function m(){return(0,i.join)(a(),"cli-config.json")}`, where `a()` returns `process.env.CURSOR_CONFIG_DIR`, else `(0,i.join)(e,"cursor")` for `process.env.XDG_CONFIG_HOME`, else `(0,i.join)((0,s.homedir)(),".cursor")`); both files are parsed with `JSON.parse`. The same build, read again on 2026-12-06 (same digest), for the two lists: the project file is checked with `a=l.r0.partial().safeParse(e)`, where `r0` is `J=i.rej(E.shape)`, `E=i.Ikc({permissions:c})` and `c=i.Ikc({allow:i.YOg(i.YjP()),deny:i.YOg(i.YjP())})` (`Ikc` is the zod object, `YOg` the array and `YjP` the string; `partial()` makes the keys of the outer object optional, not those of `c`), and a failure reaches `r.onError(1,t)` with `onError:(t,e)=>{(0,J.p2)(e),process.exit(t)}`; the global file goes through `n=l.Kr.safeParse(r.config);if(n.success)return{config:n.data,repaired:r.repaired};const s=g(d,r.config),o=l.Kr.strip().safeParse(s)`, where `g` merges the file over the defaults `d`

<a id="cur-040"></a>
### CUR-040 [MEDIUM] Cursor Plugin Submission Checklist
**Requirement**: Cursor plugins SHOULD meet the submission checklist: "All paths in manifest are relative and valid (no `..`, no absolute paths)", "Cursor Plugins using variables declare every `${VAR}` from `mcp.json` in the manifest schema", and "Cursor multi-plugin repositories have `.cursor-plugin/marketplace.json` at the repo root with unique plugin names".
**Detection**: Manifest paths (`rules`, `agents`, `skills`, `commands`, `hooks`, `mcpServers`, `logo`, and marketplace `source`) that are absolute or contain `..` (URLs allowed for `logo`); `${VAR}` placeholders in the plugin's `mcp.json` (root `mcp.json`, the `mcpServers` path, or inline servers) not declared under `variables.properties` (`${env:...}`, `${CURSOR_PLUGIN_ROOT}` and the other built-in variables excepted); duplicate plugin names in a marketplace
**Fix**: Manual
**Source**: cursor.com/docs/reference/plugins ("Submission checklist", "Variables")

---

## CLINE RULES

<a id="cln-001"></a>
### CLN-001 [HIGH] Empty Cline Rules File
**Requirement**: `.clinerules` file and Markdown rules in `.clinerules/` or `.cline/rules/` MUST have content after any frontmatter. The Cline SDK loader throws "Missing instructions body in rule file.", and the VS Code extension skips a file whose trimmed content is empty.
**Detection**: Parse file, strip optional YAML frontmatter, check remaining body is non-whitespace. Files whose frontmatter Cline cannot parse get CLN-010 instead.
**Fix**: No auto-fix (content must be authored by user)
**Source**: docs.cline.bot/customization/cline-rules ("Where Rules Live"); vendor code sdk/packages/core/src/extensions/config/user-instruction-config-loader.ts (`parseRuleConfigFromMarkdown`), apps/vscode/src/core/context/instructions/user-instructions/rule-helpers.ts

<a id="cln-002"></a>
### CLN-002 [HIGH] Invalid Paths Glob in Cline Rules
**Requirement**: `paths` field in `.clinerules/*.{md,txt}` and `.cline/rules/*.md` frontmatter MUST contain valid glob patterns: "Currently, `paths` is the supported conditional. It takes an array of glob patterns".
**Detection**: Parse YAML frontmatter, extract `paths` field, validate each glob pattern
**Fix**: No auto-fix (glob patterns must be manually corrected)
**Source**: docs.cline.bot/customization/cline-rules ("Conditional Rules")

<a id="cln-003"></a>
### CLN-003 [MEDIUM] Unknown Frontmatter Key in Cline Rules
**Requirement**: Frontmatter in `.clinerules/*.{md,txt}` and `.cline/rules/*.md` SHOULD only use keys Cline reads: `paths` ("Currently, `paths` is the supported conditional"), and `name`, `disabled` and `enabled`, which the SDK loader reads. Other keys have no effect ("Unknown conditional keys are ignored for forward compatibility."). `disabled` and `enabled` must be booleans and `name` a string: the SDK loader throws "Frontmatter field '${fieldName}' must be a boolean." (or "must be a string.") and drops the file.
**Detection**: Parse YAML frontmatter; report keys outside `paths`, `name`, `disabled`, `enabled`, and those three with the wrong type, at the key line
**Fix**: [AUTO-FIX unsafe] Remove an unknown frontmatter key; offered only when the edited frontmatter re-parses to the same mapping without the key. No fix for wrong types.
**Source**: docs.cline.bot/customization/cline-rules ("Conditional Rules"); vendor code apps/vscode/src/core/context/instructions/user-instructions/rule-conditionals.ts, sdk/packages/core/src/extensions/config/user-instruction-config-loader.ts (`parseRuleConfigFromMarkdown`)

<a id="cln-004"></a>
### CLN-004 [HIGH] Scalar Paths in Cline Rules
**Requirement**: `paths` field in `.clinerules/*.{md,txt}` and `.cline/rules/*.md` frontmatter MUST be a YAML array, not a scalar string. Cline then drops the condition ("// Invalid type -> ignore conditional (fail-open)"), so the rule loads for every request.
**Detection**: Parse YAML frontmatter, check if `paths` is a scalar string
**Fix**: [AUTO-FIX safe] Convert scalar paths to a one-item array; offered only when the edited frontmatter re-parses to the same mapping with `paths` as that array
**Source**: docs.cline.bot/customization/cline-rules ("Conditional Rules"); vendor code apps/vscode/src/core/context/instructions/user-instructions/rule-conditionals.ts (`evaluatePathsConditional`)

<a id="cln-005"></a>
### CLN-005 [HIGH] Empty Workflow File
**Requirement**: Workflow files MUST have steps: the SDK loader throws "Missing instructions body in workflow file." Project workflows live in `.cline/workflows/` ("# Project workflows"), and "Cline also reads the older `.clinerules/` layout (rules, plus its `workflows/`, `skills/` and `hooks/` folders)".
**Detection**: `.cline/workflows/*.md` and `.clinerules/workflows/*.md` that are empty or have no content after the frontmatter
**Fix**: Manual - add workflow content
**Source**: docs.cline.bot/getting-started/config ("Configuration Directory Layout"); vendor code sdk/packages/core/src/extensions/config/user-instruction-config-loader.ts (`parseWorkflowConfigFromMarkdown`)

<a id="cln-006"></a>
### CLN-006 [MEDIUM] Unknown Frontmatter Key in Cline Workflow
**Requirement**: Workflow frontmatter SHOULD only use keys Cline reads: the SDK loader reads `name`, `disabled` and `enabled` (booleans; "Frontmatter field '${fieldName}' must be a boolean."). Other keys have no effect. Frontmatter itself is allowed.
**Detection**: Parse the frontmatter of `.cline/workflows/*.md` and `.clinerules/workflows/*.md`; report keys outside `name`, `disabled`, `enabled`, and those three with the wrong type, at the key line
**Fix**: Manual - remove the key
**Source**: docs.cline.bot/getting-started/config ("Configuration Directory Layout"); vendor code sdk/packages/core/src/extensions/config/user-instruction-config-loader.ts (`parseWorkflowConfigFromMarkdown`)

<a id="cln-009"></a>
### CLN-009 [MEDIUM] Unknown Hook Event Name
**Requirement**: Hook files SHOULD be named after a file hook event: TaskStart, TaskResume, UserPromptSubmit, PreToolUse, PostToolUse, TaskComplete, TaskError, TaskCancel, SessionShutdown ("File Hooks vs Runtime Hooks"). PreCompact is listed as "not wired for file hooks today", so a PreCompact file hook never runs. The VS Code extension reads `.clinerules/hooks/`; "The CLI discovers hooks from `.cline/hooks/` in the workspace".
**Detection**: Files directly in `.clinerules/hooks/` or `.cline/hooks/` whose name without extension is not one of the events; PreCompact gets a "not wired" message. Markdown and text notes and files starting with `_` or `.` are skipped.
**Fix**: Manual - rename file
**Source**: github.com/cline/cline sdk/examples/hooks/README.md ("File Hooks vs Runtime Hooks"), docs.cline.bot/customization/clineignore ("Enforcing .clineignore with a Hook")

<a id="cln-010"></a>
### CLN-010 [HIGH] Unparseable Cline Rule Frontmatter
**Requirement**: Rule and workflow frontmatter MUST be valid YAML: "**Invalid YAML**: If frontmatter can't be parsed, Cline fails open. The rule activates with raw content visible to help debugging." The SDK loader throws "Failed to parse YAML frontmatter" and skips the file.
**Detection**: Rules (`.clinerules/*.{md,txt}`, `.cline/rules/*.md`) and workflows whose frontmatter is not valid YAML or has no closing `---`. Reported at the line of an unquoted glob that starts with `*` (a YAML alias, for example `- *.md`) with a hint to quote it, otherwise at the parser's line.
**Fix**: Manual - fix the YAML (quote glob patterns)
**Source**: docs.cline.bot/customization/cline-rules ("Behavior Details"); vendor code sdk/packages/core/src/extensions/config/user-instruction-config-loader.ts, apps/vscode/src/core/context/instructions/user-instructions/rule-helpers.ts

<a id="cln-011"></a>
### CLN-011 [HIGH] Invalid paths Entries in Cline Rules
**Requirement**: `paths` MUST be an array of non-empty strings. Cline checks `isNonEmptyStringArray` and otherwise ignores the condition ("// Invalid type -> ignore conditional (fail-open)"), so the rule loads for every request. `paths: []` is valid: "`paths: []` means the rule never activates."
**Detection**: `paths` arrays with an empty string or a non-string item, and `paths` values that are neither a string (CLN-004) nor an array (number, boolean, mapping, or empty), at the `paths` line
**Fix**: Manual
**Source**: vendor code apps/vscode/src/core/context/instructions/user-instructions/rule-conditionals.ts (`isNonEmptyStringArray`, `evaluatePathsConditional`); docs.cline.bot/customization/cline-rules ("Behavior Details")

<a id="cln-012"></a>
### CLN-012 [MEDIUM] Cline Hook Not Runnable in the VS Code Extension
**Requirement**: Hooks for the VS Code extension SHOULD follow its naming and format: "Hooks in the extension live in `.clinerules/hooks/` (workspace) or `~/Documents/Cline/Hooks/` (global), must be named exactly after their event with no file extension, and need a shebang and the executable bit". The CLI reads `.cline/hooks/` and accepts extensions (`.cline/hooks/PreToolUse.sh`).
**Detection**: In `.clinerules/hooks/`: a file named `<Event>.<ext>` for a valid event, and a hook whose first line is not a `#!` shebang. `.cline/hooks/` is not checked. The executable bit is not checked.
**Fix**: Manual - rename the file to the event name, add a shebang
**Source**: docs.cline.bot/customization/clineignore ("Install in the VS Code extension", "Install in the CLI"), github.com/cline/cline sdk/examples/hooks/README.md

<a id="cln-013"></a>
### CLN-013 [LOW] Deprecated .clineignore
**Requirement**: Projects SHOULD move off `.clineignore`: "| .clineignore | VS Code extension | Deprecating soon | Block Ignored File Access plugin |" and "To avoid creating a false sense of security, we are removing `.clineignore` as a supported feature." The file "was never designed to prevent access to those files".
**Detection**: A `.clineignore` file, as a LOW note. Not reported when `.clinerules/hooks/` or `.cline/hooks/` next to it has a PreToolUse hook (the documented guard hook reads `.clineignore`).
**Fix**: Manual - enforce the patterns with the PreToolUse guard hook or the Block Ignored File Access plugin
**Source**: docs.cline.bot/resources/deprecations ("`.clineignore`"), docs.cline.bot/customization/clineignore ("Enforcing .clineignore with a Hook")

<a id="cln-014"></a>
### CLN-014 [MEDIUM] Literal Secret in Cline Rule or Workflow
**Requirement**: Rules and workflows SHOULD NOT hold credentials: "Commit `.cline/` files you want to share with your team. Keep secrets out of the repo."
**Detection**: Heuristic: the first `api_key`, `token`, `password` or `*secret` assignment with a literal value (placeholders, variable references and code identifiers excluded), or a known provider token prefix (`sk-`, `ghp_`, `github_pat_`, `xox?-`, `AKIA`, `glpat-`), in Cline rules and workflows. One finding per file. Skills are left to the cross-tool skill secret rule.
**Fix**: Manual - move the value to an environment variable
**Source**: docs.cline.bot/getting-started/config ("What Goes Where?")

<a id="cln-015"></a>
### CLN-015 [MEDIUM] Cline paths Pattern Never Matches
**Requirement**: `paths` patterns SHOULD be relative to the workspace root: "Candidate paths are expected to be workspace-root-relative POSIX paths." A pattern with a leading `/` or `\`, a drive letter or a `..` segment never matches, and the docs examples are all relative.
**Detection**: `paths` entries that start with `/`, `\` or a drive letter, or contain a `..` segment. `./` prefixes are not reported.
**Fix**: Manual
**Source**: vendor code apps/vscode/src/core/context/instructions/user-instructions/rule-conditionals.ts (header comment); docs.cline.bot/customization/cline-rules ("Conditional Rules")

<a id="cln-016"></a>
### CLN-016 [MEDIUM] Remote MCP Server Without type in Cline Settings
**Requirement**: Remote servers in `cline_mcp_settings.json` SHOULD set `type`: "The `type` field selects the transport. Omitting it defaults to the legacy `sse` transport for backward compatibility, so set `"type": "streamableHttp"` explicitly for the recommended transport."
**Detection**: A server under `mcpServers` with `url` and no `type`, at the server key. The file usually lives in `~/.cline/data/settings/`, so repository runs rarely see it.
**Fix**: Manual - set `"type": "streamableHttp"` (or `"sse"` for SSE-only servers)
**Source**: docs.cline.bot/mcp/mcp-overview ("Remote server (Streamable HTTP)")

<a id="cl-sk-004"></a>
### CL-SK-004 [MEDIUM] Cline Skill Without Instructions
**Requirement**: A Cline skill MUST have instructions after its frontmatter: the SDK loader throws "Missing instructions body in skill file."
**Detection**: SKILL.md in `.cline/skills/` or `.clinerules/skills/` (and `.claude/skills/` or `.agents/skills/` when the run targets Cline) that is empty or has only frontmatter
**Fix**: Manual - add the skill instructions
**Source**: docs.cline.bot/customization/skills ("Where Skills Live"); vendor code sdk/packages/core/src/extensions/config/user-instruction-config-loader.ts (`parseSkillConfigFromMarkdown`)

---

## OPENCODE RULES

OpenCode 1 (`opencode-ai`) and OpenCode 2 (`@opencode/cli`, released 2026-09-11) read the same files. Each OpenCode file is checked against the release lines it targets: `[tool_versions] opencode` pins one line (1.x or 2.x); unpinned, a file that uses native OpenCode 2 fields (`agents`, `permissions`, `policies`, `mcp.servers`, ...) targets OpenCode 2, and any other file targets both. Checks that hold for one line only run when that is the only line targeted, so documented OpenCode 1 configuration gets no OpenCode 2 finding.

<a id="oc-001"></a>
### OC-001 [HIGH] Invalid Share Mode
**Requirement**: The `share` field MUST be `"manual"`, `"auto"` or `"disabled"` (schema `share` enum: "Control whether sessions may be shared manually, automatically, or not at all")
**Detection**: Parse JSON/JSONC, validate `share` at the value
**Fix**: Auto-fix (unsafe) - replace with the closest valid mode
**Source**: opencode.ai/config.json

<a id="oc-002"></a>
### OC-002 [HIGH] Invalid Instruction Path
**Requirement**: Entries of `instructions` MUST resolve: OpenCode loads "files, glob patterns, or HTTP(S) URLs" and skips missing files. "Relative path or glob | Searched in each directory from the workspace up to the project root"; "~/ path | Resolved from your home directory"; "Absolute path | Used as written".
**Detection**: Error for a non-array or non-string entry, an invalid glob, or a relative path that exists neither next to a project config nor (for `.opencode/opencode.json`) at the project root. `~/` and absolute entries are not checked (machine-specific; they were errors before), nor are entries of the global or system config, whose relative paths resolve per project.
**Fix**: Fix or remove the entry
**Source**: opencode.ai/docs/rules, opencode.ai/v2/docs/instructions

<a id="oc-003"></a>
### OC-003 [HIGH] opencode.json Parse Error
**Requirement**: opencode.json(c) MUST parse: "OpenCode supports JSON and JSONC. Use JSONC when you want comments or trailing commas." (the V1 docs' own first example has trailing commas; the schema sets `allowComments` and `allowTrailingCommas`). The root MUST be an object.
**Detection**: Parse as JSONC (comments and trailing commas allowed, formerly an error), report the syntax error position or a non-object root
**Fix**: Fix the syntax
**Source**: opencode.ai/v2/docs/config, opencode.ai/docs/config

<a id="oc-004"></a>
### OC-004 [MEDIUM] Unknown Config Key
**Requirement**: Top-level keys SHOULD be keys of https://opencode.ai/config.json (top-level `additionalProperties: false`), which lists the native OpenCode 2 keys and the OpenCode 1 keys it still reads ("supported V1 and native V2 fields may coexist at the top level").
**Detection**: Warning at each key outside the schema (plus the OpenCode 1 TUI keys `theme`, `keybinds`, `tui`, which OC-DEP-005 reports), with a closest-key hint. When `[tool_versions] opencode` pins 1.x, native OpenCode 2 keys (`agents`, `permissions`, `policies`, `commands`, `identities`, `providers`, `plugins`, `snapshots`, `update`, `media`, `websearch`, `worktree`, `warming`, `timezone`, `automations`) are reported as keys OpenCode 1 does not read. An unpinned file using these native keys is checked as OpenCode 2. `automations` requires a boolean from 2.4.0 and `identities` requires an object from [2.5.1](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/schema/src/config.ts). Earlier pins report the key as unavailable. Unpinned files get both type checks.
**Fix**: No auto-fix
**Source**: opencode.ai/config.json, opencode.ai/v2/docs/migrate-v1, github.com/anomalyco/opencode/releases/tag/v2.4.0

<a id="oc-006"></a>
### OC-006 [LOW] Remote URL in Instructions
**Requirement**: Remote instructions are fetched at load: "Remote instructions are fetched with a 5 second timeout." (V1) / "Fetched when config loads, with a five-second timeout" (V2). That a remote entry can slow or skip loading is agnix inference.
**Detection**: Info at each `http://` or `https://` entry of `instructions`
**Fix**: No auto-fix
**Source**: opencode.ai/docs/rules, opencode.ai/v2/docs/instructions

<a id="oc-007"></a>
### OC-007 [MEDIUM] Invalid Agent Definition
**Requirement**: Agents SHOULD have a description. OpenCode 1: "Use the `description` option to provide a brief description of what the agent does and when to use it." ... "This is a **required** config option." (its own `build`/`plan` overrides omit it). OpenCode 2: "description explains the agent's purpose. Add it to subagents because OpenCode shows it to the model choosing which agent to launch".
**Detection**: Warning for an `agent.<id>` entry without `description` when the file targets OpenCode 1 (custom agents with no mode or mode `subagent`/`all`), and for an `agents.<id>` (or OpenCode 2 targeted) entry with mode `subagent` or `all`. Built-in agents (build, plan, general, explore, scout, compaction, title, summary) and disabled agents are skipped. Error when `agent`/`agents` is not an object.
**Fix**: Add a description
**Source**: opencode.ai/docs/agents, opencode.ai/v2/docs/agents

<a id="oc-008"></a>
### OC-008 [HIGH] Invalid Permission Config
**Requirement**: Permission values MUST be `"allow"`, `"ask"` or `"deny"`: OpenCode 1 `permission` is a shorthand action or an object of patterns to actions (top level and per agent); OpenCode 2 `permissions` is an ordered array where "Each rule requires three string fields" `action`, `resource`, `effect` (`Permission.Rule`, `additionalProperties: false`).
**Detection**: Error at each invalid value or rule (top level, agent entries, Markdown agent frontmatter).
**Fix**: [AUTO-FIX, unsafe] Replace an invalid action with the closest valid one
**Source**: opencode.ai/docs/permissions, opencode.ai/v2/docs/permissions

<a id="oc-009"></a>
### OC-009 [MEDIUM] Invalid Variable Substitution
**Requirement**: Substitutions MUST use `{env:VARIABLE_NAME}` or `{file:path/to/file}`: "You can use variable substitution in your config files to reference environment variables and file contents."
**Detection**: Warning at each string with a `{word:...}` pattern that has another prefix or an empty value
**Fix**: No auto-fix
**Source**: opencode.ai/docs/config, opencode.ai/v2/docs/config

<a id="oc-cfg-001"></a>
### OC-CFG-001 [HIGH] Invalid Model Format
**Requirement**: Model references MUST be `provider/model`: "model uses provider/model with an optional #variant" (OpenCode 2; schema pattern `^[^/#]+\/[^#]+(?:#[^#]+)?$`), and "JSON configuration also accepts the expanded form" `{ providerID, model, variant }`.
**Detection**: Error for `model`, `small_model`, agent and command `model` values that are not `provider/model[#variant]`, an `{env:}`/`{file:}` reference, or the expanded object (the object form was an error before)
**Fix**: No auto-fix
**Source**: opencode.ai/config.json, opencode.ai/v2/docs/agents

<a id="oc-cfg-002"></a>
### OC-CFG-002 [HIGH] Invalid autoupdate or update Value
**Requirement**: `autoupdate` (OpenCode 1) MUST be a boolean or `"notify"`; `update` (OpenCode 2) MUST be `"disable"`, `"notify"` or `"auto"`
**Detection**: Error at an invalid value
**Fix**: No auto-fix
**Source**: opencode.ai/config.json, opencode.ai/v2/docs/config

<a id="oc-cfg-004"></a>
### OC-CFG-004 [MEDIUM] Invalid Default Agent
**Requirement**: `default_agent` SHOULD name an existing primary agent: "If the specified agent doesn't exist or is a subagent, OpenCode will fall back to `\"build\"` with a warning."
**Detection**: Check built-ins, the `agent`, `agents` and `mode` maps, and Markdown agents in the project and global config directories. OpenCode 1 and OpenCode 2.4.3 or later use a string `name` from Markdown frontmatter in place of the path-derived ID. Earlier OpenCode 2 pins use the path. Warn when the ID is missing from all sources.
**Fix**: No auto-fix
**Source**: opencode.ai/docs/config

<a id="oc-cfg-005"></a>
### OC-CFG-005 [MEDIUM] Hardcoded Secret in Config
**Requirement**: Secrets SHOULD stay out of the config file: "Use configuration for other options. Store secrets in environment variables rather than in the file" (OpenCode 2 MCP servers); the config docs show `"apiKey": "{env:ANTHROPIC_API_KEY}"` and `"apiKey": "{file:~/.secrets/openai-key}"`.
**Detection**: Warning (formerly an error) for a literal provider `apiKey` (`provider.<id>.options`, `providers.<id>.settings`), credential headers of providers and MCP servers, credential-named MCP `environment` variables, and OAuth `clientSecret`/`client_secret`. `{env:...}` and `{file:...}` (formerly reported), shell variables, all-caps placeholders such as `Bearer MY_API_KEY` and short dummy keys (`"ollama"`) are not reported; a value is literal when it has a known token prefix or 16 or more characters (agnix heuristic). MCP-018 and MCP-028 run on the MCP servers of OpenCode configs; the MCP `environment`, header and OAuth secrets they report are not reported again here.
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/mcp-servers, opencode.ai/docs/config

<a id="oc-cfg-006"></a>
### OC-CFG-006 [HIGH] Invalid MCP Server Structure
**Requirement**: MCP servers MUST be objects with `"type": "local"` or `"remote"`. OpenCode 1 lists servers under `mcp`; OpenCode 2 under `mcp.servers` ("V2 does not place server names directly under mcp"), with defaults in `mcp.timeout`. An OpenCode 1 entry with only `enabled` toggles a server from remote organization config.
**Detection**: Error for a non-object `mcp`, a non-object server, or a server without a valid `type`. `mcp.servers` and `mcp.timeout` are containers, not servers (they were reported as a server named `servers`), and enabled-only OpenCode 1 entries are valid.
**Fix**: No auto-fix
**Source**: opencode.ai/docs/mcp-servers, opencode.ai/v2/docs/mcp-servers

<a id="oc-cfg-007"></a>
### OC-CFG-007 [HIGH] Invalid MCP Server Command, URL, cwd, or Environment
**Requirement**: Local servers MUST have `command` ("Executable followed by its arguments", required); remote servers MUST have an absolute `url` ("requires an absolute URL"); `environment` holds strings; `cwd` is a path; OpenCode 2 `protocol` is `legacy`, `auto` or `2026-07-28`. `env` is not a field.
**Detection**: Error at the offending field
**Fix**: No auto-fix
**Source**: opencode.ai/docs/mcp-servers, opencode.ai/v2/docs/mcp-servers

<a id="oc-cfg-008"></a>
### OC-CFG-008 [HIGH] Invalid Log Level
**Requirement**: `logLevel` MUST be one of the schema enum `DEBUG`, `INFO`, `WARN`, `ERROR` (case-sensitive; lowercase and `trace`/`fatal` were accepted before). OpenCode 2 ignores the field ("logLevel: use OPENCODE_LOG_LEVEL when starting OpenCode"), so the check runs only for files that target OpenCode 1.
**Detection**: Error at the value when the file targets OpenCode 1 (OC-DEP-009 covers OpenCode 2)
**Fix**: Auto-fix (unsafe) - replace with the matching level
**Source**: opencode.ai/config.json

<a id="oc-cfg-009"></a>
### OC-CFG-009 [HIGH] Invalid Compaction Token Budget
**Requirement**: `compaction.reserved` (OpenCode 1), `compaction.keep.tokens` and `compaction.buffer` (OpenCode 2) MUST be non-negative integers. Since OpenCode 2 v2.2.5, `compaction.buffer` also accepts a percentage of the model's context window as a string, such as `"20%"` or `"12.5%"`, from 1% up to but not including 100% (tagged schema pattern `^([1-9]\d?(\.\d+)?)%$`); OpenCode 1 keeps the token-count-only contract, so the string form is accepted only when the file targets OpenCode 2
**Detection**: Error at the value
**Fix**: No auto-fix
**Source**: opencode.ai/config.json, github.com/anomalyco/opencode/releases/tag/v2.2.5

<a id="oc-cfg-010"></a>
### OC-CFG-010 [HIGH] Invalid Skills URL
**Requirement**: `skills.urls` (OpenCode 1 object form) MUST hold http(s) URLs. The OpenCode 2 array form mixes paths and URLs ("Add more local directories or HTTP catalogs with the skills array") and is not checked.
**Detection**: Error at each non-URL or non-string entry
**Fix**: No auto-fix
**Source**: opencode.ai/config.json

<a id="oc-cfg-011"></a>
### OC-CFG-011 [HIGH] Invalid MCP Timeout
**Requirement**: OpenCode 1: "`timeout` | Number | Timeout in ms for fetching tools from the MCP server" (positive integer). OpenCode 2: "Timeouts are positive integer milliseconds. Set defaults under mcp.timeout; a server's timeout object overrides matching defaults" with `startup`, `catalog`, `execution`.
**Detection**: Error at a non-positive OpenCode 1 timeout, and at unknown keys or non-positive values of OpenCode 2 timeout objects
**Fix**: No auto-fix
**Source**: opencode.ai/docs/mcp-servers, opencode.ai/v2/docs/mcp-servers

<a id="oc-cfg-012"></a>
### OC-CFG-012 [HIGH] Invalid MCP OAuth Config
**Requirement**: `oauth` MUST be an object or `false`. No member is required: "OAuth client ID. If not provided, dynamic client registration will be attempted", and `"oauth": {}` is a documented example. Members: `clientId`, `clientSecret`, `scope`, `callbackPort`, `redirectUri` (OpenCode 1, `additionalProperties: false`); `client_id`, `client_secret`, `scope`, `callback_port`, `redirect_uri`, `auth_server_metadata_url` under `mcp.servers` ("use V2's snake_case OAuth fields"). The rule formerly required `client_id` and `authorization_url`, which no OpenCode page mentions.
**Detection**: Error for `oauth: true` or another non-object, an unknown member (with a closest-name hint), a non-string member, or a callback port outside 1-65535. From OpenCode 2.4.3, flat `mcp.<name>` entries also accept `client_id`, `client_secret`, `callback_port` and `redirect_uri`. The camelCase spelling takes precedence when both occur. OpenCode 1 members under `mcp.servers` are OC-CFG-021.
**Fix**: No auto-fix
**Source**: opencode.ai/docs/mcp-servers, opencode.ai/v2/docs/mcp-servers

<a id="oc-cfg-013"></a>
### OC-CFG-013 [HIGH] Invalid Server Config
**Requirement**: `server` options MUST have the documented types (`port` positive integer, `hostname` string, `mdns` boolean, `mdnsDomain` string, `cors` array). OpenCode 2 ignores `server` ("use the V2 service and explicit server options"), so the check runs only for files that target OpenCode 1.
**Detection**: Warning at each mistyped option when the file targets OpenCode 1
**Fix**: No auto-fix
**Source**: opencode.ai/docs/config

<a id="oc-cfg-014"></a>
### OC-CFG-014 [MEDIUM] Invalid subagent_depth Value
**Requirement**: `subagent_depth` (OpenCode 1) and `experimental.subagent_depth` (OpenCode 2) MUST be non-negative integers: "The default is `1` ... or `0` to prevent all subagent launches." OpenCode 2 ignores the top-level key ("Top-level subagent_depth: use experimental.subagent_depth instead").
**Detection**: Warning at an invalid value; the top-level key only when the file targets OpenCode 1
**Fix**: No auto-fix
**Source**: opencode.ai/docs/config

<a id="oc-cfg-015"></a>
### OC-CFG-015 [MEDIUM] Shell-Style Variable Not Expanded
**Requirement**: "Use {env:NAME} for environment substitution. Shell expressions such as $NAME are not expanded in JSON strings" - the literal text is sent.
**Detection**: Warning at strings with `$NAME` or `${NAME}` (all-caps names) in MCP `environment`, `headers`, `url` and `oauth`, and provider `options`/`settings`/`headers`. Command arrays are not checked (a shell may expand them).
**Fix**: No auto-fix (write `{env:NAME}`)
**Source**: opencode.ai/v2/docs/mcp-servers

<a id="oc-cfg-017"></a>
### OC-CFG-017 [MEDIUM] Mixed OpenCode 1 and 2 Fields in One Entry
**Requirement**: "Nested mixing is intentionally bounded. OpenCode recognizes mixed V1 and V2 members within mcp, compaction, and experimental, but it does not recursively infer formats inside individual agents, providers, commands, or models. Keep each of those nested entries entirely in one format." / "Do not use legacy top-level fields such as temperature, top_p, prompt, permission, tools, disable, or maxSteps in new V2 agent configuration."
**Detection**: Warning when one agent (JSON or Markdown), command, provider or model entry has members of both shapes (agent: `prompt`, `permission`, `tools`, `disable`, `maxSteps`, `variant`, `temperature`, `top_p`, `options` with `system`, `permissions`, `disabled`, `request`; command: `variant` with `subagent`; provider: `api`, `id`, `npm`, `whitelist`, `blacklist`, `options` with `canonical`, `package`, `compatibility`, `settings`, `headers`, `body`; model: `id`, `release_date`, `tool_call`, `modalities`, `options`, `status` with `modelID`, `capabilities`, `settings`, `releaseDate`, `disabled`)
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/migrate-v1

<a id="oc-cfg-018"></a>
### OC-CFG-018 [LOW] Reference Without Description
**Requirement**: "OpenCode includes references with descriptions in agent context. ... References without descriptions remain available through autocomplete and direct use, but are not advertised to agents."
**Detection**: Info at a `references` (or `reference`) entry that is a string shorthand or an object without a non-empty `description`
**Fix**: No auto-fix
**Source**: opencode.ai/docs/references, opencode.ai/v2/docs/references

<a id="oc-cfg-019"></a>
### OC-CFG-019 [LOW] Bare Reference Shorthand Read as Git Repository
**Requirement**: "A shorthand string is a local path only when it starts with ., /, or ~. Use ./docs, not docs; a bare docs value is interpreted as a Git repository."
**Detection**: Info at a string reference that does not start with `.`, `/` or `~` and contains no `/` or `:` (so it is not `owner/repo`, a host path or a Git URL)
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/references

<a id="oc-cfg-020"></a>
### OC-CFG-020 [LOW] Many Enabled MCP Servers
**Requirement**: "When you use an MCP server, it adds to the context. This can quickly add up if you have a lot of tools." / "MCP tools consume model context, so add only the servers you need." The threshold of 8 enabled servers is an agnix heuristic; OpenCode gives no number.
**Detection**: Info at `mcp` when more than 8 servers in one file are enabled (`enabled: false` / `disabled: true` servers are not counted)
**Fix**: No auto-fix
**Source**: opencode.ai/docs/mcp-servers, opencode.ai/v2/docs/mcp-servers

<a id="oc-cfg-021"></a>
### OC-CFG-021 [MEDIUM] OpenCode 1 Field in an mcp.servers Entry
**Requirement**: Entries under `mcp.servers` use the OpenCode 2 fields: "Use disabled, not an enabled field, to keep one configured without connecting it", timeouts are objects ("separates timeout purposes"), and "Remote OAuth fields use snake case: clientId becomes client_id, clientSecret becomes client_secret, callbackPort becomes callback_port, and redirectUri becomes redirect_uri." (`Mcp.*ConfigEncoded`, `additionalProperties: false`)
**Detection**: Warning at `enabled`, a numeric `timeout`, or a camelCase OAuth member of an `mcp.servers` entry
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/mcp-servers, opencode.ai/v2/docs/migrate-v1

<a id="oc-cfg-022"></a>
### OC-CFG-022 [MEDIUM] Global-Only Setting in Project Config
**Requirement**: "Control update checks from the global config. ... Project-level values are ignored." (`update`)
**Detection**: Warning at `update` in a config outside the global (`~/.config/opencode`) and system directories
**Fix**: No auto-fix (move it to the global config)
**Source**: opencode.ai/v2/docs/config

<a id="oc-cfg-023"></a>
### OC-CFG-023 [MEDIUM] MCP Server pool Flag Not a Boolean
**Requirement**: A `pool` value in an `mcp.servers` entry MUST be a boolean. OpenCode 2 v2.2.6 added opt-in MCP connection sharing through `pool: true`: "Share one connection to this server across every directory that configures it identically, instead of one per directory. Only connections that negotiate the 2026-07-28 revision are shared; an unset 'protocol' becomes 'auto', and 'legacy' never shares. Defaults to false." (`packages/schema/src/mcp.ts`, `Schema.Boolean` on both local and remote server configs)
**Detection**: Error at the non-boolean `pool` value of an `mcp.servers` entry (both `local` and `remote` types; the OpenCode 1 line stays silent)
**Fix**: No auto-fix (write `true`/`false`, or drop the field)
**Source**: github.com/anomalyco/opencode/releases/tag/v2.2.6, opencode.ai/v2/docs/mcp-servers

<a id="oc-ag-001"></a>
### OC-AG-001 [HIGH] Invalid Agent Mode Value
**Requirement**: Agent `mode` MUST be `primary`, `subagent` or `all` ("The `mode` option can be set to `primary`, `subagent`, or `all`.")
**Detection**: Error at the value in `agent`, `agents`, `mode` entries and Markdown agent frontmatter
**Fix**: No auto-fix
**Source**: opencode.ai/docs/agents, opencode.ai/v2/docs/agents

<a id="oc-ag-002"></a>
### OC-AG-002 [HIGH] Invalid Color Format
**Requirement**: Hex agent colors MUST be six-digit `#RRGGBB` (schema pattern `^#[0-9a-fA-F]{6}$`; "color sets the agent's UI color using a six-digit hex value"); native OpenCode 2 `agents` entries accept only hex.
**Detection**: Error for a `#` value that is not six hex digits (three-digit values were accepted before), and for a non-hex value in an `agents` entry. Theme names in OpenCode 1 entries are OC-AG-006.
**Fix**: No auto-fix
**Source**: opencode.ai/config.json, opencode.ai/v2/docs/agents

<a id="oc-ag-003"></a>
### OC-AG-003 [MEDIUM] Temperature Out of Range
**Requirement**: `temperature` (OpenCode 1) MUST be a number. OpenCode documents "Temperature values typically range from 0.0 to 1.0"; the 0-2 bound is an agnix heuristic (provider limits), so out-of-range values are warnings (formerly errors).
**Detection**: Warning for a non-number or a value outside 0-2 in OpenCode 1 agent entries and Markdown agents
**Fix**: No auto-fix
**Source**: opencode.ai/docs/agents

<a id="oc-ag-004"></a>
### OC-AG-004 [HIGH] Steps Not a Positive Integer
**Requirement**: `steps` MUST be a positive integer ("steps sets a positive maximum number of model steps"; schema `exclusiveMinimum: 0`)
**Detection**: Error at the value
**Fix**: No auto-fix
**Source**: opencode.ai/config.json, opencode.ai/v2/docs/agents

<a id="oc-ag-005"></a>
### OC-AG-005 [HIGH] top_p Out of Range
**Requirement**: `top_p` (OpenCode 1) MUST be within range: "Values range from 0.0 to 1.0."
**Detection**: Error at a non-number or a value outside 0-1
**Fix**: No auto-fix
**Source**: opencode.ai/docs/agents

<a id="oc-ag-006"></a>
### OC-AG-006 [MEDIUM] Invalid Named Color
**Requirement**: Named colors SHOULD be theme colors: "Use a valid hex color (e.g., `#FF5733`) or theme color: `primary`, `secondary`, `accent`, `success`, `warning`, `error`, `info`."
**Detection**: Warning at a non-hex color that is not a theme color, in OpenCode 1 entries and Markdown agents
**Fix**: Auto-fix (unsafe) - replace with the closest theme color
**Source**: opencode.ai/docs/agents

<a id="oc-ag-007"></a>
### OC-AG-007 [MEDIUM] Redundant steps and maxSteps
**Requirement**: "The legacy `maxSteps` field is deprecated. Use `steps` instead."
**Detection**: Warning at `maxSteps` when `steps` is also set
**Fix**: No auto-fix
**Source**: opencode.ai/docs/agents

<a id="oc-ag-008"></a>
### OC-AG-008 [HIGH] Invalid hidden Type
**Requirement**: `hidden` MUST be a boolean (schema `type: boolean`)
**Detection**: Error at a non-boolean value
**Fix**: No auto-fix
**Source**: opencode.ai/config.json

<a id="oc-ag-009"></a>
### OC-AG-009 [HIGH] Invalid Agent disable or disabled Type
**Requirement**: `disable` (OpenCode 1) and `disabled` (OpenCode 2) MUST be booleans (schema `type: boolean`)
**Detection**: Error at a non-boolean value
**Fix**: No auto-fix
**Source**: opencode.ai/config.json

<a id="oc-ag-010"></a>
### OC-AG-010 [MEDIUM] OpenCode Agent Without Description
**Requirement**: Markdown agents (`.opencode/agents/**.md`, `~/.config/opencode/agents/**.md`) SHOULD have a description: "description explains the agent's purpose. Add it to subagents because OpenCode shows it to the model choosing which agent to launch" (OpenCode 2); "This is a **required** config option." (OpenCode 1). By default, the path below the agent directory supplies the ID. OpenCode 1 and OpenCode 2.4.3 or later honor a string `name` in frontmatter, including when it names a built-in agent.
**Detection**: Warning on a Markdown agent without `description` whose mode is `subagent` or `all`, or whose mode is omitted when the file also targets OpenCode 1 (default `all`; OpenCode 2 defaults to `primary`). These files are an OpenCode agent file type: the OpenCode agent field checks (OC-AG-*, OC-008, OC-PM-*, OC-DEP-002, OC-CFG-001, OC-CFG-017) run on the frontmatter, and the Claude Code subagent rules (CC-AG-*) no longer do. Files in `mode/`/`modes/` are primary agents and are not reported.
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/agents, opencode.ai/docs/agents

<a id="oc-ag-011"></a>
### OC-AG-011 [LOW] hidden on a Non-Subagent
**Requirement**: OpenCode 1: "Hide a subagent from the `@` autocomplete menu with `hidden: true`." ... "Only applies to `mode: subagent` agents." (OpenCode 2 hides any agent.)
**Detection**: Info at `hidden: true` on an agent whose mode is not `subagent`, when the file targets OpenCode 1 (not for native `agents` entries)
**Fix**: No auto-fix
**Source**: opencode.ai/docs/agents

<a id="oc-pm-002"></a>
### OC-PM-002 [LOW] Possibly Misspelled Permission Key
**Requirement**: "Permission keys are matched as wildcard patterns against the underlying tool name, so the same syntax works for built-ins, custom tools, and MCP tools - for example `\"mymcp_*\": \"deny\"`". Keys are not limited to built-in names, so only near misses of built-in keys are reported (every non-built-in key was a warning before, including `*`).
**Detection**: Info at an OpenCode 1 permission key without wildcards that is within a small edit distance of a built-in key (`raed` for `read`)
**Fix**: No auto-fix
**Source**: opencode.ai/docs/agents

<a id="oc-pm-003"></a>
### OC-PM-003 [MEDIUM] Permission Rule Shadowed by Later Catch-All
**Requirement**: "Rules are evaluated by pattern match, with the **last matching rule winning**. A common pattern is to put the catch-all `\"*\"` rule first, and more specific rules after it." / "The last matching rule wins, so the specific exceptions follow the broad rule." / policies: "When several statements match, the last one wins."
**Detection**: Warning at a `"*"` key of an OpenCode 1 permission object (top level, per tool, per agent) placed after keys with another action, and at an OpenCode 2 `permissions` rule or policy statement with resource `*` (and the same action, or action `*`) placed after rules of that action with another effect
**Fix**: No auto-fix (move the catch-all first)
**Source**: opencode.ai/docs/permissions, opencode.ai/v2/docs/permissions

<a id="oc-pm-004"></a>
### OC-PM-004 [MEDIUM] Broad external_directory Allow
**Requirement**: "Keep the list focused on trusted paths" (OpenCode 1) / "Explicit external paths are canonicalized before matching, so authorize only trusted directory boundaries." (OpenCode 2)
**Detection**: Warning at `external_directory: "allow"` or an allow pattern covering everything or the home directory (`*`, `**`, `/`, `/**`, `~`, `~/**`, `$HOME/**`, ...), in both shapes
**Fix**: No auto-fix
**Source**: opencode.ai/docs/permissions, opencode.ai/v2/docs/permissions

<a id="oc-pm-005"></a>
### OC-PM-005 [MEDIUM] OpenCode 1 Action Name in a permissions Array
**Requirement**: "Permission actions also changed: bash is now shell, task is now subagent, and write and patch are now edit." / "doom_loop and lsp are not current V2 Core permission actions."
**Detection**: Warning at an OpenCode 2 `permissions` rule whose action is `bash`, `task`, `write`, `patch`, `doom_loop` or `lsp`
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/migrate-v1

<a id="oc-pm-006"></a>
### OC-PM-006 [LOW] Shell Allow-All With Deny Patterns
**Requirement**: "shell runs with the host user's filesystem, process, and network authority. Directory inference from command text is best effort, so prefer a narrow shell allowlist instead of patterns intended to recognize every dangerous command."
**Detection**: Info at `bash: {"*": "allow", ...}` with deny patterns (OpenCode 1) and at a shell `*` allow rule followed by shell deny rules (OpenCode 2)
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/permissions

<a id="oc-pm-007"></a>
### OC-PM-007 [LOW] Shell Pattern Without Argument Wildcard
**Requirement**: "Use pattern matching for commands with arguments. `\"grep *\"` allows `grep pattern file.txt`, while `\"grep\"` alone would block it." (OpenCode 2: "A shell pattern ending in * also matches the command without arguments.")
**Detection**: Info at an allowed `bash` pattern (OpenCode 1) or shell allow rule resource (OpenCode 2) without `*` or `?`
**Fix**: No auto-fix
**Source**: opencode.ai/docs/permissions

<a id="oc-pol-001"></a>
### OC-POL-001 [HIGH] Invalid Policy Statement
**Requirement**: Each statement has `action`, string `resource` and `effect` (`allow` or `deny`). The actions are, in schema order, `provider.use`, `tool.use`, `experimental.tool.auto`, `experimental.permission.save`, `experimental.server.pair`, `integration.connect`, `integration.use`, `mcp.use`, `skill.use`, `plugin.use` and `websearch.use`. `integration.connect`, `mcp.use`, `skill.use` and `plugin.use` need OpenCode 2.2.3, `websearch.use` needs 2.2.6, the first two experimental actions need 2.4.4 and `experimental.server.pair` needs 2.4.6: "Older clients ignore these statements." Earlier V2 releases accept only `provider.use`, `tool.use` and `integration.use`. `tool.use`, `experimental.tool.auto` and `experimental.permission.save` resources use `<action>:<value>` ("resource as for `tool.use`"); an `experimental.server.pair` resource is `*`; a `websearch.use` resource is a web search provider ID; earlier `integration.use` resources use `mcp:<server>`, `skill:<id>` or `plugin:<target>`. In 2.2.3, `integration.use` accepts integration/account IDs and legacy prefixed resources decode into the separate MCP/skill/plugin actions. OpenCode 1 `experimental.policies` supports only `provider.use`.
**Detection**: Error for a statement OpenCode drops (non-object, unknown member, unsupported action or effect, non-string resource) in `policies` or `experimental.policies`. `[tool_versions] opencode` selects the action list: a full version is compared with the release that added each action, and a major.minor pin rejects an action only when that minor line ended before the action arrived (`2.3` rejects the 2.4.4 actions and `2.1` the 2.2.3 and 2.2.6 actions, while `2.4` and `2.2` accept the actions that arrived on their line). Unpinned or pinned to a bare major, the current release is assumed. Warning for a `tool.use`, `experimental.tool.auto` or `experimental.permission.save` resource without its prefix form, an `experimental.server.pair` resource other than `*`, or a legacy `integration.use` resource without its prefix when an older version is pinned; error for a non-provider.use statement in `experimental.policies` when OpenCode 1 is pinned. Shadow checks compare normalized legacy actions on 2.2.3 or later.
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/policies, opencode.ai/docs/enterprise

<a id="oc-cmd-001"></a>
### OC-CMD-001 [MEDIUM] Command Argument Inside Shell Block
**Requirement**: "Do not place untrusted arguments inside shell blocks." / "Shell blocks run when OpenCode evaluates the command, outside the agent's tool permission flow. Only use commands from sources you trust."
**Detection**: Warning at each ``!`...` `` block containing `$ARGUMENTS` or `$N` in Markdown command bodies and JSON command templates
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/commands

<a id="oc-cmd-002"></a>
### OC-CMD-002 [HIGH] JSON Command Without Template
**Requirement**: JSON commands MUST have a template: "This is a **required** config option." / "Each command requires a template." (schema `required: ["template"]`)
**Detection**: Error for a `command`/`commands` entry that is not an object or has no string `template`
**Fix**: No auto-fix
**Source**: opencode.ai/docs/commands, opencode.ai/v2/docs/commands

<a id="oc-cmd-003"></a>
### OC-CMD-003 [LOW] template in Markdown Command Frontmatter
**Requirement**: "Do not put template in Markdown frontmatter; the body supplies it." / "The trimmed Markdown body is always the prompt template."
**Detection**: Info at `template` in the frontmatter of `.opencode/commands/**.md` (or `~/.config/opencode/commands/`)
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/commands

<a id="oc-dep-001"></a>
### OC-DEP-001 [MEDIUM] Deprecated mode Map
**Requirement**: The `mode` map is deprecated (schema: "@deprecated Use `agent` field instead."; "The singular agent and deprecated mode maps become agents." ... "Entries from the old mode map become primary agents.")
**Detection**: Warning at `mode`
**Fix**: Auto-fix (unsafe, formerly safe) - rename `mode` to `agent` when every entry is an object and `agent` is absent; entries then default to mode `all`
**Source**: opencode.ai/config.json, opencode.ai/v2/docs/migrate-v1

<a id="oc-dep-002"></a>
### OC-DEP-002 [MEDIUM] Deprecated tools Field
**Requirement**: "As of `v1.1.1`, the legacy `tools` boolean config is deprecated and has been merged into `permission`. The old `tools` config is still supported for backwards compatibility." / "`tools` is **deprecated**. Prefer the agent's `permission` field"
**Detection**: Warning at top-level `tools` and at agent-level `tools` in JSON agents and Markdown agent frontmatter (agent level was not checked before)
**Fix**: No auto-fix (booleans map to permission rules; a key rename would be invalid)
**Source**: opencode.ai/docs/permissions, opencode.ai/docs/agents

<a id="oc-dep-003"></a>
### OC-DEP-003 [MEDIUM] Deprecated autoshare Field
**Requirement**: `autoshare` is deprecated (schema: "@deprecated Use 'share' field instead. Share newly created sessions automatically")
**Detection**: Warning at `autoshare`
**Fix**: Auto-fix (unsafe) - replace `"autoshare": true|false` with `"share": "auto"|"manual"` (the old safe fix renamed the key only and left a boolean `share`)
**Source**: opencode.ai/config.json

<a id="oc-dep-005"></a>
### OC-DEP-005 [MEDIUM] Deprecated TUI Keys
**Requirement**: "Legacy `theme`, `keybinds`, and `tui` keys in `opencode.json` are deprecated and automatically migrated when possible." TUI settings belong in `tui.json` (OpenCode 2: `~/.config/opencode/cli.json`).
**Detection**: Warning at each legacy key
**Fix**: Auto-fix (unsafe) - remove the legacy keys after migration
**Source**: opencode.ai/docs/config

<a id="oc-dep-006"></a>
### OC-DEP-006 [MEDIUM] Deprecated maxSteps Field
**Requirement**: "The legacy `maxSteps` field is deprecated. Use `steps` instead."
**Detection**: Warning at `maxSteps` without `steps` (JSON agents and Markdown agents)
**Fix**: Auto-fix (unsafe, formerly safe) - rename to `steps`
**Source**: opencode.ai/docs/agents

<a id="oc-dep-007"></a>
### OC-DEP-007 [MEDIUM] Deprecated reference Field
**Requirement**: "Rename the deprecated singular reference map to references" ... "Reference entries keep the same shapes." (schema: "@deprecated Use 'references' field instead.")
**Detection**: Warning at `reference`
**Fix**: Auto-fix (unsafe, formerly safe) - rename to `references` when absent
**Source**: opencode.ai/v2/docs/migrate-v1

<a id="oc-dep-008"></a>
### OC-DEP-008 [LOW] Legacy Singular .opencode Subdirectory
**Requirement**: "The `.opencode` and `~/.config/opencode` directories use **plural names** for subdirectories ... Singular names (e.g., `agent/`) are also supported for backwards compatibility." / "The legacy singular directories command/ are also discovered, but use commands/ for new files." / "Files under a V1 mode/ or modes/ directory represent primary agents. When moving one into agents/, add mode: primary to its frontmatter."
**Detection**: Info on files in `agent/`, `command/`, `tool/`, `plugin/`, `skill/`, `mode/` or `modes/` under `.opencode/` or the global or system config directory
**Fix**: No auto-fix (move the file)
**Source**: opencode.ai/docs/config, opencode.ai/v2/docs/migrate-v1

<a id="oc-dep-009"></a>
### OC-DEP-009 [MEDIUM] Field Ignored by OpenCode 2
**Requirement**: "The V1 schema also accepted fields that have no supported V2 behavior. V2 ignores these values and emits a warning so they are not mistaken for active configuration": `logLevel`, `server`, top-level `subagent_depth`, `compaction.tail_turns` and `compaction.prune`, agent `name` in JSON, an enabled-only MCP entry without a type, experimental `batch_tool`, `openTelemetry`, `primary_tools`, `continue_loop_on_deny`, provider `id`, `whitelist`, `blacklist`, and provider-model `release_date`, `attachment`, `reasoning`, `temperature`, `experimental`, a non-deprecated `status`, and boolean `interleaved`.
**Detection**: Warning at each such field when the file targets OpenCode 2 only (it uses native OpenCode 2 fields or `[tool_versions] opencode` pins 2.x). Unpinned OpenCode 1 configuration is not reported.
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/migrate-v1

<a id="oc-lsp-001"></a>
### OC-LSP-001 [MEDIUM] LSP Command Without Extensions
**Requirement**: Custom LSP servers SHOULD list the file extensions they handle (`extensions`). OpenCode 2 "accepts and preserves lsp configuration, but it does not run language servers", so the check runs only for files that target OpenCode 1.
**Detection**: Warning at an `lsp` entry with `command` and no `extensions`
**Fix**: No auto-fix
**Source**: opencode.ai/docs/lsp

<a id="oc-lsp-002"></a>
### OC-LSP-002 [HIGH] Invalid LSP Extensions
**Requirement**: `extensions` MUST be a non-empty array of strings (schema `type: array, items: string`). Checked only for files that target OpenCode 1.
**Detection**: Error at the value
**Fix**: No auto-fix
**Source**: opencode.ai/docs/lsp

<a id="oc-tui-001"></a>
### OC-TUI-001 [MEDIUM] Unknown TUI Key
**Requirement**: Keys of the legacy `tui` object SHOULD be TUI settings (`theme`, `keybinds`, `mouse`, `scroll_speed`, `scroll_acceleration`, `diff_style`)
**Detection**: Warning at each other key
**Fix**: No auto-fix
**Source**: opencode.ai/docs/config

<a id="oc-tui-002"></a>
### OC-TUI-002 [HIGH] Invalid scroll_speed
**Requirement**: `tui.scroll_speed` MUST be a number of at least 0.001
**Detection**: Error at the value
**Fix**: No auto-fix
**Source**: opencode.ai/docs/config

<a id="oc-tui-003"></a>
### OC-TUI-003 [HIGH] Invalid diff_style
**Requirement**: `tui.diff_style` MUST be `auto` or `stacked`
**Detection**: Error at the value
**Fix**: Auto-fix (unsafe) - replace with the closest style
**Source**: opencode.ai/docs/config

<a id="oc-agm-002"></a>
### OC-AGM-002 [MEDIUM] Secrets in AGENTS.md
**Requirement**: AGENTS.md SHOULD NOT contain credentials: "Commit project instruction files so everyone working in the repository receives the same guidance." / "You should commit your project's `AGENTS.md` file to Git." OpenCode does not reject such a file (formerly HIGH/MUST).
**Detection**: Warning at each line of an AGENTS.md in an OpenCode project (an `opencode.json(c)` or `.opencode/` in the file's directory or an ancestor) or in the global config directory that contains a known credential prefix (`sk-ant-`, `sk-proj-`, `xoxb-`, `xoxp-`, `AKIA`, `AIza` (formerly the never-matching `AIZA`), `ghp_`, `gho_`, `github_pat_`); it no longer runs on every AGENTS.md. The line CDX-AG-002 reports (Codex reads the same file) is skipped while CDX-AG-002 is enabled, so a secret is reported once.
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/instructions, opencode.ai/docs/rules

<a id="oc-agm-003"></a>
### OC-AGM-003 [MEDIUM] CLAUDE.md Ignored by OpenCode 2 Before 2.3.1
**Requirement**: OpenCode 2.0.0 through 2.3.0 read AGENTS.md only: "OpenCode V2 recognizes `AGENTS.md` only. It does not use `CLAUDE.md` as a fallback." (instructions page at v2.3.0). OpenCode 2.3.1 restored the OpenCode 1 fallback: "OpenCode again reads `CLAUDE.md` in any directory that has no `AGENTS.md`, and falls back to `~/.claude/CLAUDE.md` when the global `AGENTS.md` is missing." (v2.3.1 release notes) / "In any directory without an `AGENTS.md`, OpenCode reads `CLAUDE.md` instead." (OpenCode 1: "`CLAUDE.md` in your project directory (used if no `AGENTS.md` exists)")
**Detection**: Warning for a CLAUDE.md with no AGENTS.md in the same directory, in an OpenCode project, when `[tool_versions] opencode` names only OpenCode 2 releases below 2.3.1: a full version (for example `2.3.0`) or a minor line that ended before it (`2.0`, `2.1`, `2.2`). Nothing when the version is not pinned, is a bare major (`2`), is `2.3` (2.3.1 and 2.3.2 are on that line and read the file), is 2.3.1 or later, or is 1.x. Nothing for a CLAUDE.md in the global or a system config directory: the global loader reads `~/.config/opencode/AGENTS.md` and, from 2.3.1, `~/.claude/CLAUDE.md`, so a CLAUDE.md there is no global instruction file on any release
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/instructions, github.com/anomalyco/opencode/releases/tag/v2.3.1

<a id="oc-agm-004"></a>
### OC-AGM-004 [MEDIUM] Instruction File Over 512 KiB Skipped by OpenCode
**Requirement**: An instruction file SHOULD be at most 524,288 bytes. OpenCode 2.4.4 and later load every instruction file through one bounded read: `MAX_BYTES = 512 * 1024`, "Guidance belongs in context; a file this large is not guidance, so it is skipped instead of crowding out history." A file whose size is over the limit (`size > MAX_BYTES`, so exactly 512 KiB still loads) is treated as absent: it is not truncated and nothing is logged. The read serves the global AGENTS.md, the AGENTS.md or fallback CLAUDE.md of each project directory, and local `instructions` targets. OpenCode 2 before 2.4.4 and OpenCode 1 read these files without a size check.
**Detection**: Warning for an AGENTS.md in an OpenCode project or in the global config directory, and for a CLAUDE.md with no AGENTS.md in the same directory (not in the global or a system config directory), whose content is over 524,288 bytes; warning at an `instructions` entry of `opencode.json` that is a literal relative path to an existing file over 524,288 bytes. Nothing when `[tool_versions] opencode` pins 1.x or names only releases before 2.4.4 (a full version below it, or `2.0` to `2.3`). Glob, `~/`, absolute and URL `instructions` entries are not resolved. agnix measures AGENTS.md and CLAUDE.md after folding CRLF to LF, so the count never exceeds the bytes on disk, and it does not read files over 1 MiB (those get a file read error instead)
**Fix**: No auto-fix
**Source**: github.com/anomalyco/opencode/blob/v2.4.4/packages/core/src/session/instructions.ts, github.com/anomalyco/opencode/blob/v2.4.4/packages/core/src/config/plugin/instruction.ts

<a id="oc-sk-002"></a>
### OC-SK-002 [LOW] Duplicate OpenCode Skill ID
**Requirement**: "Skills are selected by ID. If two sources define git-release, the source registered later supplies the skill that OpenCode loads" (order: `.claude/skills`, `.agents/skills`, `~/.config/opencode/skills`, project `.opencode/skills`) / "Avoid duplicate IDs unless you intend to override an earlier skill." (OpenCode 1: "Ensure skill names are unique across all locations")
**Detection**: Info on a project skill in `.claude/skills/<id>/` or `.agents/skills/<id>/` when a higher-precedence source in the same project root (`.agents/skills`, `.opencode/skills`) defines the same ID, in an OpenCode project. Mirrored copies in multi-tool repositories are common, hence LOW.
**Fix**: No auto-fix
**Source**: opencode.ai/v2/docs/skills

<a id="oc-tool-001"></a>
### OC-TOOL-001 [LOW] Custom Tool Shadows Built-in Tool
**Requirement**: "Custom tools are keyed by tool name. If a custom tool uses the same name as a built-in tool, the custom tool takes precedence." ... "Prefer unique names unless you intentionally want to replace a built-in tool." "The **filename** becomes the **tool name**" for the default export.
**Detection**: Info on `.opencode/tools/<name>.ts|js` (or `~/.config/opencode/tools/`) whose file name is a built-in tool (bash, shell, read, write, edit, patch, grep, glob, list, skill, task, subagent, webfetch, websearch, question, lsp, todowrite, todoread, execute) and that has a default export (named exports become `<file>_<export>`)
**Fix**: No auto-fix
**Source**: opencode.ai/docs/custom-tools

## GEMINI CLI RULES

<a id="gm-001"></a>
### GM-001 [MEDIUM] Invalid Markdown Structure in GEMINI.md
**Requirement**: GEMINI.md SHOULD close its code fences, because Gemini CLI ignores `@` imports inside code: "The import processor uses the `marked` library to detect code blocks and inline code spans, ensuring that `@` imports inside these regions are properly ignored." An unclosed fence therefore hides every later `@path` import.
**Detection**: Warning for an unclosed ``` fence. Warning for a malformed `[text](` link; this branch is an agnix heuristic (Gemini CLI documents no link requirement). Gemini still loads the file in both cases.
**Fix**: [AUTO-FIX, unsafe] Append a closing fence at the end of the file. Unsafe: where the fence should end is a guess, and the text after it changes from code to instructions.
**Source**: geminicli.com/docs/reference/memport ("Code region detection")

<a id="gm-002"></a>
### GM-002 [LOW] Missing Section Headers in GEMINI.md
**Requirement**: agnix heuristic, not a Gemini CLI requirement: GEMINI.md MAY use markdown headers to organize its instructions. Gemini CLI states no header requirement; the gemini-md page only shows an example file with headers.
**Detection**: Info when no `^#+\s+.+` header is found (the community AGENTS.md check shared with AGM-002)
**Fix**: No auto-fix (headers must be authored by user)
**Source**: community practice; example on geminicli.com/docs/cli/gemini-md

<a id="gm-003"></a>
### GM-003 [LOW] Missing Project Context in GEMINI.md
**Requirement**: agnix heuristic, not a Gemini CLI requirement: GEMINI.md MAY describe the project. The configuration reference only encourages context files: "Project-specific context files are highly encouraged to establish conventions and context."
**Detection**: Info when no header matches project/overview/about/description patterns and no text refers to "this project" (the community AGENTS.md check shared with AGM-004)
**Fix**: No auto-fix (project context must be authored by user)
**Source**: community practice; geminicli.com/docs/reference/configuration ("Context files")

<a id="gm-004"></a>
### GM-004 [MEDIUM] Invalid Gemini Hooks Configuration
**Requirement**: Hooks MUST use the documented structure. "Hooks are defined in `settings.json` within the `hooks` object. Each event (for example, `BeforeTool`) contains an array of **hook definitions**": `{matcher?, sequential?, hooks: [...]}` where each hook is `{type, command, name?, timeout?, description?}`, `type` "Currently only `"command"` is supported" and `command` is "(Required when `type` is `"command"`)". `hooksConfig` holds only `hooksConfig.enabled` (boolean), `hooksConfig.disabled` ("List of hook names (commands) that should be disabled") and `hooksConfig.notifications` (boolean). Extensions: "Define hooks in a `hooks/hooks.json` file within your extension directory. Note that hooks are not defined in the `gemini-extension.json` manifest."
**Detection**: Runs on `.gemini/settings.json` (`hooks` and `hooksConfig`) and on an extension's `hooks/hooks.json` (`.gemini/extensions/<name>/hooks/hooks.json`, or a `hooks/hooks.json` next to a `gemini-extension.json`; these files no longer get the Claude Code CC-HK rules). Warnings, at the offending key or value: an event other than SessionStart, SessionEnd, BeforeAgent, AfterAgent, BeforeModel, AfterModel, BeforeToolSelection, BeforeTool, AfterTool, PreCompress and Notification (with the Gemini name for Claude Code names such as PreToolUse); `hooks.enabled` / `disabled` / `notifications` (hooksConfig settings); an event that is not an array; a group that is not an object, has no `hooks` array (or is the flat `{type, command}` form), or has a non-string `matcher` or non-boolean `sequential`; a hook that is not an object, lacks `type` or `command`, has a `type` other than "command", an empty `command`, a non-string `name` / `description`, or a `timeout` that is not a positive number; `hooksConfig` that is not an object, has wrongly typed values, or has other keys (an event name there gets a message saying hook definitions belong under `hooks`). For `hooks/hooks.json`: invalid JSON (read with `JSON.parse`) or no `hooks` object, where extension-manager.ts logs `Invalid hooks configuration in ...: "hooks" property must be an object` and loads none of the extension's hooks. Unknown keys inside a hook (such as `env`, which hookRunner.ts reads) are not reported. A tool matcher that is not a valid regex is not GM-004: Gemini falls back to an exact name match (GM-026).
**Fix**: No auto-fix (manual correction required)
**Source**: geminicli.com/docs/hooks, geminicli.com/docs/hooks/reference, geminicli.com/docs/reference/configuration ("`hooksConfig`", "`hooks`"), geminicli.com/docs/extensions/reference ("Hooks"), extension-manager.ts `loadExtensionHooks`

<a id="gm-005"></a>
### GM-005 [HIGH] Gemini Extension Manifest Does Not Load
**Requirement**: gemini-extension.json MUST parse and have `name` and `version` (`export interface ExtensionConfig { name: string; version: string; ...`; the loader throws `Invalid configuration in ...: missing "name"` or `missing "version"`), and the name MUST pass `validateName`: "Invalid extension name: ... Only letters (a-z, A-Z), numbers (0-9), and dashes (-) are allowed."
**Detection**: Error for JSON syntax errors (the manifest is read with `JSON.parse`, so comments fail), a root that is not an object, a missing or falsy `name` or `version`, and a name with any character outside `[a-zA-Z0-9-]` (underscores, spaces, dots). Points at the value. A missing description is GM-028, not GM-005; an uppercase name is GM-028.
**Fix**: No auto-fix (manual correction required)
**Source**: geminicli.com/docs/extensions/reference, extension-manager.ts (`loadExtensionConfig`, `validateName`), extension.ts (`ExtensionConfig`)

<a id="gm-006"></a>
### GM-006 [LOW] Invalid .geminiignore File
**Requirement**: .geminiignore patterns SHOULD be well-formed: "For the most part, `.geminiignore` follows the conventions of `.gitignore` files", and "Standard glob patterns are supported (such as `*`, `?`, and `[]`)."
**Detection**: Info for a line with unmatched `[` / `]` brackets (an agnix heuristic for a broken character class). An empty or comment-only file is not reported: "Blank lines and lines starting with `#` are ignored", and the page has no content requirement.
**Fix**: No auto-fix (manual correction required)
**Source**: geminicli.com/docs/cli/gemini-ignore ("How it works")

<a id="gm-008"></a>
### GM-008 [HIGH] Invalid Extension contextFileName
**Requirement**: `contextFileName` (`contextFileName?: string | string[]`) entries MUST be paths inside the extension directory that exist. `validateContextFilePath` rejects "Absolute paths are not allowed." and `Relative parent directory references ("..") are not allowed.`, and the loader skips the entry; `gemini extensions validate` fails with "The following context files referenced in gemini-extension.json are missing: ...".
**Detection**: Error, at the value or array entry, for a POSIX or Windows absolute path, a path that starts with `${extensionPath}` or `${workspacePath}` (absolute once the manifest is hydrated), any `..` (the loader checks the substring, also URL-encoded), an empty or non-string entry, a value that is neither a string nor an array, and an entry whose file does not exist relative to the manifest's directory. Relative subpaths such as `docs/CONTEXT.md` are valid. A falsy value falls back to GEMINI.md and is not reported.
**Fix**: No auto-fix. The former fix stripped the directory part, which pointed the manifest at a file that does not exist.
**Source**: extension-manager.ts (`validateContextFilePath`, `resolveContextFilePaths`), commands/extensions/validate.ts, geminicli.com/docs/extensions/reference

<a id="gm-009"></a>
### GM-009 [HIGH] Gemini Settings Parse Error or Unknown Top-Level Key
**Requirement**: .gemini/settings.json MUST be valid JSON/JSONC, and "All settings should be placed within their corresponding top-level category object in your `settings.json` file."
**Detection**: Error for a parse failure, with line and column. Warning, at the key, for a top-level key other than the 25 categories of the configuration reference (policyPaths, adminPolicyPaths, general, output, ui, ide, privacy, billing, model, modelConfigs, agents, context, tools, mcp, useWriteTodos, security, advanced, experimental, skills, hooksConfig, hooks, contextManagement, admin, mcpServers, telemetry), `extensions` (in settingsSchema.ts, not in the reference) and `$schema`.
**Fix**: [AUTO-FIX, unsafe] Delete the unknown key and its value, together with one separating comma so the file still parses. Unsafe: the key may be a misplaced or mistyped setting the user wants, or one a newer Gemini CLI reads.
**Source**: geminicli.com/docs/reference/configuration ("Available settings in `settings.json`"), settingsSchema.ts

<a id="gm-010"></a>
### GM-010 [MEDIUM] Stale experimental.memoryManager Setting
**Requirement**: `experimental.memoryManager` SHOULD be removed: it is not a Gemini CLI setting since v0.40.0 (settingsSchema.ts has it at v0.36.0 to v0.39.0 and not at v0.40.0, v0.50.0, v0.64.0 or main). The configuration reference documents only "`experimental.autoMemory` (boolean): ... Automatically extract memory patches and skills from past sessions in the background", which feeds the /memory inbox.
**Detection**: Warning, at the key, whenever `experimental.memoryManager` is present, whatever its value. agnix has no gemini-cli version pin, so the rule applies to every project.
**Fix**: No auto-fix (deleting the key changes behavior on Gemini CLI before v0.40.0)
**Source**: geminicli.com/docs/reference/configuration ("`experimental`"), settingsSchema.ts history (v0.39.0 vs v0.40.0)

<a id="gm-011"></a>
### GM-011 [MEDIUM] Gemini MCP Server Name Contains Underscore
**Requirement**: MCP server names SHOULD NOT contain `_`: "Do not use underscores (`_`) in your MCP server names (for example, use `my-server` rather than `my_server`). The policy parser splits Fully Qualified Names (`mcp_server_tool`) on the _first_ underscore following the `mcp_` prefix. If your server name contains an underscore, the parser will misinterpret the server identity, which can cause wildcard rules and security policies to fail silently." (tools/mcp-server, "3. Tool naming and namespaces"; the same warning is in the configuration reference "`mcpServers`" and the policy engine "Special syntax for MCP tools").
**Detection**: Warning, at the name, for a key of `mcpServers` in `.gemini/settings.json` and `gemini-extension.json`, a key of `mcp_servers` (or `mcpServers`) in agent frontmatter, and an `mcpName` value in a policy file (`[[rule]]`, `[[rules]]` and `[[safety_checker]]` entries) that contains `_`. The message names the dashed alternative. The extension reference's own policy example uses `mcpName = "my_server"`; it is still reported, since the warning is the vendor's.
**Fix**: No auto-fix. Renaming a server changes the names of its tools (`mcp_<server>_<tool>`), so policies and tool lists that name them must change too.
**Source**: geminicli.com/docs/tools/mcp-server ("3. Tool naming and namespaces"), geminicli.com/docs/reference/configuration ("`mcpServers`"), geminicli.com/docs/reference/policy-engine ("Special syntax for MCP tools")

<a id="gm-013"></a>
### GM-013 [LOW] Deprecated tools.exclude Setting
**Requirement**: `tools.exclude` SHOULD be replaced by deny rules: "The `deny` decision is the recommended way to exclude tools. The legacy `tools.exclude` setting in `settings.json` is deprecated in favor of policy rules with a `deny` decision." (policy engine, "Decisions"); "`tools.exclude` [DEPRECATED]: To block specific commands, use the [Policy Engine](/docs/reference/policy-engine)." (tools/shell).
**Detection**: Info, at the key, when `.gemini/settings.json` has `tools.exclude`. The suggestion points to user (`~/.gemini/policies/`) or admin policy files, not `.gemini/policies`, because the workspace tier is non-functional (GM-020).
**Fix**: No auto-fix (the setting still works; moving it to a policy file is a manual change)
**Source**: geminicli.com/docs/reference/policy-engine ("Decisions"), geminicli.com/docs/tools/shell ("Command restrictions"), geminicli.com/docs/cli/enterprise ("Blocklisting with `excludeTools` (Deprecated)")

<a id="gm-014"></a>
### GM-014 [HIGH] Gemini MCP Server Transport Missing or Ambiguous
**Requirement**: Each MCP server MUST name a transport: "At least one of `command`, `url`, or `httpUrl` must be provided. If multiple are specified, the order of precedence is `httpUrl`, then `url`, then `command`." (configuration reference, "`mcpServers`").
**Detection**: Error, at the server name, for an `mcpServers` entry with no non-empty `command`, `url` or `httpUrl` (`tcp`, a transport of `MCPServerConfig`, also counts). In `.gemini/settings.json` an entry may be a partial override of an extension's server ("Properties like `command`, `url`, and `timeout` are replaced by your local values if provided", with an `excludeTools`-only example), so entries made only of `includeTools`, `excludeTools`, `env`, `timeout`, `trust` and `description` are skipped, and no entry is reported when `mcp.serverCommand` is set. `gemini-extension.json` servers have no override form and are always checked. Info, at the server name, when more than one transport is set, naming the one Gemini uses.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/reference/configuration ("`mcpServers`"), geminicli.com/docs/tools/mcp-server ("Configuration properties", "Overriding extension configurations")

<a id="gm-015"></a>
### GM-015 [MEDIUM] Gemini MCP Server Trust Bypasses Confirmations
**Requirement**: `trust: true` SHOULD be used only for servers you control: "**Trust settings:** The `trust` option bypasses all confirmation dialogs. Use cautiously and only for servers you completely control" (tools/mcp-server, "Security considerations"). In extensions it does nothing: "Note that all MCP server configuration options are supported except for `trust`." (extensions/reference).
**Detection**: Warning, at the value, for `mcpServers.<name>.trust: true` in a project `.gemini/settings.json` (anyone who trusts the folder gets the bypass); info in `~/.gemini/settings.json` (the user's own servers); info in `gemini-extension.json`, saying the setting is ignored.
**Fix**: No auto-fix (removing `trust` changes behavior)
**Source**: geminicli.com/docs/tools/mcp-server ("Security considerations"), geminicli.com/docs/extensions/reference ("`gemini-extension.json`")

<a id="gm-016"></a>
### GM-016 [MEDIUM] Invalid Gemini Default Approval Mode
**Requirement**: `general.defaultApprovalMode` MUST be one of the documented values: "**Values:** `"default"`, `"auto_edit"`, `"plan"`", and "YOLO mode (auto-approve all actions) can only be enabled via command line (--yolo or --approval-mode=yolo)." (configuration reference, "`general`"; the same enum in settingsSchema.ts).
**Detection**: Warning, at the value, for any other value or type. `yolo` gets a message saying YOLO can only be enabled on the command line; near misses (for example `autoEdit`, the policy engine's spelling) get a did-you-mean.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/reference/configuration ("`general`"), settingsSchema.ts (`defaultApprovalMode.options`)

<a id="gm-017"></a>
### GM-017 [MEDIUM] Gemini tools.core Lists Only Shell Entries
**Requirement**: `tools.core` SHOULD list every tool the agent needs: "The `tools.core` setting is an **allowlist for _all_ built-in tools**, not just shell commands. When you set `tools.core` to any value, _only_ the tools explicitly listed will be enabled. This includes all built-in tools like `read_file`, `write_file`, `glob`, `grep_search`, `list_directory`, `replace`, etc." (tools/shell, "Command restrictions").
**Detection**: Warning, at the key, when `tools.core` is a non-empty list whose entries are all shell entries: `run_shell_command`, `run_shell_command(<prefix>)`, or the class-style `ShellTool` / `ShellTool(<prefix>)` of the enterprise guide. A list with any other tool is fine.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/tools/shell ("Command restrictions"), geminicli.com/docs/reference/configuration ("`tools`")

<a id="gm-018"></a>
### GM-018 [MEDIUM] Gemini Hook Timeout Looks Like Seconds
**Requirement**: Hook timeouts SHOULD be written in milliseconds: "`timeout` | `number` | No | Execution timeout in milliseconds (default: 60000)." Claude Code hook timeouts are seconds, so a value copied from Claude Code (for example 30) gives the hook 30 ms.
**Detection**: Warning, at the value, for a hook `timeout` from 1 to 999 in `.gemini/settings.json` or an extension `hooks/hooks.json`: "Gemini hook timeouts are milliseconds (default 60000); 30 means 30 ms. Did you mean 30000?" The threshold of 1000 is an agnix heuristic; a deliberate sub-second limit can be suppressed.
**Fix**: No auto-fix (the intended value is a guess)
**Source**: geminicli.com/docs/hooks/reference ("Hook configuration"), geminicli.com/docs/hooks/best-practices ("Use timeouts"), hookRunner.ts (`DEFAULT_HOOK_TIMEOUT = 60000`)

<a id="gm-019"></a>
### GM-019 [MEDIUM] Gemini Hook Script Not Found
**Requirement**: A hook's script SHOULD exist and, when it is the command itself, be executable: "**Verify script path:** Ensure the path in `settings.json` resolves correctly." and "Always make hook scripts executable on macOS/Linux".
**Detection**: Warning, at the `command` value, when the script a command runs does not exist. Only a word that contains a `/` is checked: the first word, or the first path argument of bash, sh, zsh, dash, ksh, node or python (inline code such as `bash -c` or `python -m` is skipped). Quotes are removed; `$GEMINI_PROJECT_DIR`, `${GEMINI_PROJECT_DIR}`, `$CLAUDE_PROJECT_DIR` and `${CLAUDE_PROJECT_DIR}` (Gemini sets both: "`GEMINI_PROJECT_DIR`: The absolute path to the project root", "`CLAUDE_PROJECT_DIR`: (Alias) Provided for compatibility") resolve to the parent of `.gemini`, and relative paths resolve there too (hooks run in the project root). In an extension's `hooks/hooks.json`, `${extensionPath}` resolves to the directory of `gemini-extension.json` and `${/}` to `/`; relative paths are not checked there (they run in the open project). Not checked: other variables, `~`, globs, `node_modules`, absolute paths outside the project or extension, and project-directory variables and relative paths in the user-level `~/.gemini/settings.json`. On Unix, a missing executable bit is reported only when the path is the command itself.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/hooks/best-practices ("Make scripts executable", "Hook not executing"), geminicli.com/docs/hooks ("Environment variables"), geminicli.com/docs/extensions/reference ("Variables"), hookRunner.ts (`expandCommand`, `cwd: input.cwd`)

<a id="gm-020"></a>
### GM-020 [LOW] Gemini Workspace Policy File Has No Effect
**Requirement**: Policies SHOULD live in the user or admin tier while the workspace tier is broken: "The **Workspace** tier (project-level policies) is currently non-functional. Defining policies in a workspace's `.gemini/policies` directory will not have any effect. See [issue #18186](https://github.com/google-gemini/gemini-cli/issues/18186). Use User or Admin policies instead." (policy engine, "Priority system and tiers").
**Detection**: Info, at the top of the file, for a `.gemini/policies/*.toml` whose `.gemini` folder is not in the home directory, unless the directory is an extension root (a `gemini-extension.json` next to `policies/`, or `.gemini/extensions/<name>/`), whose policies GM-021 covers. This tracks google-gemini/gemini-cli issue #18186; re-check the rule when the issue is fixed and retire it then. A dotfiles repository that keeps a copy of `~/.gemini/policies` is reported too; suppress it there.
**Fix**: No auto-fix (move the file to `~/.gemini/policies/` or an admin policy directory)
**Source**: geminicli.com/docs/reference/policy-engine ("Priority system and tiers", "Policy locations"), github.com/google-gemini/gemini-cli/issues/18186

<a id="gm-021"></a>
### GM-021 [MEDIUM] Ignored allow or yolo in Gemini Extension Policy
**Requirement**: Extension policies SHOULD NOT rely on `allow` or `yolo`: "For security, Gemini CLI ignores any `allow` decisions or `yolo` mode configurations in extension policies. This ensures that an extension cannot automatically approve tool calls or bypass security measures without your confirmation." (extensions/reference, "Policy Engine").
**Detection**: Warning, at the value, for `decision = "allow"` and for a `"yolo"` entry in `modes` in an extension's `policies/*.toml` (next to `gemini-extension.json`, or under `.gemini/extensions/<name>/`).
**Fix**: No auto-fix
**Source**: geminicli.com/docs/extensions/reference ("Policy Engine")

<a id="gm-022"></a>
### GM-022 [MEDIUM] Gemini Extension Secret Setting Not Marked Sensitive
**Requirement**: Secret settings SHOULD be sensitive: "If your extension requires API keys or other secrets, use the `sensitive: true` option in your manifest. This ensures keys are stored in the system keychain and obfuscated in the CLI output." (extensions/best-practices, "Secure sensitive settings"); "`sensitive`: If `true`, the value is stored in the system keychain and obfuscated in the UI." (extensions/reference, "Extension settings").
**Detection**: Warning, at the `envVar` (or `name`) value, for a `settings[]` entry without `sensitive: true` whose `envVar` or `name` contains the whole word KEY, TOKEN, SECRET, PASSWORD, PASSWD, CREDENTIAL or APIKEY (or a plural). Words are split at non-alphanumeric characters and lower-to-upper case changes, so `KEYBOARD_LAYOUT` does not match; describing forms such as `KEY_PATH`, `TOKEN_URL`, `ACCESS_KEY_ID`, `PUBLIC_KEY` and `MAX_TOKENS` are skipped. The word list is an agnix heuristic.
**Fix**: No auto-fix (`sensitive: true` moves the value to the keychain, which changes where it is stored)
**Source**: geminicli.com/docs/extensions/best-practices ("Secure sensitive settings"), geminicli.com/docs/extensions/reference ("Extension settings")

<a id="gm-023"></a>
### GM-023 [LOW] Gemini Extension MCP Command Not Portable
**Requirement**: Extension MCP servers SHOULD split the command and use `${extensionPath}`: "For portability, you should use `${extensionPath}` to refer to files within your extension directory." and "Separate your executable and its arguments using `command` and `args` instead of putting them both in `command`." (extensions/reference, "`gemini-extension.json`").
**Detection**: Info, at the value, in `gemini-extension.json` `mcpServers`: a `command` with whitespace; a relative `command` path (one with a `/`), an `args` entry naming a file that exists in the extension directory, or a relative `cwd` naming a directory there, when `cwd` does not start with `${extensionPath}` (relative paths resolve against the working directory, which is the open project); and an absolute `command`, `args` or `cwd` path inside the extension directory. Commands on PATH (`node`, `npx`, `uvx`) and values with variables are not reported.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/extensions/reference ("`gemini-extension.json`", "Variables")

<a id="gm-024"></a>
### GM-024 [MEDIUM] Broad Shell Auto-Approval in Gemini Project Settings
**Requirement**: Project settings SHOULD auto-approve specific command prefixes only. `tools.allowed` holds "Tool names that bypass the confirmation dialog. Useful for trusted commands (for example ["run_shell_command(git)", "run_shell_command(npm test)"])." (configuration reference, "`tools`"); "Including the generic `run_shell_command` acts as a wildcard, allowing any command not explicitly blocked." (tools/shell); and the trust dialog flags such settings: "**Security Warnings**: The CLI will explicitly flag potentially dangerous settings, such as auto-approving certain tools or disabling the security sandbox." (trusted-folders, "Security warnings and errors").
**Detection**: Warning, at the entry, for a bare `run_shell_command`, `ShellTool` or `*` in `tools.allowed` of a project `.gemini/settings.json`. `~/.gemini/settings.json` (the user's own choice) is not checked.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/cli/trusted-folders ("Security warnings and errors"), geminicli.com/docs/reference/configuration ("`tools`"), geminicli.com/docs/tools/shell ("Command restrictions")

<a id="gm-025"></a>
### GM-025 [LOW] Deprecated Gemini Settings Key
**Requirement**: Deprecated settings SHOULD be replaced. The configuration reference and settingsSchema.ts: "`ui.accessibility.enableLoadingPhrases` (boolean): ... @deprecated Use ui.loadingPhrases instead." and "`experimental.topicUpdateNarration` (boolean): ... Deprecated: Use general.topicUpdateNarration instead."
**Detection**: Info, at the key, for `ui.accessibility.enableLoadingPhrases` and `experimental.topicUpdateNarration`; the message names the replacement. The other "Deprecated alias" entries of settingsSchema.ts are model-resolution condition flags inside `modelConfigs` definitions and are not checked. `experimental.memoryManager` is not deprecated but gone (GM-010).
**Fix**: No auto-fix (`ui.loadingPhrases` is an enum, not a boolean, and the narration flag moves to another category)
**Source**: geminicli.com/docs/reference/configuration ("`ui`", "`experimental`"), settingsSchema.ts

<a id="gm-026"></a>
### GM-026 [LOW] Gemini Tool Hook Matches Every Tool
**Requirement**: BeforeTool and AfterTool hooks SHOULD name the tools they need: "Use specific matchers to avoid unnecessary hook execution. Instead of matching all tools with `*`, specify only the tools you need." Tool-event matchers "are **Regular Expressions**"; "**Wildcards**: `"*"` or `""` (empty string) matches all occurrences.".
**Detection**: Info for a BeforeTool or AfterTool group whose matcher is absent, empty, `*` or `.*` (hookPlanner.ts trims the matcher and treats empty and `*` as match-all before building a regex). Info, too, for a tool matcher that is not a valid ECMAScript regex (checked with the `regress` engine): Gemini does not fail, it compares the matcher with the tool name as plain text, so the hook runs only for a tool with exactly that name. Lifecycle-event matchers are exact strings and are not checked. Catch-all audit hooks are legitimate; keep or suppress them.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/hooks/best-practices ("Filter with matchers"), geminicli.com/docs/hooks ("Matchers"), hookPlanner.ts (`matchesContext`, `matchesToolName`)

<a id="gm-027"></a>
### GM-027 [HIGH] Invalid Gemini Policy Rule
**Requirement**: Policy rules MUST follow the TOML rule schema (policy engine, "TOML rule schema"): "# The decision to take. Must be "allow", "deny", or "ask_user".", "# The priority of the rule, from 0 to 999.", "# You cannot use commandPrefix and commandRegex in the same rule.", and "When using `mcpName`, the `toolName` field should strictly be the simple name of the tool (for example, `search`), **not** the Fully Qualified Name (for example, `mcp_server_search`)."
**Detection**: Runs on policy files: `~/.gemini/policies/*.toml`, `.gemini/policies/*.toml`, the admin directories `/etc/gemini-cli/policies`, `/Library/Application Support/GeminiCli/policies` and `C:\ProgramData\gemini-cli\policies`, and an extension's `policies/*.toml` (top level only: "all such files in this directory will be loaded"). Error for a TOML syntax error, at its position. Warnings, at the value (or the `[[rule]]` header for a missing field): `rule` that is not an array of tables; a missing decision (with a hint when the entry uses `action`, the subagents page's spelling), a decision other than allow, deny or ask_user; a priority that is not an integer or is outside 0 to 999; `commandRegex` next to `commandPrefix`; a `toolName` starting with `mcp_` in a rule that sets `mcpName` (the rule never matches). The reference writes `[[rule]]` and the subagents page `[[rules]]`; which one the loader reads was not verified, so neither spelling is reported and the entries of both are checked. Schema problems are warnings because the loader's handling of an invalid rule was not verified.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/reference/policy-engine ("TOML rule schema", "Special syntax for MCP tools", "Policy locations"), geminicli.com/docs/extensions/reference ("Policy Engine")

<a id="gm-028"></a>
### GM-028 [LOW] Gemini Extension Manifest Advisory
**Requirement**: An extension SHOULD have a description ("`description`: A short description of the extension. This will be displayed on [geminicli.com/extensions](https://geminicli.com/extensions)."), a lowercase name ("The name should be lowercase or numbers and use dashes instead of underscores or spaces.") and a semver version (`gemini extensions validate`: "Warning: Version '...' does not appear to be standard semver (e.g., 1.0.0).").
**Detection**: Info for a missing or blank description, a loadable name with uppercase letters, and a version that is not valid semver (node-semver rules: surrounding blanks and one leading `v` are accepted). The docs also say "we expect this name to match the extension directory name"; that is not checked, because repository checkouts rename directories.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/extensions/reference ("`gemini-extension.json`"), commands/extensions/validate.ts

## GEMINI CLI CUSTOM COMMAND RULES

Custom commands are TOML files under `~/.gemini/commands/`, `<project>/.gemini/commands/` and an extension's `commands/`, at any depth ("Subdirectories are used to create namespaced commands"). FileCommandLoader.ts parses each file and validates it with `z.object({ prompt: z.string(...), description: z.string().optional() })`; a file that fails is skipped ("Skipping invalid command file").

<a id="gm-cmd-001"></a>
### GM-CMD-001 [HIGH] Invalid Gemini Custom Command File
**Requirement**: A command file MUST be TOML with a string `prompt`: "Your command definition files must be written in the TOML format and use the `.toml` file extension." and, under "Required fields", "`prompt` (String): The prompt that will be sent to the Gemini model when the command is executed." FileCommandLoader.ts: `required_error: "The 'prompt' field is required."`, `invalid_type_error: "The 'prompt' field must be a string."`; invalid files are skipped with "Skipping invalid command file".
**Detection**: Error for a TOML syntax error (at its position), a missing `prompt` (at the top of the file), and a `prompt` or `description` that is not a string (at the value). Other keys are not reported: the schema is not strict. agnix parses TOML 1.1; Gemini uses `@iarna/toml` (TOML 0.5), so a few TOML 1.1-only forms that agnix accepts may still fail in Gemini.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/cli/custom-commands ("TOML file format (v1)"), FileCommandLoader.ts (`TomlCommandDefSchema`, `parseAndAdaptFile`)

<a id="gm-cmd-002"></a>
### GM-CMD-002 [LOW] Gemini Command Description Missing, Multi-Line or Truncated
**Requirement**: A command SHOULD have a brief, one-line description: "`description` (String): A brief, one-line description of what the command does. This text will be displayed next to your command in the `/help` menu. **If you omit this field, a generic description will be generated from the filename.**" FileCommandLoader.ts shows `sanitizeForDisplay(description, 100)`.
**Detection**: Info for a missing or empty description (at the top of the file), a description with a line break, and one longer than 100 characters (Unicode characters, not bytes). Not reported for files that GM-CMD-001 says are skipped.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/cli/custom-commands ("Optional fields"), FileCommandLoader.ts

<a id="gm-cmd-003"></a>
### GM-CMD-003 [HIGH] Unbalanced Braces in Gemini Command Injection
**Requirement**: Injection blocks MUST have balanced braces: "The content inside `!{...}` must have balanced braces (`{` and `}`). If you need to execute a command containing unbalanced braces, consider wrapping it in an external script file and calling the script within the `!{...}` block." and "The parser requires the content inside `@{...}` (the path) to have balanced braces (`{` and `}`)." (custom-commands, "3. Executing shell commands", "4. Injecting file content").
**Detection**: Error, at the `!{` or `@{` inside the TOML string, for the first block whose braces never balance: after the trigger the depth is 1, each `{` adds one and each `}` removes one, and a block that does not return to 0 runs to the end of the prompt. The position is exact for basic, literal and multi-line strings, escapes included. An extra `}` ends a block early and is not reported (the rest is plain text). This is the scan of `extractInjections` (prompt-processors/injectionParser.ts), which throws "Unclosed injection starting at index ... Ensure braces are balanced." when the command runs; the processors do not catch it, so the command fails.
**Fix**: No auto-fix (move the command into a script)
**Source**: geminicli.com/docs/cli/custom-commands ("3. Executing shell commands", "4. Injecting file content"), prompt-processors/injectionParser.ts (`extractInjections`)

## GEMINI CLI AGENT RULES

Rules for Gemini agent markdown files at `.gemini/agents/*.md` (project and `~/.gemini/agents/`) and an extension's `agents/*.md` ("Add agent definition files (`.md`) to an `agents/` directory in your extension root"). A local agent's YAML frontmatter holds `name`, `description` and optional `kind`, `display_name`, `tools`, `mcp_servers`, `model`, `temperature`, `max_turns`, `timeout_mins` (a strict schema); the Markdown body is the system prompt. A remote agent (`kind: remote`, core/remote-agents) holds `name`, `agent_card_url` or `agent_card_json`, and optional `description`, `display_name`, `auth`; one file may hold a list of remote agents. Schema in the gemini-cli source at `packages/core/src/agents/agentLoader.ts`. Files whose name starts with `_` are not loaded and get no GM-AG rule.

<a id="gm-ag-001"></a>
### GM-AG-001 [HIGH] Invalid auth block in Gemini agent MCP server
**Requirement**: The `auth` block inside `mcp_servers.<name>` MUST follow agentLoader.ts (added in gemini-cli v0.39.0, google-gemini/gemini-cli#24770; verified against main):
- Variant `type: "google-credentials"` - `scopes: z.array(z.string()).optional()`
- Variant `type: "oauth"` - all optional: `client_id`, `client_secret`, `token_param_name` (strings), `scopes`, `audiences` (string arrays), `authorization_url`, `token_url`, `issuer`, `redirect_uri`, `registration_url` (`z.string().url()`)
**Detection**: Parse YAML frontmatter; walk `mcp_servers.*.auth`. Error (the agent fails validation and is not loaded) for a non-mapping auth block, a missing, non-string or unknown `type`, a wrongly typed value and a malformed URL. Warning for a field that is not part of the variant: the auth objects are not strict, so zod drops the field and it has no effect.
**Fix**: Manual - align the auth block with the variant schema
**Source**: agentLoader.ts (gemini-cli main), google-gemini/gemini-cli#24770 (v0.39.0+)

<a id="gm-ag-002"></a>
### GM-AG-002 [HIGH] Invalid Gemini Agent Frontmatter
**Requirement**: An agent file MUST load: "The file **MUST** start with YAML frontmatter enclosed in triple-dashes `---`." (subagents, "File format"); `name` is required, "Unique identifier (slug) used as the tool name for the agent. Only lowercase letters, numbers, hyphens, and underscores." and `description` is required for local agents ("Configuration schema"). Remote agents (core/remote-agents) need `agent_card_url` ("Required if `agent_card_json` is not provided") or `agent_card_json`, and "Mixed local and remote agents, or multiple local agents, are not supported in a single file; the list format is currently remote-only." agentLoader.ts throws `AgentLoadError` ("Missing mandatory YAML frontmatter", "YAML frontmatter parsing failed", "Validation failed").
**Detection**: Error, at the key where one exists: no frontmatter matching the loader's `FRONTMATTER_REGEX` (opening `---` on the first line after an optional BOM, closing `---` on its own line; trailing blanks and CRLF allowed); invalid YAML; a YAML local tag such as an unquoted `!command` value (js-yaml rejects unknown tags; quote the value); frontmatter that is not a mapping or a list of remote agents; a missing, empty, non-string or non-slug `name` (`^[a-z0-9-_]+$`); a missing or empty `description` on a local agent; `kind` other than local or remote; a non-string `display_name`, `model` or `description`; `tools` that is not a list of strings; a remote agent with neither or both agent cards, an `agent_card_url` that is not a URL, or an `agent_card_json` that is not valid JSON; a local agent in a list. The kind of an agent without `kind` follows `guessIntendedKind`. Files whose name starts with `_` are skipped, as `loadAgentsFromDirectory` does.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/core/subagents ("File format", "Configuration schema"), geminicli.com/docs/core/remote-agents ("Configuration schema", "Multi-subagent example"), agentLoader.ts (`parseAgentMarkdown`, `localAgentSchema`, `remoteAgentUrlSchema`, `remoteAgentJsonSchema`)

<a id="gm-ag-003"></a>
### GM-AG-003 [HIGH] Unknown Gemini Agent Frontmatter Key
**Requirement**: Frontmatter keys MUST belong to the agent's schema; both schemas are strict (`z.object({...}).strict()` in agentLoader.ts). Local: kind, name, description, display_name, tools, mcp_servers, model, temperature, max_turns, timeout_mins. Remote: kind, name, description, display_name, auth, agent_card_url, agent_card_json.
**Detection**: Error, at the key, for any other key; `system_prompt` gets a hint that the Markdown body is the system prompt. Special case: the subagents page documents `mcpServers` ("Add an `mcpServers` object to define inline MCP servers"), while the strict schema accepts only `mcp_servers`. Because the docs document it, `mcpServers` on a local agent is a warning, not an error, saying the loader's strict schema expects `mcp_servers`. This was read from agentLoader.ts and not run against a live gemini binary (unverified at runtime).
**Fix**: No auto-fix
**Source**: agentLoader.ts (`localAgentSchema`, `remoteAgentUrlSchema`, `remoteAgentJsonSchema`), geminicli.com/docs/core/subagents ("Configuration schema", "Configuring isolated tools and servers")

<a id="gm-ag-004"></a>
### GM-AG-004 [HIGH] Gemini Agent Numeric Field Out of Range
**Requirement**: `max_turns` and `timeout_mins` MUST be positive integers (`z.number().int().positive().optional()` in agentLoader.ts; "Defaults to `30`" and "Defaults to `10`"), and `temperature` is a number documented as "Model temperature (0.0 - 2.0). Defaults to `1`." (subagents, "Configuration schema").
**Detection**: Error, at the value, for a `max_turns` or `timeout_mins` that is not a positive whole number (`10.0` is accepted, as JavaScript treats it as an integer) and for a non-numeric `temperature`: the loader rejects the file. Warning for a numeric `temperature` outside 0.0 to 2.0: the range is documented, but the code accepts any number.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/core/subagents ("Configuration schema"), agentLoader.ts (`localAgentSchema`)

<a id="gm-ag-005"></a>
### GM-AG-005 [MEDIUM] Literal Secret in Gemini Remote Agent Auth
**Requirement**: Remote agent secrets SHOULD be references: "For `apiKey` and `http` auth types, secret values (`key`, `token`, `username`, `password`, `value`) support dynamic resolution" (`$ENV_VAR`, `!command`, with `$$` / `!!` as escapes for a literal), and "**Security tip:** Prefer `$ENV_VAR` or `!command` over embedding secrets directly in agent files, especially for project-level agents checked into version control." (core/remote-agents, "Dynamic values").
**Detection**: Warning, at the field, for `auth.key` (`type: apiKey`) and `auth.token`, `auth.password`, `auth.value` (`type: http`) values that do not start with `$` or `!` (a `$$` or `!!` escape is a literal and is checked) and that look like a secret (the shared plaintext-secret check, which skips placeholders such as `your-api-key-here` and short values). `username`, `client_id` and the OAuth `client_secret` (which does not support dynamic values) are not checked.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/core/remote-agents ("Dynamic values", "Authentication")

<a id="gm-ag-006"></a>
### GM-AG-006 [LOW] Gemini Local Agent Inherits Every Tool
**Requirement**: A local agent SHOULD list its tools: `tools` - "List of tool names this agent can use. ... **If omitted, it inherits all tools from the parent session.**" and "By providing isolated execution environments, you can ensure that subagents only interact with the parts of the system they are designed for." (subagents, "Configuration schema", "Subagent tool isolation").
**Detection**: Info for a local agent without `tools` (at the opening `---`) and for a `tools` list with `*` (at the key). Remote agents, and agents the loader rejects (an error of GM-AG-002, GM-AG-003 or GM-AG-004), are not checked. A generalist agent may keep every tool; suppress the rule for it.
**Fix**: No auto-fix
**Source**: geminicli.com/docs/core/subagents ("Configuration schema", "Subagent tool isolation")

---

## CODEX CLI RULES

<a id="cdx-000"></a>
### CDX-000 [HIGH] TOML Parse Error
**Requirement**: Codex config.toml files MUST have valid TOML syntax
**Detection**: Attempt to parse as TOML; report parse errors with line/column
**Fix**: Correct the TOML syntax
**Source**: learn.chatgpt.com/docs/config-file/config-basic, learn.chatgpt.com/docs/config-file/config-reference


<a id="cdx-004"></a>
### CDX-004 [MEDIUM] Unknown Config Key
**0.154 schema refresh**: Accept `allow_symlinked_codex_home` and `thread_unload_delay_secs` added by the tagged Codex 0.154.0 schema.
**0.174 schema refresh**: Accept the root `[code_mode]`, `[responses]` and `[rollout_trace]` tables. They are in the tagged schema root from rust-v0.171.0 (absent from rust-v0.170.0). Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/core/config.schema.json).
**Requirement**: Top-level keys in `.codex/config.toml` SHOULD be from the current configuration schema (`config-schema.json`, top-level `additionalProperties: false`); Codex ignores unknown keys
**Detection**: Parse TOML, compare top-level keys against known key and table allowlists. `approvalMode` and `fullAutoErrorMode` are settings of the retired TypeScript CLI that the current CLI ignores, and get a message saying so. `allow_managed_hooks_only` gets a message pointing to requirements.toml: "This setting is only supported in `requirements.toml`; putting it in `config.toml` does not enable managed-hooks-only mode."
**Fix**: [AUTO-FIX, unsafe] Remove the unrecognized key. Offered only when the key is a single `key = value` line: not for a `[table]` or `[[table]]` header, a dotted `key.sub = value` key, or a value that spans several lines
**Source**: learn.chatgpt.com/docs/config-file/config-reference, learn.chatgpt.com/docs/config-schema.json, learn.chatgpt.com/docs/hooks

<a id="cdx-005"></a>
### CDX-005 [HIGH] Invalid project_doc_max_bytes
**Requirement**: `project_doc_max_bytes` in `.codex/config.toml` MUST be a non-negative integer. Codex `config.schema.json` specifies minimum 0 and no maximum (default 32768). Zero is valid.
**Detection**: Parse TOML, flag a non-integer or negative `project_doc_max_bytes`
**Fix**: Set a non-negative integer (default: 32768)
**Source**: developers.openai.com/codex/config-schema.json

<a id="cdx-006"></a>
### CDX-006 [HIGH] Invalid project_doc_fallback_filenames
**Requirement**: `project_doc_fallback_filenames` in `.codex/config.toml` MUST be an array of unique, non-empty filename strings
**Detection**: Parse TOML, validate array type, ensure all entries are non-empty strings, flag duplicate and path-like entries
**Fix**: Use a unique array of bare filenames (e.g., `["AGENTS.md", "README.md"]`)
**Source**: learn.chatgpt.com/docs/agent-configuration/agents-md/

<a id="cdx-cfg-001"></a>
### CDX-CFG-001 [HIGH] Invalid approval_policy Value
**Requirement**: `approval_policy` MUST be `"on-request"`, `"never"`, or an object with exactly one outer key, `granular`. The nested `approval_policy.granular` object requires boolean `mcp_elicitations`, `rules`, and `sandbox_approval`; optional `request_permissions` and `skill_approval` must also be booleans. This union is identical in the Codex `rust-v0.163.0` and `main` schemas. `untrusted` is a project `trust_level`, not an approval policy.
**Detection**: Parse `.codex/config.toml|json|yaml`; reject other strings, non-object/non-string values, a missing or non-object `granular` wrapper, missing required booleans, and wrong known-field types. Unknown nested keys receive advisory CDX-CFG-023 rather than an invented schema rejection.
**Fix**: No auto-fix (set to `on-request`, `never`, or a granular object)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-002"></a>
### CDX-CFG-002 [HIGH] Invalid sandbox_mode Value
**Requirement**: `sandbox_mode` in Codex config MUST be `read-only`, `workspace-write`, or `danger-full-access`
**Detection**: Parse `.codex/config.toml|json|yaml` and validate `sandbox_mode` enum values
**Fix**: No auto-fix (set to a supported value)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-003"></a>
### CDX-CFG-003 [HIGH] Invalid model_reasoning_effort Value
**Requirement**: `model_reasoning_effort` in Codex config MUST be a non-empty string. Codex rust-v0.138.0 replaced the fixed `none|minimal|low|medium|high|xhigh` enum with model-defined reasoning efforts - the upstream schema accepts any non-empty effort the model advertises (openai/codex#26444), so unknown values are no longer flagged.
**Detection**: Parse `.codex/config.toml|json|yaml`; flag non-string types and empty strings only
**Fix**: No auto-fix (set to an effort the model advertises; standard values: `none`, `minimal`, `low`, `medium`, `high`, `xhigh`)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json, github.com/openai/codex/releases/tag/rust-v0.138.0

<a id="cdx-cfg-004"></a>
### CDX-CFG-004 [HIGH] Invalid model_verbosity Value
**Requirement**: `model_verbosity` in Codex config MUST be one of `low|medium|high`
**Detection**: Parse `.codex/config.toml|json|yaml` and validate `model_verbosity` enum values
**Fix**: No auto-fix (set to a supported value)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-005"></a>
### CDX-CFG-005 [HIGH] Invalid personality Value
**Requirement**: `personality` in Codex config MUST be one of `none|friendly|pragmatic`
**Detection**: Parse `.codex/config.toml|json|yaml` and validate `personality` enum values
**Fix**: No auto-fix (set to a supported value)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-006"></a>
### CDX-CFG-006 [MEDIUM] Unknown Codex Config Field
From [0.179.0](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/core/config.schema.json), `[tui]` accepts `close_command_center_on_chat_switch` and `recap_2026_seen`. Feature names follow CDX-CFG-011, including the 0.180.0 changes.

**0.154 schema refresh**: Accept the new `tui.question_esc_back` and `tui.whimsy` preferences and the feature names listed under CDX-CFG-011.
**0.169 schema refresh**: Accept the new `tui.collapse_turn_details`, `tui.default_hosts` and `tui.sidebar_width_percent` preferences added by the tagged rust-v0.168.0/rust-v0.169.0 schemas.
**0.171 schema refresh**: Accept the new `tui.status_line_provider` preference added by the tagged rust-v0.171.0 schema (absent from rust-v0.170.0; not named in release notes). Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.171.0/codex-rs/core/config.schema.json).
**0.172 schema refresh**: Accept `approvals_reviewer` under `apps.<id>.tools.<tool>` (CDX-CFG-024) and the feature names listed under CDX-CFG-011. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/config.schema.json).
**0.174 schema refresh**: Accept `tui.default_cloud_environments` and `mcp_servers.<name>.http_headers_helper_env_vars`, both added by the tagged rust-v0.174.0 schema, and the feature names listed under CDX-CFG-011; a pin below 0.174.0 still reports them. On the JSON and YAML path the root `code_mode`, `responses` and `rollout_trace` tables (in the schema from rust-v0.171.0) are accepted as well. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/core/config.schema.json).
**0.175 schema refresh**: Accept `tui.max_conversation_width` and the feature names listed under CDX-CFG-011, added by the tagged rust-v0.175.0 schema. A pin below 0.175.0 still reports them. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.175.0/codex-rs/core/config.schema.json).
**Requirement**: Codex config keys SHOULD match the official schema at top-level and known nested sections (`features`, `tui`, `shell_environment_policy`, `mcp_servers`, `apps`)
**Detection**: Parse `.codex/config.toml|json|yaml`, compare observed keys against allowlists, and report unknown keys
Codex 0.173.0 adds `features.daemon_updates` and removes `features.hosted_search_policy`. Pins from 0.168.0 through 0.172.0 accept `hosted_search_policy`.
**Fix**: No auto-fix (remove or rename unsupported fields)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-007"></a>
### CDX-CFG-007 [MEDIUM] Full Access Sandbox Posture
**Requirement**: A Codex config SHOULD NOT remove the sandbox outside a controlled environment: "`danger-full-access`: The agent runs without sandbox restrictions. This removes the filesystem and network boundaries and should be used only when you want the agent to act with full access." and "Use `danger-full-access` only in a controlled environment (for example, an isolated CI runner or container)." Combined with `approval_policy = "never"` the agents page marks the posture "No sandbox; no approvals _(not recommended)_".
**Detection**: Warning on `sandbox_mode = "danger-full-access"` or `default_permissions = ":danger-full-access"`, at the key; the message names the no-approvals combination when `approval_policy = "never"`. `notice.hide_full_access_warning` no longer suppresses the rule: the config reference defines it as "Track acknowledgement of the full access warning prompt.", UI state rather than an author acknowledgment. Use agnix disable comments or config for intentional CI configs.
**Fix**: No auto-fix (use workspace-write or a permission profile)
**Source**: learn.chatgpt.com/docs/sandboxing, learn.chatgpt.com/docs/agent-approvals-security, learn.chatgpt.com/docs/non-interactive-mode, learn.chatgpt.com/docs/config-file/config-reference

<a id="cdx-cfg-008"></a>
### CDX-CFG-008 [HIGH] Invalid shell_environment_policy Value
**Requirement**: `shell_environment_policy.inherit` MUST be one of `core|all|none`; `filters` MUST map patterns to `include|exclude` and MUST NOT coexist with legacy `exclude` or `include_only`
**Detection**: Parse config and validate shell environment inheritance, filter actions, and mutually exclusive fields
**Fix**: No auto-fix (set to a supported value)
**Source**: developers.openai.com/codex/config-reference, github.com/openai/codex (codex-rs/core/config.schema.json @ rust-v0.146.0)

<a id="cdx-cfg-009"></a>
### CDX-CFG-009 [HIGH] Invalid MCP Server Structure in Codex Config
**Requirement**: Each `mcp_servers.<name>` entry MUST be an object and MUST define at least one transport (`command` or `url`)
**Detection**: Parse config and validate `mcp_servers` object shape and per-server transport presence
**Fix**: No auto-fix (add `command` or `url`, or fix object shape)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-010"></a>
### CDX-CFG-010 [HIGH] Hardcoded Secret in Codex Config
**Requirement**: Codex config MUST NOT hardcode credentials (API keys/tokens/secrets/passwords)
**Detection**: Scan config string values, those in arrays such as `args` included, and key names for hardcoded secret patterns while allowing environment variable references. An `sk-` key is a word of 20 or more characters that starts with `sk-`, so `task-instructions.md` is not one. In `config.toml`, the `[mcp_servers.<name>]` secrets MCP-018 or MCP-028 report (`env`, `http_headers`, `bearer_token`) are left to them, so they are reported once.
**Fix**: No auto-fix (replace with environment variable references)
**Source**: developers.openai.com/codex/config-reference

<a id="cdx-cfg-011"></a>
### CDX-CFG-011 [MEDIUM] Invalid Feature Flag Name or Shape
The [tagged schemas](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/core/config.schema.json) add these boolean flags. Earlier pins still report them:

- 0.176.0: `code_mode_schema_composition`, `compress_skill_paths`, `config_tools`, `defer_async_user_messaging`, `defer_environment_context`, `defer_goal_tools`, `guardian_audio_transcription`, `hide_model_catalog_in_context`, `model_catalog_lookup`, `omit_tool_namespace_descriptions`, `tui_dots`.
- 0.177.0: `defer_current_time_tool`.
- 0.178.0: `chatgpt_account_switching`, `host_skills_read`, `pathless_host_skills`, `prefer_search_mcp`, `reuse_executor_config_for_mcp`.
- 0.180.0: `mcp_direct_call_mixed_output`, `rollout_image_blobs`. This schema removes `incremental_tools_legacy_gcp`, so the flag is known only with a pin below 0.180.0.

**0.154 schema refresh**: Accept `reasoning_effort_override`, `unified_exec_tty`, `windows_sandbox_service`, and `worktrees`. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.154.0/codex-rs/core/config.schema.json).
**0.165 schema refresh**: Accept `guardian_recorded_items`, `guardianv3`, `prediction_preserve_parent_tools` and `tui_multi_backend` in TOML, JSON and YAML configs. `guardianv3` accepts the tagged schema's boolean or `{ enabled: boolean }` form.
**0.167 schema refresh**: Accept the nine `[features]` flags added by the tagged rust-v0.167.0 through rust-v0.167.2 schemas and never named in release notes: `apps_early_resource_discovery`, `code_mode_host_output_truncation`, `gcp_setup_wizard`, `incremental_exec_tools`, `incremental_tools_legacy`, `incremental_tools_legacy_gcp` (the rust-v0.167.2 flat-bool opt-out from incremental tool updates on Google Cloud Vertex AI), `interrupt_on_cancel`, `suppress_model_change_announcements` and `tui_extensions_statusline`. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.167.2/codex-rs/core/config.schema.json).
**0.169 schema refresh**: Accept the twelve `[features]` flags added across the tagged rust-v0.168.0 and rust-v0.169.0 schemas: rust-v0.168.0 adds `agent_message_board_mcp`, `async_compaction_root_only`, `cli_resume_account_check`, `command_sessions_world_state`, `guardian_denial_reconsideration`, `guardian_include_additional_context`, `hosted_search_policy`, `image_generation_animation` and `tui_workspace`, and removes both `incremental_tools_legacy` names; rust-v0.169.0 adds `daybreak_program_propagation`, `gateway_setup_wizard`, `mcp_lazy_stdio_startup` and restores both `incremental_tools_legacy` names, so the net allowlist keeps them. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.169.0/codex-rs/core/config.schema.json).
**0.171 schema refresh**: Accept the nine `[features]` flags added by the tagged rust-v0.170.0 and rust-v0.171.0 schemas, none named in release notes: rust-v0.170.0 adds `multi_environment_mcp`; rust-v0.171.0 adds `catalog_apps_instructions`, `file_backed_tool_audio`, `guardian_nested_approval_context`, `mcp_shared_repl_cwd`, `per_environment_context`, `restored_history_prewarm`, `safe_image_decoder` and `utc_environment_date`. Diffed against the rust-v0.169.0 set pinned on 2026-11-15. Sources: [rust-v0.170.0 schema](https://github.com/openai/codex/blob/rust-v0.170.0/codex-rs/core/config.schema.json), [rust-v0.171.0 schema](https://github.com/openai/codex/blob/rust-v0.171.0/codex-rs/core/config.schema.json).
**0.172 schema refresh**: Accept the two `[features]` flags added by the tagged rust-v0.172.0 schema and not named in release notes: `connector_tool_result_passthrough` and `realtime_frames_local`. The same release deprecates `code_mode_host_grpc` ("Code Mode now uses gRPC for all host connections. The `code_mode_host_grpc` setting is deprecated"); the key stays in the schema, so it remains accepted. Diffed against the rust-v0.171.0 set pinned on 2026-11-20. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/config.schema.json).
**0.174 schema refresh**: Accept the seven `[features]` flags added by the tagged rust-v0.174.0 schema and not named in release notes: `code_mode_all_tools_schema`, `code_mode_mcp_result_dedup`, `compact_filesystem_context`, `defer_image_generation`, `guardian_native_action_framing`, `statsig_gates` and `web_search_indexed_default`. A pin below 0.174.0 still reports them. The same schema lets `send_message_to_user_async` be a table (`root_agent`, `subagents`, `direct_only`) as well as a boolean; only the key name is checked, so both forms pass. Diffed against the rust-v0.173.0 set pinned on 2026-12-02. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/core/config.schema.json).
**0.175 schema refresh**: Accept `pets`, `pets_creation` and `mcp_refresh_reason_telemetry`, added by the tagged rust-v0.175.0 schema. A pin below 0.175.0 still reports them. Diffed against the rust-v0.174.0 set. Source: [tagged configuration schema](https://github.com/openai/codex/blob/rust-v0.175.0/codex-rs/core/config.schema.json).
**Requirement**: Keys under `[features]` SHOULD use known Codex feature flag names; `non_prefixed_mcp_tool_names` MUST be a boolean or an object with optional boolean `enabled` and string-array `server_names`
**Detection**: Parse config, report unknown keys under `features`, and validate the structured `non_prefixed_mcp_tool_names` value
The 0.173.0 feature schema recognizes `daemon_updates` and retires `hosted_search_policy`, which was supported from 0.168.0 through 0.172.0.
**Fix**: No auto-fix (remove unsupported flags or rename)
**Source**: developers.openai.com/codex/config-reference, github.com/openai/codex (codex-rs/core/config.schema.json @ rust-v0.146.0)

<a id="cdx-cfg-012"></a>
### CDX-CFG-012 [HIGH] Invalid cli_auth_credentials_store Value
**Requirement**: `cli_auth_credentials_store` MUST be one of `file|keyring|auto|ephemeral`
**Detection**: Parse config and validate `cli_auth_credentials_store` enum values
**Fix**: No auto-fix (set to a supported value)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-ag-001"></a>
### CDX-AG-001 [HIGH] Empty AGENTS.md for Codex
**Requirement**: AGENTS.md used by Codex MUST contain actionable project guidance: "Ensure instruction files contain content; Codex ignores empty files."
**Detection**: For `AGENTS.md` and `AGENTS.override.md` (the names Codex discovers; `AGENTS.local.md` is not one of them), flag files where `content.trim().is_empty()`
**Fix**: No auto-fix (add repository-specific instructions)
**Source**: learn.chatgpt.com/docs/agent-configuration/agents-md

<a id="cdx-ag-002"></a>
### CDX-AG-002 [MEDIUM] Secrets in AGENTS.md for Codex
**Requirement**: AGENTS.md SHOULD NOT include hardcoded credentials or tokens. Codex documents AGENTS.md as project guidance "that travels with your repository", so anything in it is shared with everyone who clones the repository. Codex itself does not reject such a file (formerly HIGH/MUST).
**Detection**: Scan AGENTS.md and AGENTS.override.md lines for secret markers/prefixes and credential-like assignments
**Fix**: No auto-fix (remove secrets and use environment variables)
**Source**: learn.chatgpt.com/docs/customization/overview, learn.chatgpt.com/docs/agent-configuration/agents-md

<a id="cdx-ag-003"></a>
### CDX-AG-003 [LOW] Generic AGENTS.md Guidance for Codex
**Requirement**: AGENTS.md SHOULD provide specific, actionable repo guidance instead of vague rules: "Keep it practical. A short, accurate AGENTS.md is more useful than a long file full of vague rules." The vague-rule phrases (follow best practices or coding standards, write clean code, keep code clean, be careful, use common sense) are an agnix heuristic; Codex publishes no list. The rule no longer reuses the Claude memory list of model-behavior phrases such as "be helpful" or "think step by step".
**Detection**: A short file (under 120 characters) with a vague-rule phrase and no inline code, paths or flags. Info level.
**Fix**: No auto-fix (replace vague rules with concrete repository guidance)
**Source**: learn.chatgpt.com/guides/best-practices

<a id="cdx-app-001"></a>
### CDX-APP-001 [HIGH] Invalid Tool Approval Mode
**Requirement**: Tool approval modes MUST be valid: "Supported values are `auto`, `prompt`, `writes`, and `approve`. The `writes` mode prompts for tools that aren't marked read-only." (schema `AppToolApproval`). `writes` was formerly rejected.
**Detection**: `default_tools_approval_mode` and `tools.<tool>.approval_mode` under `apps.<id>`, `apps._default`, `mcp_servers.<id>` and `plugins.<plugin>.mcp_servers.<id>`; reported at the value
**Fix**: No auto-fix (set to a supported value)
**Source**: learn.chatgpt.com/docs/extend/mcp, learn.chatgpt.com/docs/config-file/config-reference, learn.chatgpt.com/docs/config-schema.json

<a id="cdx-cfg-014"></a>
### CDX-CFG-014 [MEDIUM] Invalid model Value
**Requirement**: `model` SHOULD be a string
**Detection**: Parse config and verify `model` is a string type
**Fix**: No auto-fix (set to a valid model name string)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-015"></a>
### CDX-CFG-015 [HIGH] Invalid model_provider Value
**Requirement**: `model_provider` MUST be a string
**Detection**: Parse config and verify `model_provider` is a string type
**Fix**: No auto-fix (set to a valid provider string)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-016"></a>
### CDX-CFG-016 [MEDIUM] Invalid model_reasoning_summary Value
**Requirement**: `model_reasoning_summary` SHOULD be one of `auto|always|none|concise|detailed`
**Detection**: Parse config and validate `model_reasoning_summary` enum values
**Fix**: No auto-fix (set to a supported value)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-017"></a>
### CDX-CFG-017 [MEDIUM] Invalid history Configuration
**Requirement**: `history` SHOULD be a TOML table (object)
**Detection**: Parse config and verify `history` is an object type
**Fix**: No auto-fix (configure as a TOML table)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-018"></a>
### CDX-CFG-018 [MEDIUM] Invalid tui Configuration
**Requirement**: `tui` SHOULD be a TOML table (object)
**Detection**: Parse config and verify `tui` is an object type
**Fix**: No auto-fix (configure as a TOML table)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-019"></a>
### CDX-CFG-019 [MEDIUM] Invalid file_opener Value
**Requirement**: `file_opener` SHOULD be a string
**Detection**: Parse config and verify `file_opener` is a string type
**Fix**: No auto-fix (set to a valid opener string)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-020"></a>
### CDX-CFG-020 [HIGH] Invalid MCP OAuth Config
**Requirement**: `mcp_oauth_credentials_store` MUST be `file`, `keyring`, `auto`, or (from [0.176.0](https://github.com/openai/codex/blob/rust-v0.176.0/codex-rs/core/config.schema.json)) `disabled`. `ephemeral` is a CLI auth store, not an MCP OAuth store.
**Detection**: Parse config and validate `mcp_oauth_credentials_store` enum values
**Fix**: No auto-fix (set to a supported value)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-021"></a>
### CDX-CFG-021 [MEDIUM] Invalid model_context_window Value
**Requirement**: `model_context_window` SHOULD be a positive integer
**Detection**: Parse config and verify value is a positive integer
**Fix**: No auto-fix (set to a valid positive integer)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-022"></a>
### CDX-CFG-022 [MEDIUM] Invalid model_auto_compact_token_limit Value
**Requirement**: `model_auto_compact_token_limit` SHOULD be a positive integer
**Detection**: Parse config and verify value is a positive integer
**Fix**: No auto-fix (set to a valid positive integer)
**Source**: developers.openai.com/codex/config-reference, developers.openai.com/codex/config-schema.json

<a id="cdx-cfg-023"></a>
### CDX-CFG-023 [MEDIUM] Invalid Approval Policy Sub-field
**Requirement**: Keys inside `approval_policy.granular` SHOULD be recognized: `sandbox_approval`, `rules`, `mcp_elicitations`, `request_permissions`, and `skill_approval`. Unknown keys are advisory because the upstream granular schema does not forbid additional properties.
**Detection**: Warn on unknown keys in the nested object, not the outer `approval_policy` wrapper. CDX-CFG-001 validates required fields and boolean types.
**Fix**: No auto-fix - review and manually remove or rename the unknown key.
**Source**: github.com/openai/codex/blob/rust-v0.163.0/codex-rs/core/config.schema.json, github.com/openai/codex/blob/main/codex-rs/core/config.schema.json

<a id="cdx-cfg-024"></a>
### CDX-CFG-024 [MEDIUM] Invalid Approvals Reviewer Value
**Requirement**: `approvals_reviewer`, `apps.<app_id>.approvals_reviewer`, `apps.<app_id>.tools.<tool_id>.approvals_reviewer`, and `apps._default.approvals_reviewer` SHOULD be one of `user|auto_review|guardian_subagent`
**Detection**: Parse config and validate top-level, app-level, app-tool and app-default `approvals_reviewer` enum values (app-tool since rust-v0.172.0)
**Fix**: Manual
**Source**: github.com/openai/codex (codex-rs/core/config.schema.json @ rust-v0.137.0, rust-v0.140.0 and rust-v0.172.0)

<a id="cdx-cfg-025"></a>
### CDX-CFG-025 [MEDIUM] Invalid Service Tier Value
**Requirement**: service_tier SHOULD be "flex" or "fast"
**Detection**: Check enum value
**Fix**: Manual
**Source**: learn.chatgpt.com/docs/config-file/config-reference, learn.chatgpt.com/docs/config-schema.json

<a id="cdx-cfg-026"></a>
### CDX-CFG-026 [LOW] Unknown Permission Profile Network Key
**Requirement**: Keys of a permission profile's `[permissions.<name>.network]` table SHOULD be ones Codex defines (`NetworkToml`, `additionalProperties: false`): `enabled`, `domains`, `unix_sockets`, `proxy_url`, `enable_socks5`, `socks_url`, `enable_socks5_udp`, `allow_upstream_proxy`, `allow_local_binding`, `dangerously_allow_non_loopback_proxy`, `dangerously_allow_all_unix_sockets`, `mode`, `mitm`, `transparent_tcp` (in the tagged schema from rust-v0.171.0)
**Detection**: For each `[permissions.<name>]` profile, report unknown keys of its `network` table at the key. A bare `[permissions.network]` is a profile named `network`, not a network table (the rule formerly checked that table against an older key list).
**Fix**: Manual
**Source**: learn.chatgpt.com/docs/permissions, learn.chatgpt.com/docs/config-schema.json, github.com/openai/codex (codex-rs/core/config.schema.json @ rust-v0.174.0)

<a id="cdx-cfg-027"></a>
### CDX-CFG-027 [LOW] Invalid Windows Sandbox Value
**Requirement**: windows.sandbox SHOULD be "elevated", "unelevated" or "mxc" (the `WindowsSandboxModeToml` enum; the configuration reference gives the type as `mxc | elevated | unelevated`)
**Detection**: Check enum value
**Fix**: Manual
**Source**: github.com/openai/codex (codex-rs/core/config.schema.json @ rust-v0.174.0), learn.chatgpt.com/docs/config-file/config-reference

<a id="cdx-cfg-028"></a>
### CDX-CFG-028 [HIGH] Unsupported Inline MCP bearer_token Field
**Requirement**: `mcp_servers.<name>.bearer_token` inline field MUST NOT be used - Codex runtime rejects it and requires `bearer_token_env_var` to reference an environment variable instead
**Detection**: Walk `mcp_servers.*` tables in config.toml; error when any table contains a `bearer_token` key
**Fix**: Manual - rewrite as `bearer_token_env_var = "MY_ENV_VAR"` and set the token in the named env var (keeps secret out of the config file)
**Source**: openai/codex#19294 (removed from schema in rust-v0.125.0), openai/codex#19275 (original bug)

<a id="cdx-cfg-029"></a>
### CDX-CFG-029 [HIGH] Invalid Agent Concurrency Limit
**Requirement**: `agents.max_concurrent_threads_per_session` and its `agents.max_threads` compatibility alias MUST be positive integers when present and MUST NOT both be set. Codex 0.145 applies either form to both multi-agent backends and rejects zero, negative, fractional, non-numeric, or duplicate values.
**Detection**: Parse Codex config files; inspect both `[agents]` concurrency-limit keys and emit an error for any value that is not an integer of 1 or greater or when both the current name and compatibility alias are present. A positive `agents.max_threads` value alongside `multi_agent_v2` is valid in Codex 0.145 and is not flagged.
**Fix**: Manual - keep one field set to an integer of 1 or greater; prefer `max_concurrent_threads_per_session` for new configuration, while `max_threads` remains supported as an alias.
**Source**: github.com/openai/codex/releases/tag/rust-v0.145.0, github.com/openai/codex/pull/33550, github.com/openai/codex/blob/rust-v0.145.0/codex-rs/config/src/config_toml.rs

<a id="cdx-cfg-030"></a>
### CDX-CFG-030 [MEDIUM] Invalid web_search Mode
**Requirement**: `web_search` in `.codex/config.toml` / `.json` / `.yaml` MUST be one of `"disabled"`, `"cached"`, `"indexed"`, or `"live"` when present. Codex CLI `rust-v0.142.0` added the `"indexed"` mode alongside the existing modes.
**Detection**: Parse Codex config files and validate the top-level `web_search` string enum. Case-sensitive. `null` values and absent keys are not flagged.
**Fix**: Manual - set `web_search` to `"disabled"`, `"cached"`, `"indexed"`, or `"live"`.
**Source**: github.com/openai/codex/releases/tag/rust-v0.142.0, github.com/openai/codex/blob/rust-v0.142.0/codex-rs/protocol/src/config_types.rs

<a id="cdx-cfg-031"></a>
### CDX-CFG-031 [MEDIUM] Invalid skills.max_context_tokens
**Requirement**: `skills.max_context_tokens` MUST be a positive integer ("integer (positive)"); "Explicit values are capped at `10000` tokens."
**Detection**: Warning for a non-integer or non-positive value; info for a value above 10000, which Codex caps
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/config-file/config-reference, learn.chatgpt.com/docs/build-skills, learn.chatgpt.com/docs/config-schema.json

<a id="cdx-cfg-032"></a>
### CDX-CFG-032 [MEDIUM] Key Ignored in Project Config
**Requirement**: A project `.codex/config.toml` MUST NOT rely on keys Codex reads only from user config: "Codex ignores the following keys in project-local `.codex/config.toml` and prints a startup warning when it sees them: `openai_base_url`, `chatgpt_base_url`, `apps_mcp_product_sku`, `model_provider`, `model_providers`, `notify`, `profile`, `profiles`, `experimental_realtime_ws_base_url`, and `otel`."
**Detection**: Warning at each of those top-level keys in a `.codex/config.toml` outside the Codex home (`$CODEX_HOME`, else `~/.codex`). `profile` and `profiles` are left to CDX-APP-003 while it is enabled. Not reported when no home directory is known.
**Fix**: No auto-fix (move the key to `~/.codex/config.toml`)
**Source**: learn.chatgpt.com/docs/config-file/config-advanced

<a id="cdx-cfg-033"></a>
### CDX-CFG-033 [MEDIUM] Permission Profile Shadowed by Legacy Sandbox Settings
**Requirement**: A config MUST NOT mix permission profiles with the older sandbox settings: "Configure either `default_permissions` and `[permissions]`, or `sandbox_mode` / `sandbox_workspace_write`, but not both. If `sandbox_mode` appears in any loaded config file, you pass `--sandbox`, or the selected config profile sets `sandbox_mode`, Codex uses those older sandbox settings instead of `default_permissions`."
**Detection**: Warning at `default_permissions` (or `[permissions]`) when the same file sets `sandbox_mode` or `[sandbox_workspace_write]`; the message says the profile is ignored when `sandbox_mode` is set. Settings split across user and project layers are not visible to a single-file check.
**Fix**: No auto-fix (choose one system)
**Source**: learn.chatgpt.com/docs/permissions, learn.chatgpt.com/docs/config-file/config-reference

<a id="cdx-cfg-034"></a>
### CDX-CFG-034 [MEDIUM] Profile Domain Rules Without Network Proxy
**Requirement**: Domain rules of a permission profile SHOULD be backed by the network proxy: "A profile's `network.enabled = true` permits command network access, but it does not start the network proxy. To enforce profile domain rules, also set `features.network_proxy = true` in `config.toml`, or use enabled, administrator-managed `[experimental_network]` requirements. Without an active proxy, profile domain rules do not restrict direct network access."
**Detection**: Warning at `[permissions.<name>.network.domains]` when that profile sets `network.enabled = true`, has domain rules, and the same file does not enable `features.network_proxy`. Managed requirements can start the proxy, which agnix cannot see, so this is a warning.
**Fix**: No auto-fix (set `features.network_proxy = true`)
**Source**: learn.chatgpt.com/docs/permissions

<a id="cdx-cfg-035"></a>
### CDX-CFG-035 [HIGH] Invalid Permission Profile Inheritance
**Requirement**: `extends` MUST name a profile Codex accepts: "A profile can extend `:read-only`, `:workspace`, or another named profile. It cannot extend `:danger-full-access`; Codex also rejects unknown parents and inheritance cycles." `default_permissions` "must match a profile under `[permissions]` or a built-in such as `:workspace`".
**Detection**: Error at `permissions.<name>.extends` for `:danger-full-access`, an unknown `:`-prefixed built-in, or a cycle among the profiles in the file; error at `default_permissions` for an unknown `:`-prefixed built-in. Names without `:` may be defined in another config layer and are not reported as unknown.
**Fix**: [AUTO-FIX, unsafe] Replace an unknown `default_permissions` built-in with the closest one (`:workspaces` to `:workspace`); unsafe because Codex then applies that profile. The edit is made on the top-level value where the TOML parser has it, when it is written as one quoted string
**Source**: learn.chatgpt.com/docs/permissions

<a id="cdx-cfg-036"></a>
### CDX-CFG-036 [HIGH] Invalid MCP Header Helper Environment Grant
**Requirement**: A non-empty `mcp_servers.<name>.http_headers_helper_env_vars` list MUST sit in user or administrator config, in an entry that also sets a string `url` and an absolute `http_headers_helper` path, and every name MUST be a non-empty string without `=` or NUL. The published schema says: "Extra host environment variables to pass to the helper. A nonempty list requires the URL and absolute helper path in the same user or administrator entry. Set an empty list to clear an inherited grant." Codex 0.174.0 checks this in every enabled config layer before the layers merge (`validate_http_headers_helper_grants`, called from `validate_enabled_config_layers`), and each failure is a configuration load error: "requires user or administrator config", "requires a URL and an absolute helper path in the same entry", "must be a list of valid environment variable names". An empty list is exempt from all three.
**Detection**: For each `mcp_servers.<name>` entry whose `http_headers_helper_env_vars` is present and not an empty list. When the file looks like a project config (a Codex config outside the Codex home, the same test as CDX-CFG-032): one warning at the list, saying that Codex refuses the grant if it loads this file as a project layer. It is a warning because the location is a guess: a user config kept in a dotfiles repository and linked into the Codex home sits outside the home too. In every file: error at the list when `url` is missing or not a string; error at the list when `http_headers_helper` is missing or not a string, or at `http_headers_helper` when its value is not an absolute path; error at each list entry that is not a string, is empty, or contains `=` or NUL; error at the list when it is not a list. Codex asks `Path::is_absolute` on the machine that loads the config, so a Unix absolute path (`/usr/local/bin/helper`), a Windows drive path (`C:\tools\helper.exe`) and a UNC path are all accepted; `./helper`, `~/bin/helper` and a bare command name are reported. A `codex` pin that names only releases before 0.174.0 (`0.173.0`, or the release line `0.173`) skips the rule, because older releases do not read the key (CDX-CFG-006 reports it there); `0.174`, `0` and an unreadable pin such as `latest` can name 0.174.0 or later and keep it.
**Fix**: No auto-fix
**Source**: github.com/openai/codex (codex-rs/config/src/mcp_header_helper.rs, mcp_header_helper_tests.rs and state.rs @ rust-v0.174.0), learn.chatgpt.com/docs/config-schema.json

<a id="cdx-ag-005"></a>
### CDX-AG-005 [MEDIUM] AGENTS.md References Missing File
**Requirement**: File references in AGENTS.md SHOULD point to existing files. Codex advises keeping AGENTS.md concise and referencing "task-specific markdown files"; a reference to a missing file sends the agent to a file that is not there. Codex has no import mechanism, so references are plain text for the model. The path-shape filter is an agnix heuristic.
**Detection**: Extract backtick-quoted relative file paths (with a directory part and a plain extension) outside fenced code and check existence relative to the file and the project root; one diagnostic per file
**Fix**: No auto-fix (fix reference or create missing file)
**Source**: learn.chatgpt.com/guides/best-practices

<a id="cdx-ag-006"></a>
### CDX-AG-006 [LOW] AGENTS.md Missing Project Context
**Requirement**: AGENTS.md SHOULD include project-specific structure. Codex: "A good AGENTS.md covers:" repo layout, how to run the project, build/test/lint commands, conventions, constraints and how to verify work.
**Detection**: Check for presence of headings, backtick commands, and file paths
**Fix**: No auto-fix (add project-specific content)
**Source**: learn.chatgpt.com/guides/best-practices

<a id="cdx-ag-008"></a>
### CDX-AG-008 [LOW] AGENTS.md Shadowed by AGENTS.override.md
**Requirement**: An AGENTS.md next to an AGENTS.override.md is not read by Codex: "In each directory along the path, it checks for `AGENTS.override.md`, then `AGENTS.md`, then any fallback names in `project_doc_fallback_filenames`. Codex includes at most one file per directory." Other tools still read that AGENTS.md, so the two files SHOULD be kept deliberately. Committed nested overrides are a documented team pattern ("Add overrides in nested directories when specific teams need different rules"), so this is informational.
**Detection**: Info on an `AGENTS.md` whose directory also has `AGENTS.override.md`
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/agent-configuration/agents-md

<a id="cdx-ag-009"></a>
### CDX-AG-009 [MEDIUM] AGENTS.md Exceeds Codex project_doc_max_bytes
**Requirement**: A Codex instruction file SHOULD fit the instruction budget: "Codex skips empty files and stops adding files once the combined size reaches the limit defined by `project_doc_max_bytes` (32 KiB by default). ... Raise the limit or split instructions across nested directories when you hit the cap." Codex has no import mechanism, so the fix is nesting or a higher limit.
**Detection**: Warning on an `AGENTS.md` or `AGENTS.override.md` over 32768 bytes. An `AGENTS.md` next to an `AGENTS.override.md` is not checked, since Codex never reads it. Codex-family twin of XP-007 with the Codex fix text.
**Fix**: No auto-fix (move guidance into nested AGENTS.md files or raise `project_doc_max_bytes`)
**Source**: learn.chatgpt.com/docs/agent-configuration/agents-md

<a id="cdx-ag-010"></a>
### CDX-AG-010 [MEDIUM] Codex Instruction Chain Exceeds project_doc_max_bytes
**Requirement**: The combined instruction chain SHOULD fit `project_doc_max_bytes`: Codex "stops adding files once the combined size reaches the limit" (32 KiB by default), walking from the project root to the working directory with at most one file per directory (`AGENTS.override.md`, then `AGENTS.md`).
**Detection**: Project-level: one chain per leaf directory; a chain over 32768 bytes is reported once, on its largest file. A chain of one file, or a chain whose largest file is over 32768 bytes by itself, is left to CDX-AG-009, which reports that file. Fallback names from the user's Codex config are not visible, so the check can under-report. Codex-family twin of XP-009.
**Fix**: No auto-fix (trim the largest file, nest guidance deeper, or raise `project_doc_max_bytes`)
**Source**: learn.chatgpt.com/docs/agent-configuration/agents-md

<a id="cdx-app-002"></a>
### CDX-APP-002 [MEDIUM] Invalid skills Configuration
**Requirement**: `skills` SHOULD be a TOML table (object)
**Detection**: Parse config and verify `skills` is an object type
**Fix**: No auto-fix (configure as a TOML table)
**Source**: learn.chatgpt.com/docs/config-file/config-reference, learn.chatgpt.com/docs/config-schema.json

<a id="cdx-app-003"></a>
### CDX-APP-003 [MEDIUM] Removed Profile Selector or Profiles Table
**Requirement**: Codex configs MUST NOT rely on in-file profiles: "In Codex 0.134.0 and later, `--profile` no longer reads `[profiles.profile-name]` from `config.toml`, and the top-level `profile = "profile-name"` selector is no longer supported." Profiles are separate `~/.codex/<name>.config.toml` files selected with `--profile <name>`. The rule formerly checked only that `profile` was a string.
**Detection**: Warning at a top-level `profile` key or a `[profiles]` table in any Codex config. No version gating: Codex 0.134.0 is older than the releases agnix tracks.
**Fix**: No auto-fix (move each profile to `~/.codex/<name>.config.toml`)
**Source**: learn.chatgpt.com/docs/config-file/config-advanced

### Codex Plugin Rules (CDX-PL)

<a id="cdx-pl-001"></a>
### CDX-PL-001 [HIGH] Codex Plugin Manifest Location or Agent Plugins Schema
**Requirement**: Legacy plugin.json MUST be in `.codex-plugin/`; root Agent Plugins manifests MUST declare the supported `https://agent-plugins.org/schemas/1.0.0/plugin.schema.json` schema
**Detection**: Check the legacy parent directory or the root manifest `$schema` discriminator
**Fix**: Move a legacy manifest to `.codex-plugin/plugin.json` or use a supported Agent Plugins schema
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/agent_plugin_manifest.rs @ rust-v0.146.0), agent-plugins.org/schemas/1.0.0/plugin.schema.json

<a id="cdx-pl-002"></a>
### CDX-PL-002 [HIGH] Invalid Plugin Manifest
**Requirement**: Plugin manifests MUST contain valid JSON; Agent Plugins 1.0 metadata MUST use the required field types accepted by Codex
**Detection**: Parse as JSON, then validate Agent Plugins string metadata, author fields, keywords, and Codex extension `apps`/`interface` types
**Fix**: Correct the JSON syntax or field type
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs, agent_plugin_manifest.rs @ rust-v0.146.0), agent-plugins.org/schemas/1.0.0/plugin.schema.json

<a id="cdx-pl-003"></a>
### CDX-PL-003 [HIGH] Missing or Empty Plugin Name
**Requirement**: Plugin manifest MUST have a non-empty string `name` field; Agent Plugins 1.0 requires it
**Detection**: Check `name` field is present and non-empty after trimming
**Fix**: Auto-fix (unsafe) - set an empty `name` to the placeholder `my-codex-plugin`. The edit is made on the top-level `name` where the parsed manifest has it, when it is an empty or blank string (also next to an `author.name`): a manifest with no `name`, or with a `name` that is not a string, gets no edit
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-004"></a>
### CDX-PL-004 [HIGH] Invalid Plugin Name Characters
**Requirement**: Codex 0.147+ plugin `name` MUST contain only ASCII alphanumeric characters, dots, hyphens, and underscores. Dots MUST separate non-empty segments, so names cannot start or end with a dot or contain `..`.
**Detection**: Validate the name against Codex's path-safe plugin segment rules
**Fix**: No auto-fix (rename to a valid plugin name)
**Source**: github.com/openai/codex (codex-rs/plugin/src/plugin_id.rs @ rust-v0.147.0)

<a id="cdx-pl-005"></a>
### CDX-PL-005 [HIGH] Component Path Missing ./ Prefix
**Requirement**: Component `path` values MUST start with `./`, including `apps` and path-form `hooks` in `extensions.com.openai`
**Detection**: Check that each component path begins with `./`
**Fix**: Auto-fix (safe) - prepend `./` to the path
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-006"></a>
### CDX-PL-006 [HIGH] Component Path Directory Traversal
**Requirement**: Component `path` MUST NOT contain `..` segments
**Detection**: Check for `..` in normalized path components
**Fix**: No auto-fix (restructure paths to stay within plugin directory)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-007"></a>
### CDX-PL-007 [HIGH] Component Path Empty Relative
**Requirement**: Component `path` MUST reference a file, not just `./`
**Detection**: Check that path has content beyond the `./` prefix
**Fix**: No auto-fix (provide a specific file path)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-008"></a>
### CDX-PL-008 [MEDIUM] Too Many Default Prompts
**Requirement**: `default_prompts` array MUST NOT exceed the maximum entry count
**Detection**: Count entries in `default_prompts` array
**Fix**: No auto-fix (remove excess prompts)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-009"></a>
### CDX-PL-009 [MEDIUM] Default Prompt Too Long
**Requirement**: Each entry in `default_prompts` MUST NOT exceed the maximum character length
**Detection**: Check string length of each prompt entry
**Fix**: No auto-fix (shorten prompt text)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-010"></a>
### CDX-PL-010 [MEDIUM] Empty Default Prompt Entry
**Requirement**: Entries in `default_prompts` SHOULD NOT be empty or whitespace-only
**Detection**: Check each prompt entry is non-empty after trimming
**Fix**: No auto-fix (remove empty entries or add content)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-011"></a>
### CDX-PL-011 [MEDIUM] Invalid Interface URL
**Requirement**: URL fields within `interface` (websiteUrl, privacyPolicyUrl, termsOfServiceUrl) SHOULD contain valid http/https URLs
**Detection**: Validate URL format of each URL field in the `interface` object
**Fix**: No auto-fix (provide a valid URL)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-012"></a>
### CDX-PL-012 [MEDIUM] Invalid Asset Path
**Requirement**: Asset paths in `interface` (composerIcon, logo, screenshots) MUST start with `./` and MUST NOT contain directory traversal
**Detection**: Validate each asset path for `./` prefix and absence of `..`
**Fix**: No auto-fix
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-013"></a>
### CDX-PL-013 [LOW] Invalid Hooks Value
**Requirement**: Plugin manifest `hooks` MUST be a relative path string, string array, inline hooks object, or inline hooks object array
**Detection**: Validate the `hooks` shape in legacy manifests and Agent Plugins `extensions.com.openai`; path forms also receive CDX-PL-005/006/007 validation
**Fix**: No auto-fix (use one of the supported hooks forms)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs, agent_plugin_manifest.rs @ rust-v0.146.0)

<a id="cdx-pl-014"></a>
### CDX-PL-014 [LOW] Missing Required Codex-Format Package Field
**Requirement**: A Codex-format manifest (`.codex-plugin/plugin.json` with no portable root manifest) MUST define the fields the Codex format requires before it is uploaded: "`description` | Required for Codex; optional for Agent Plugins | Package summary, at most 4000 characters.", likewise `version` and `author` (`author.name`) and `interface`; "Codex package validation requires both" `logo` and `composerIcon`. Upload validation enforces this ("If validation fails, correct the reported package errors and upload again"); locally installed plugins load without these fields, so the rule is informational.
**Detection**: Info listing the missing fields among `version`, `description`, `author.name`, `interface`, `interface.composerIcon`, `interface.logo`. Not reported for a compatibility overlay next to a portable root `plugin.json`. A `description` over 4,000 characters is a warning in both formats.
**Fix**: No auto-fix
**Source**: developers.openai.com/plugins/deploy/submission, developers.openai.com/plugins/build/plugins

<a id="cdx-pl-015"></a>
### CDX-PL-015 [MEDIUM] Invalid Skills Path Type
**Requirement**: Plugin manifest `skills` SHOULD be a string path; Codex ignores malformed values with a warning
**Detection**: Check that `skills`, when present, is a JSON string
**Fix**: No auto-fix (set `skills` to a relative path string such as `./skills`, or remove the field)
**Source**: github.com/openai/codex (codex-rs/core-plugins/src/manifest.rs @ rust-v0.137.0)

<a id="cdx-pl-016"></a>
### CDX-PL-016 [MEDIUM] Invalid Dark-mode Logo Path
**Requirement**: Plugin manifest `interface.logoDark` MUST start with `./` and MUST NOT contain directory traversal
**Detection**: Validate the dark-mode logo asset path for `./` prefix and absence of `..`
**Fix**: No auto-fix (set `logoDark` to a package-relative asset path such as `./assets/logo-dark.png`)
**Source**: github.com/openai/codex (openai/codex#29488, codex-rs/core-plugins/src/manifest.rs @ rust-v0.142.2)

<a id="cdx-pl-017"></a>
### CDX-PL-017 [LOW] Codex Compatibility Manifest Without Portable Root Manifest
**Requirement**: "The root `plugin.json` is the portable entry point. OpenAI also accepts legacy and Claude-compatible manifests, but new packages should use this format." A `.codex-plugin/plugin.json` "is optional and serves as a compatibility fallback".
**Detection**: Info on a `.codex-plugin/plugin.json` when the plugin root has no `plugin.json` with the Agent Plugins `$schema`
**Fix**: No auto-fix
**Source**: developers.openai.com/plugins/build/plugins

<a id="cdx-pl-018"></a>
### CDX-PL-018 [LOW] Plugin Exceeds Public Submission Limits
**Requirement**: Plugins prepared for the public directory SHOULD meet the submission limits: `name` "at most 64 characters. Use lowercase letters, numbers, and single hyphens for packages you plan to submit"; `displayName` and `shortDescription` "at most 30 characters"; `longDescription` at most 4000; `developerName` at most 80; capabilities "at most 20, with at most 120 characters each". "Plugins containing lifecycle hooks aren't eligible for the public plugin directory", and packages with app references "cannot currently be submitted". "The limits here are for public submission; a package upload can accept longer draft text."
**Detection**: Info per limit, only for manifests that carry submission metadata (`interface.developerName`, `interface.category`, `interface.longDescription`, or OpenAI `review` / `publication` settings), so locally installed plugins are not reported
**Fix**: No auto-fix
**Source**: developers.openai.com/plugins/deploy/submission, developers.openai.com/plugins/build/plugins

<a id="cdx-pl-019"></a>
### CDX-PL-019 [HIGH] Secret in Plugin MCP Configuration
**Requirement**: A plugin package MUST NOT contain credentials: "Keep the client secret out of the package. The manifest doesn't accept a `clientSecret` field; supply it through the connection setup flow." and "Don't embed a token in server `headers` to work around this limitation: public submission rejects nonempty server headers."
**Detection**: In the plugin root's `.mcp.json` or `mcp.json` (when the plugin has `.codex-plugin/plugin.json` or OpenAI extension settings): error at a non-empty `clientSecret` / `client_secret` under a server; warning at a credential header (`Authorization`, names with token, api-key, secret, password or cookie) whose value is a literal credential, unless MCP-028 (which runs on the same file) reports it. `${VAR}` references and placeholder values are not reported.
**Fix**: No auto-fix
**Source**: developers.openai.com/plugins/build/plugins, developers.openai.com/plugins/deploy/submission

---

### Codex Requirements Rules (CDX-REQ)

Validates Codex's admin-written managed `requirements.toml` (system location: `/etc/codex/requirements.toml` on Unix, `%ProgramData%\OpenAI\Codex\requirements.toml` on Windows). Codex does not reject unknown keys in this file, so typo'd constraints are silently dropped - hence the unknown-key check.

### CDX-REQ-000 [HIGH] Codex requirements.toml TOML Parse Error
**Requirement**: `requirements.toml` MUST be syntactically valid TOML
**Detection**: Parse the file as a TOML table; report the parse error location on failure
**Fix**: No auto-fix (correct the TOML syntax)
**Source**: github.com/openai/codex (codex-rs/config/src/config_requirements.rs, codex-rs/config/src/loader/mod.rs @ rust-v0.137.0)

### CDX-REQ-001 [MEDIUM] Unknown Codex requirements.toml Key
**Requirement**: Top-level keys SHOULD be recognized members of `ConfigRequirementsToml`; Codex silently ignores unknown keys (no `deny_unknown_fields`), so a typo is never enforced
**Detection**: Compare each top-level key against the rust-v0.180.0 `ConfigRequirementsToml` set, including permission profiles, remote control, browser use, model policy, feedback, and update controls; obsolete `allowed_permissions` is unknown. The set includes the sixteen fields added between rust-v0.146.0 and rust-v0.173.0 (`additional_developer_instructions`, `allow_browser_and_computer_use`, `allowed_chatgpt_workspaces`, `allowed_login_methods`, `application`, `auto_review`, `chatgpt_base_url`, `cli_auth_credentials_store`, `config_server`, `guardian_extra_policy`, `in_app_browser`, `model_provider`, `model_providers`, `network_proxy`, `otel`, `unsafe_enforce_sqlite_journal_mode`), `gateway` (rust-v0.174.0), `allow_local` (rust-v0.175.0), `allowed_model_providers` (rust-v0.176.0), `workspace_announcements` (rust-v0.179.0) and `workload_grants` (rust-v0.180.0). A pin below the release that added a key still reports that key.
**Fix**: No auto-fix (remove or rename the key)
**Source**: github.com/openai/codex (codex-rs/config/src/config_requirements.rs @ rust-v0.180.0, docs/config.md)

<a id="cdx-req-002"></a>
### CDX-REQ-002 [HIGH] Requirements Rule Without Prompt or Forbidden Decision
**Requirement**: "Unlike `.rules`, requirements rules must specify `decision`, and that decision must be `"prompt"` or `"forbidden"` (not `"allow"`)."
**Detection**: Error for each `[rules].prefix_rules` entry with no `decision`, a non-string decision, or any other value; reported at the decision or the entry
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/enterprise/managed-configuration

<a id="cdx-req-003"></a>
### CDX-REQ-003 [LOW] Managed Hook Script Outside managed_dir
**Requirement**: "Managed hook commands should use absolute script paths under the configured managed directory." Codex "doesn't distribute the scripts in `managed_dir`; your enterprise tooling must install and update them separately."
**Detection**: Info for a requirements.toml command hook whose `command` has no token under `managed_dir` (or whose `command_windows` has none under `windows_managed_dir`), or a command hook with no `managed_dir` set
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/hooks, learn.chatgpt.com/docs/enterprise/managed-configuration

<a id="cdx-req-004"></a>
### CDX-REQ-004 [LOW] Conflicting experimental_network Domain Settings
**Requirement**: "Do not combine the canonical `domains` map with the legacy `allowed_domains` or `denied_domains` lists." and use `managed_allowed_domains_only = true` "only when you also define administrator-owned `"allow"` entries in `[experimental_network.domains]`".
**Detection**: Info at a legacy list next to a `domains` map, and at `managed_allowed_domains_only = true` with no allow entry. "Use `[network_proxy]` or its alias `[experimental_network]` in `requirements.toml`": both tables are checked, and each diagnostic names the table it found
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/enterprise/managed-configuration, github.com/openai/codex (codex-rs/config/src/config_requirements.rs @ rust-v0.174.0)

<a id="cdx-hk-000"></a>
### CDX-HK-000 [HIGH] Codex Hooks File Fails to Load
**Requirement**: A Codex hooks file MUST deserialize, or Codex skips every hook in it. `hooks.json` is `HooksFile` with `deny_unknown_fields` (only `description` and `hooks` at the top), and every handler is a tagged `command`, `mcp_tool`, `prompt` or `agent` entry; a type error anywhere fails the whole file ("failed to parse hooks config"). An invalid inline `[hooks]` table drops all inline hooks of that config layer ("failed to parse TOML hooks").
**Detection**: Error for invalid JSON in `.codex/hooks.json` (plain JSON: no comments or trailing commas), an unknown top-level key, a non-object `hooks`, an event value that is not an array, a matcher group or handler of the wrong type, a handler without `type` or with an unknown type, a `command` handler without a string `command`, an `mcp_tool` handler without string `server` and `tool`, and `timeout` / `additionalContextLimit` that are not non-negative integers. Also run on inline `[hooks]` in `.codex/config.toml` and managed `requirements.toml`, and on a Codex plugin's default `hooks/hooks.json` (when the plugin has `.codex-plugin/plugin.json` and its manifest does not replace the default hooks path).
Starting with Codex 0.173.0, a non-null `onFailure` on a command or MCP tool handler must be `continue` or `block`. An invalid value rejects the hook layer.
From [0.178.0](https://github.com/openai/codex/blob/rust-v0.178.0/codex-rs/protocol/src/hooks.rs), `includeWorkspaceRoots` on those handlers must be a boolean when present. An explicit `null` fails deserialization.
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/hooks; openai/codex codex-rs/config/src/hook_config.rs and codex-rs/hooks/src/engine/discovery.rs (main, 2026-10-17)

<a id="cdx-hk-001"></a>
### CDX-HK-001 [MEDIUM] Codex Hook Timeout Out of Range
**Requirement**: Hook timeouts MUST be within what Codex runs: "`timeout` is in seconds." and "`SessionEnd` and `Interrupt` use `1` second by default and support up to `3` seconds." Codex clamps a larger value to 3 seconds (with a startup warning) and raises 0 to 1 second for every event, so a Claude-style 60-second SessionEnd hook is killed after 3 seconds.
**Detection**: Warning at `timeout` for a SessionEnd or Interrupt handler over 3, and for a timeout of 0 on any event. Medium, not high: Codex still runs the hook with the clamped value.
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/hooks; openai/codex codex-rs/hooks/src/engine/discovery.rs (`normalize_command_hook`)

<a id="cdx-hk-002"></a>
### CDX-HK-002 [MEDIUM] Codex Hook Handler Skipped
**Requirement**: Hook handlers MUST be ones Codex runs: "`command` and `mcp_tool` handlers are supported. `prompt` and `agent` handlers are parsed but skipped." and "`SessionEnd` doesn't support MCP tool hooks." Codex also skips a handler with an empty command or an empty MCP server or tool name, and a whole matcher group whose regex does not compile.
**Detection**: Warning at `type` for prompt and agent handlers and for an `mcp_tool` handler on SessionEnd; at `command` for a blank command; at the handler for a blank `server` or `tool`; at `matcher` for an invalid regex on an event whose matcher Codex compiles (not UserPromptSubmit, Stop or Interrupt). In a plugin hooks file shared with Claude Code (the plugin also has `.claude-plugin/plugin.json`), prompt and agent handlers are not reported, since Claude Code runs them.
Codex 0.173.0 and later skips a handler that requests `onFailure: "block"` on an asynchronous command or on `SessionEnd`, `PreModelRequest` or `PostModelRequest`.
**Fix**: No auto-fix (use a command or mcp_tool handler)
**Source**: learn.chatgpt.com/docs/hooks; openai/codex codex-rs/hooks/src/engine/discovery.rs

<a id="cdx-hk-003"></a>
### CDX-HK-003 [LOW] Hooks in Both hooks.json and Inline [hooks]
**Requirement**: "If a single layer contains both `hooks.json` and inline `[hooks]`, Codex merges them and warns at startup. Prefer one representation per layer."
**Detection**: Info on a `.codex/hooks.json` with handlers when the `config.toml` next to it also has inline hook handlers
**Fix**: No auto-fix (keep one representation)
**Source**: learn.chatgpt.com/docs/hooks, learn.chatgpt.com/docs/config-file/config-advanced

<a id="cdx-hk-004"></a>
### CDX-HK-004 [LOW] additionalContextLimit Ineffective or Unbounded
**Requirement**: "Avoid setting the limit to `0` unless the hook enforces a strict output cap; otherwise, a single hook can consume the entire context window." and "For events that can't produce additional context, Codex ignores `additionalContextLimit` and reports a configuration warning."
**Detection**: Info at `additionalContextLimit` on an event other than PreToolUse, PostToolUse, SessionStart, UserPromptSubmit and SubagentStart (the events whose limit Codex keeps), and at `additionalContextLimit = 0` on a command handler of those events. From Codex 0.174.0 an `mcp_tool` handler reads the field as well: "For MCP hooks, `0` and values above 10,000 trigger a warning and use 10,000", so Info at an MCP limit of `0` or above 10000 on those events, and a limit of the wrong type is CDX-HK-000. A pin below 0.174.0 skips the MCP checks, because older loaders ignore the field there
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/hooks; openai/codex codex-rs/hooks/src/engine/discovery.rs and codex-rs/protocol/src/hooks.rs @ rust-v0.174.0

<a id="cdx-hk-005"></a>
### CDX-HK-005 [MEDIUM] Unknown Codex Hook Event
**Requirement**: Hook events MUST be Codex events: PreToolUse, PermissionRequest, PostToolUse, PreCompact, PostCompact, SessionStart, SessionEnd, UserPromptSubmit, SubagentStart, SubagentStop, Stop, Interrupt. Codex reads events as fixed fields without `deny_unknown_fields`, so hooks under any other name (a Claude Code `Notification` hook, a misspelling) are dropped without a warning.
**Detection**: Warning at each unknown event key, with a "did you mean" suggestion for near misses. Inline `[hooks]` also accepts `state` (config.toml) and `managed_dir` / `windows_managed_dir` (requirements.toml). In a plugin hooks file shared with Claude Code only near misses are reported.
**Fix**: No auto-fix
**Source**: openai/codex codex-rs/config/src/hook_config.rs (`HookEventsToml`); learn.chatgpt.com/docs/hooks

<a id="cdx-sub-001"></a>
### CDX-SUB-001 [HIGH] Invalid Codex Custom Agent File
**Requirement**: "Every standalone custom agent file must define:" `name`, `description`, `developer_instructions`. The loader rejects a file without a non-empty `name` ("must define a non-empty `name`") or `developer_instructions`, a blank `description` ("cannot be blank"), invalid TOML, and a `nickname_candidates` list that is empty or has blank, duplicate or non-ASCII names.
**Detection**: Error for each problem in `.codex/agents/*.toml` and `~/.codex/agents/*.toml`, at the key when it is present
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/agent-configuration/subagents; openai/codex codex-rs/agent-roles/src/agent_role_config.rs

<a id="cdx-sub-002"></a>
### CDX-SUB-002 [MEDIUM] Session Setting in Codex Custom Agent File
**Requirement**: "Other session settings, including `sandbox_mode`, `approval_policy`, `model_provider`, and `mcp_servers`, don't override the parent configuration when placed in a custom agent file." Custom agents "inherit the parent's permissions, provider, and MCP servers; a custom agent file can't override those settings", and "The service tier also follows the root session's preference."
**Detection**: Warning at `sandbox_mode`, `sandbox_workspace_write`, `approval_policy`, `default_permissions`, `permissions`, `model_provider`, `model_providers`, `mcp_servers` or `service_tier` in a custom agent file
**Fix**: No auto-fix (set it on the parent session; narrow the agent with developer_instructions)
**Source**: learn.chatgpt.com/docs/agent-configuration/subagents

<a id="cdx-sub-003"></a>
### CDX-SUB-003 [LOW] Custom Agent Replaces a Built-in Agent
**Requirement**: "If a custom agent name matches a built-in agent such as `explorer`, your custom agent takes precedence." Codex ships `default`, `worker` and `explorer`.
**Detection**: Info at `name` when it is `default`, `worker` or `explorer`. File names that differ from `name` are not reported: "the `name` field is the source of truth", and the docs' own examples use `pr-explorer.toml` for `pr_explorer`.
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/agent-configuration/subagents

<a id="cdx-rl-001"></a>
### CDX-RL-001 [LOW] Forbidden Rule Without Justification
**Requirement**: "When you use `forbidden`, include a recommended alternative in the justification when appropriate"; Codex "may surface it in approval prompts or rejection messages".
**Detection**: Info at `decision` of a literal `prefix_rule(...)` call in `.codex/rules/*.rules` (or `~/.codex/rules/`) with `decision = "forbidden"` and no non-empty `justification`. Non-literal Starlark is not read.
**Fix**: No auto-fix
**Source**: learn.chatgpt.com/docs/agent-configuration/rules

<a id="cdx-rl-002"></a>
### CDX-RL-002 [MEDIUM] Broad Allow Rule Outside the Sandbox
**Requirement**: "Rules let you allow, prompt, or forbid command prefixes outside the sandbox, which is often a better fit than broadly expanding access." `decision` "defaults to `"allow"`", and Codex treats a complex `bash -lc "<script>"` as one invocation matched by its prefix, so allowing a shell or interpreter allows any code outside the sandbox.
**Detection**: Warning at `pattern` when a literal `prefix_rule` with no decision or `decision = "allow"` has a one-token pattern that is a shell, interpreter, privilege or network command (bash, sh, zsh, fish, pwsh, python, python3, node, deno, bun, ruby, perl, php, sudo, doas, env, xargs, npx, uvx, curl, wget, rm), or such a command followed only by a code flag (`-c`, `-lc`, `-e`, ...). The command list is an agnix heuristic.
**Fix**: No auto-fix (allow a narrower prefix or use decision = "prompt")
**Source**: learn.chatgpt.com/docs/agent-configuration/rules, learn.chatgpt.com/docs/sandboxing

<a id="cdx-dep-001"></a>
### CDX-DEP-001 [LOW] Deprecated Codex Custom Prompt
**Requirement**: "Custom prompts are deprecated. Use [skills](https://learn.chatgpt.com/docs/build-skills) for reusable instructions"; custom prompts "live in your local Codex home directory (for example, `~/.codex`)", and "Codex scans only the top-level Markdown files in that folder".
**Detection**: Info on Markdown files in `.codex/prompts/`; the message says when the file is outside the Codex home (never loaded) and a warning is used for files in a subdirectory (never loaded)
**Fix**: No auto-fix (convert the prompt to a skill)
**Source**: learn.chatgpt.com/docs/custom-prompts

---

## WINDSURF RULES

Windsurf is now documented as Devin Desktop (docs.windsurf.com redirects to docs.devin.ai). Devin Desktop reads workspace rules from "`.devin/rules/*.md` (preferred) or `.windsurf/rules/*.md` (fallback)", workflows from `.devin/workflows/*.md` (legacy `.windsurf/workflows/`) and `~/.codeium/windsurf/global_workflows/*.md`, global rules from `~/.codeium/windsurf/memories/global_rules.md`, and Cascade hooks from `.devin/hooks.json` (legacy `.windsurf/hooks.json`), `~/.codeium/windsurf/hooks.json`, `~/.codeium/hooks.json` (JetBrains plugin) and the system `hooks.json` files. Both directory layouts get the same checks; rule and workflow directories are matched at any depth below `rules/` and `workflows/`. Devin CLI (the engine of the default Devin Local agent) reads `.devin/rules/` with the same `trigger` frontmatter; its own `.devin/config.json`, `.devin/hooks.v1.json` and project `.devin/global_rules.md` / `.windsurf/global_rules.md` (no stated limit) are not Cascade files and get no WS checks. Sizes are counted in characters, as the docs state them; the docs do not say whether frontmatter counts, so the whole file is counted. All WS rules are tool-gated on `windsurf`.

<a id="ws-001"></a>
### WS-001 [MEDIUM] Empty Windsurf Rule File
**Requirement**: Workspace rule files in `.devin/rules/` or `.windsurf/rules/` SHOULD have content. Rules are "manually defined by the user" instructions; an empty file gives Cascade nothing to follow.
**Detection**: File is empty or whitespace-only (WS-002, WS-005, WS-006 and WS-008 are then skipped)
**Fix**: Add rule content to the file
**Source**: docs.devin.ai/desktop/cascade/memories ("Rules")

<a id="ws-002"></a>
### WS-002 [HIGH] Windsurf Rule File Exceeds Character Limit
**Requirement**: Workspace rule files MUST stay within 12,000 characters: "One file per rule, each with its own activation mode. Limited to 12,000 characters per file." and "Workspace rule files are limited to 12,000 characters each." The page does not say how an oversized file is handled.
**Detection**: More than 12,000 characters (Unicode scalar values, not UTF-8 bytes; a 7,029-character CJK rule is 21,087 bytes and passes) in a `.devin/rules/**/*.md` or `.windsurf/rules/**/*.md` file. The whole file is counted, frontmatter included, because the docs do not say whether frontmatter counts. Reported at the first character past the limit, with the file's character count.
**Fix**: Shorten the rule, split it into several rule files, or move long procedures into a skill
**Source**: docs.devin.ai/desktop/cascade/memories ("Rules", "Rules Storage Locations")

<a id="ws-003"></a>
### WS-003 [HIGH] Empty or Oversized Windsurf Workflow File
**Requirement**: Workflow files MUST stay within 12,000 characters: "Workflow files are limited to 12000 characters each." The workflows page states this limit the same way the memories page states WS-002's, so both are errors. Workflows "contain a title, description, and a series of steps", so an empty file SHOULD NOT exist.
**Detection**: Error for more than 12,000 characters (counted as in WS-002, at the first character past the limit); warning for an empty or whitespace-only file. Applies to `.devin/workflows/**/*.md`, `.windsurf/workflows/**/*.md` and `~/.codeium/windsurf/global_workflows/*.md`.
**Fix**: Add workflow steps, or shorten or split the workflow
**Source**: docs.devin.ai/desktop/cascade/workflows ("How to create a Workflow", "Workflow Storage Locations")

<a id="ws-004"></a>
### WS-004 [LOW] Legacy .windsurfrules File Detected
**Requirement**: Projects SHOULD move from the single `.windsurfrules` file to one file per rule in `.devin/rules/`: "The legacy single-file `.windsurfrules` at the workspace root is also still read." AGENTS.md is the cross-tool alternative ("Processed by the same Rules engine").
**Detection**: File named `.windsurfrules` (info). When no `tools` are configured or `cline` is among them, the suggestion adds that Cline still reads `.windsurfrules` and does not read `.devin/rules/` or `.windsurf/rules/` (docs.cline.bot/customization/cline-rules lists `.windsurfrules` among the files Cline reads), so a project that also uses Cline should keep the file or use AGENTS.md.
**Fix**: Move each rule to `.devin/rules/<name>.md` with a `trigger`, or put shared instructions in AGENTS.md
**Source**: docs.devin.ai/desktop/cascade/memories ("Rules"), docs.cline.bot/customization/cline-rules

<a id="ws-005"></a>
### WS-005 [MEDIUM] Model-Decision Rule Without Description
**Requirement**: A rule with `trigger: model_decision` SHOULD have a description, because Cascade selects it by the description alone: "Only the `description` is shown in the system prompt. Cascade reads the full rule file when it decides the description is relevant." (inference: without a description the rule is never picked)
**Detection**: Workspace rule (`.devin/rules`, `.windsurf/rules`) whose frontmatter has `trigger: model_decision` and no `description`, or a blank one (empty, `""`, `null`, a block scalar with nothing below it). Reported at the blank `description` key, else at the trigger value. Frontmatter is read line by line, not with a YAML parser: the documented example `globs: **/*.test.ts` is not valid YAML.
**Fix**: Add a description that says when the rule applies, or choose another trigger
**Source**: docs.devin.ai/desktop/cascade/memories ("Activation Modes")

<a id="ws-006"></a>
### WS-006 [MEDIUM] Invalid or Missing Windsurf Rule Trigger
**Requirement**: "Each workspace rule declares an activation mode in its frontmatter via the `trigger` field." Devin Desktop documents `always_on`, `model_decision`, `glob` and `manual`; Devin CLI adds `agent` ("the `trigger` values `always_on`, `manual`, `model_decision`, `agent`, and `glob` all apply"). A `glob` rule "is applied when Cascade reads or edits a file matching the `globs` pattern", so it SHOULD have `globs`.
**Detection**: Warning, at the value, for a `trigger` outside those five values (case-sensitive, with a closest-match suggestion) and for `trigger: glob` without a non-empty `globs` (missing, empty, `[]`). Info for a workspace rule with no frontmatter or no `trigger`: the docs do not say what activation a rule without one gets. When the frontmatter has Cursor's `alwaysApply` and no `trigger`, the info message says so and maps `alwaysApply: true` to `trigger: always_on`. Not applied to `.windsurfrules`, global_rules.md or AGENTS.md, which "don't use frontmatter".
**Fix**: Use one of the documented triggers; add `globs` for `trigger: glob`
**Source**: docs.devin.ai/desktop/cascade/memories ("Activation Modes"), docs.devin.ai/cli/extensibility/rules ("Rules in the .devin Directory")

<a id="ws-007"></a>
### WS-007 [LOW] Legacy .windsurf Directory
**Requirement**: Projects SHOULD use `.devin/`: "The `.devin/` directory is the preferred location and takes precedence, with `.windsurf/` kept as a fallback for backward compatibility". Workflows: "`.devin/workflows/*.md` (preferred) or `.windsurf/workflows/*.md` (fallback)"; hooks: "`.devin/hooks.json` in your workspace root (the legacy `.windsurf/hooks.json` is used only when `.devin/hooks.json` is absent or defines no hooks)".
**Detection**: Info, once per legacy directory: on the first rule file of a `.windsurf/rules` directory and the first workflow of a `.windsurf/workflows` directory (in path order, including subdirectories, listed through the configured file system; when the directory cannot be listed, the file itself), and on `.windsurf/hooks.json`. Not reported for `.windsurf/skills` (skills are `FileType::Skill`, checked by the per-client skill rules).
**Fix**: Move the files to the `.devin/` equivalent; `.windsurf/` still works
**Source**: docs.devin.ai/desktop/cascade/memories ("Rules Discovery"), docs.devin.ai/desktop/cascade/workflows, docs.devin.ai/desktop/cascade/hooks ("Workspace-Level")

<a id="ws-008"></a>
### WS-008 [LOW] Generic Instruction in Windsurf Rule
**Requirement**: Rule files SHOULD NOT contain generic instructions: "Skip generic rules such as "write good code"." and "Keep rules short and specific. Rules are in the context of every session, so they cost tokens on every message." (Devin Local customizations, "Best practices"). The Devin CLI rules page adds: ""Use pnpm" is better than "use the right package manager". Concrete instructions are easier to follow." The earlier Cascade memories and AGENTS.md pages now redirect to the customizations page, and the "Less Effective Example" of the AGENTS.md page ("Write good code", "Be careful with errors", "Use best practices") is no longer published.
**Detection**: Info, at the phrase, in workspace rules, `.windsurfrules` and global_rules.md (not in frontmatter, code blocks or headings), for the PE-005 phrase list (`find_redundant_instructions`: "be helpful", "be concise", "be accurate", ...) and "write good code", "write clean code", "be careful with errors", "use best practices" and "follow best practices" (the first is the vendor's example; the others come from the example the vendor no longer publishes and stay as an agnix heuristic), only when the instruction is little more than the phrase: at most one other word remains after removing list markers and filler words ("always", "please", "and", ...). "Be concise." is reported; "Be concise in commit messages" is not. This word budget is an agnix heuristic. PE-005 itself does not run on Windsurf files.
**Fix**: No auto-fix - remove the line or replace it with a project-specific instruction
**Source**: docs.devin.ai/desktop/devin-local/customizations ("Best practices"), docs.devin.ai/cli/extensibility/rules ("Best Practices")

<a id="ws-009"></a>
### WS-009 [LOW] Workflow Not Supported by the Devin Local Agent
**Requirement**: Teams SHOULD consider skills for procedures the default agent must run: "Workflows are specific to Cascade — the [Devin Local agent](/desktop/devin-local) does not support them. Migrate your workflows to [skills](/desktop/cascade/skills) with the **Devin: Open Cascade Migration Wizard** command." The Devin Local agent is "the default agent for new tabs" (memories page).
**Detection**: Info on every workflow file (`.devin/workflows`, `.windsurf/workflows`, global workflows)
**Fix**: Migrate the workflow to a skill, or keep it if the team uses the Cascade agent
**Source**: docs.devin.ai/desktop/cascade/workflows, docs.devin.ai/desktop/devin-local ("Limitations")

<a id="ws-010"></a>
### WS-010 [HIGH] Global Rules File Exceeds Character Limit
**Requirement**: The global rules file MUST stay within 6,000 characters: "Single file, applied across all workspaces. Always on. Limited to 6,000 characters." and "The global rules file is limited to 6,000 characters."
**Detection**: `~/.codeium/windsurf/memories/global_rules.md` with more than 6,000 characters, counted and reported as in WS-002. Devin CLI's project `.devin/global_rules.md` and `.windsurf/global_rules.md` are not this file (no limit is stated for them) and are not checked.
**Fix**: Shorten it, or move project-specific rules into workspace rule files
**Source**: docs.devin.ai/desktop/cascade/memories ("Rules")

<a id="ws-011"></a>
### WS-011 [MEDIUM] AGENTS.md Exceeds Windsurf Rule Character Limit (Inferred)
**Requirement**: AGENTS.md SHOULD stay within the 12,000-character workspace-rule limit in projects that use Devin Desktop. This is an agnix inference: the docs state no AGENTS.md limit, but AGENTS.md is "Processed by the same Rules engine — root-level = always-on, subdirectory = auto-glob for that directory." and Devin Desktop "feeds it into the same Rules engine that powers `.devin/rules/`". Devin CLI also advises "**Rules and AGENTS should be kept as small as possible.**" Replaces AGM-003 (retired in 0.59.0), which reported the same files from the cross-tool AGENTS.md family.
**Detection**: Warning, at the first character past the limit, for a file named `AGENTS.md` (not CLAUDE.md, AGENTS.local.md or AGENTS.override.md) over 12,000 characters, when windsurf is among the configured `tools`, or no tools are configured, the target is generic, and the project shows Windsurf use: `.devin/rules/`, `.devin/workflows/`, `.devin/hooks.json`, a `.windsurf/` directory or `.windsurfrules` next to the file or in a parent directory up to the project root. `.devin/` alone is not enough (it is also the Devin CLI config directory). Devin Desktop also reads a lowercase `agents.md`; agnix does not detect that name.
**Fix**: Move directory-specific guidance into nested AGENTS.md files, rules with their own activation into `.devin/rules/`, or procedures into skills
**Source**: docs.devin.ai/desktop/cascade/memories ("Rules"), docs.devin.ai/desktop/cascade/agents-md ("How It Works")

<a id="ws-hk-001"></a>
### WS-HK-001 [HIGH] Invalid Cascade Hooks File
**Requirement**: A Cascade hooks file MUST be a JSON object whose `hooks` object maps events to arrays of hooks (Basic Structure). Each hook takes `command` (string), `powershell` (string), `show_output` (boolean) and `working_directory` (string): "At least one of `command` or `powershell` must be specified."; with neither, the Cross-Platform Behavior table gives "Validation error".
**Detection**: Error for a JSON syntax error, a top level that is not an object, `hooks` that is not an object, an event value that is not an array, a hook that is not an object, a hook with neither `command` nor `powershell` (null counts as absent), and an option of the wrong type. Warning for comments or trailing commas (the docs describe JSON files and do not say whether they are accepted) and for an event name at the top level instead of under `hooks`. A file without `hooks` (`{}`) defines no hooks and is not reported. Positions at the key or value.
**Fix**: Fix the JSON and the hook entries
**Source**: docs.devin.ai/desktop/cascade/hooks ("Basic Structure", "Configuration Options", "Cross-Platform Behavior")

<a id="ws-hk-002"></a>
### WS-HK-002 [MEDIUM] Unknown Cascade Hook Event
**Requirement**: Hook events SHOULD be one of the twelve Cascade events: "Cascade provides twelve hook events that cover the most critical actions in the agent workflow." They are `pre_read_code`, `post_read_code`, `pre_write_code`, `post_write_code`, `pre_run_command`, `post_run_command`, `pre_mcp_tool_use`, `post_mcp_tool_use`, `pre_user_prompt`, `post_cascade_response`, `post_cascade_response_with_transcript`, `post_setup_worktree`.
**Detection**: Warning, at the key, for any other key in `hooks`, with a closest-match suggestion. Claude Code or Devin CLI event names (`PreToolUse`) are reported too: they belong to other files (`.devin/hooks.v1.json` for the Devin Local agent).
**Fix**: Use a documented event name
**Source**: docs.devin.ai/desktop/cascade/hooks ("Hook Events")

<a id="ws-hk-003"></a>
### WS-HK-003 [MEDIUM] Cascade Hook Skipped or Option Ignored
**Requirement**: Hooks SHOULD be written so Cascade runs them as intended. A powershell-only hook on macOS/Linux: "Hook is silently skipped". `working_directory`: "Using `~` for home directory expansion is not supported". Workspace files: "the legacy `.windsurf/hooks.json` is used only when `.devin/hooks.json` is absent or defines no hooks". For `pre_user_prompt`, `post_cascade_response` and `post_cascade_response_with_transcript`: "The `show_output` configuration option does not apply to this hook."
**Detection**: Warning for a hook with `powershell` and no `command` (at `powershell`), a `working_directory` starting with `~` (at the value), and a `.windsurf/hooks.json` that defines hooks while the sibling `.devin/hooks.json` defines hooks (at `hooks`; read through the configured file system). Info for `show_output` on the three events above.
**Fix**: Add a `command`; use an absolute or workspace-relative directory; move legacy hooks into `.devin/hooks.json`; remove `show_output`
**Source**: docs.devin.ai/desktop/cascade/hooks ("Cross-Platform Behavior", "Configuration Options", "Workspace-Level", "Hook Events")

<a id="ws-hk-004"></a>
### WS-HK-004 [LOW] Relative Script Path in Cascade Hook
**Requirement**: Workspace hooks SHOULD use absolute script paths: "**Use absolute paths**: Always use absolute paths in your hook configurations to avoid ambiguity." Kiro's KR-HK-009 advises the opposite for Kiro hooks; each rule stays scoped to its vendor.
**Detection**: Info, at the command value, in `.devin/hooks.json` and `.windsurf/hooks.json`, when the script a hook runs is a relative path: the program itself (`./scripts/check.sh`) or the first non-flag argument of an interpreter (`python3 hooks/check.py`, `bash scripts/x.sh`, `deno run tools/x.ts`). A path is a token with `/` (also `\` in `powershell`) that does not start with `/`, `\`, `~`, `$`, `%`, `@`, `-` or a drive letter and is not a URL. Commands on PATH (`black .`), inline code (`bash -c ...`) and `$ROOT_WORKSPACE_PATH/...` are not reported. User and system hooks are not checked.
**Fix**: No auto-fix - use an absolute path
**Source**: docs.devin.ai/desktop/cascade/hooks ("Best Practices")

<a id="ws-hk-005"></a>
### WS-HK-005 [MEDIUM] Secret in Workspace Hook Command
**Requirement**: Workspace hooks are committed with the project, so their commands SHOULD NOT contain literal credentials: "Keep security-critical policies at the cloud or system level, and avoid checking sensitive information into version control." and "**Protect sensitive data**: Avoid logging sensitive information like API keys or credentials." This is vendor advice, so the rule is a warning.
**Detection**: Warning, at the value, for a `command` or `powershell` in `.devin/hooks.json` or `.windsurf/hooks.json` with a token prefix that starts a word and has a token-shaped body (`sk-` 16+, `ghp_`/`gho_`/`github_pat_` 30+, `xoxb-`/`xoxp-` 10+, `glpat-` 20+, `AKIA` + 16 uppercase characters), or a literal value after `api_key=`, `apikey=`, `api-key=`, `token=`, `password=`, `secret=`, `access_key=`, `private_key=` (so `GITHUB_TOKEN=...` and `--token=...` count), after `--token`, `--api-key`, `--apikey`, `--password`, `--secret`, `--auth-token`, `--access-token`, or after `Bearer `. References (`$VAR`, `${VAR}`, `$(cmd)`, `%VAR%`, `<...>`, `{{...}}`), placeholders and values shorter than 8 characters are not secrets. Same detector shape as KR-HK-010.
**Fix**: No auto-fix - read the value from an environment variable or a file outside the repository
**Source**: docs.devin.ai/desktop/cascade/hooks ("Workspace Hooks for Team Projects", "Best Practices")

---

## KIRO STEERING RULES

<a id="kiro-001"></a>
### KIRO-001 [HIGH] Invalid Steering File Inclusion Mode
**Requirement**: Kiro steering files MUST use a valid inclusion mode. Kiro CLI V3 drops frontmatter with any other value and includes the whole file, frontmatter text included, in every interaction; the V2 engine loads only `always` files.
**Detection**: Top-level `inclusion` is present, not null, and not exactly (case-sensitive) one of `always`, `fileMatch`, `manual`, `auto`. Reported at the value.
**Fix**: [AUTO-FIX, unsafe] Replace the exact top-level value (never a nested key) with the closest valid mode, keeping its quote style; offered only when the edit re-parses to the same frontmatter with only `inclusion` changed. Unsafe because a new mode changes when Kiro loads the file.
**Source**: kiro.dev/docs/steering/

<a id="kiro-002"></a>
### KIRO-002 [HIGH] Inclusion Mode Without the Field It Loads By
**Requirement**: `inclusion: auto` MUST have a non-empty `description` (Kiro activates auto steering by description; without one the file is only a slash command). `inclusion: fileMatch` MUST have a non-empty `fileMatchPattern` (without one the file never loads). `name` is optional: Kiro falls back to the file name.
**Detection**: `auto` without `description` or with `description: ""`; `fileMatch` with a missing, null, empty-string or empty-array pattern. Wrong types are KIRO-015.
**Fix**: Add the missing description or pattern
**Source**: kiro.dev/docs/steering/

<a id="kiro-003"></a>
### KIRO-003 [MEDIUM] fileMatchPattern Does Not Match as Written
**Requirement**: Each `fileMatchPattern` (a string or the documented array of strings) SHOULD match the way it reads. Kiro uses minimatch: a comma outside `{...}` alternation and `[...]` classes is a literal character, and an unclosed `[` is a literal `[`.
**Detection**: For every string pattern: a comma left after brace expansion outside a class (the same check, and limits, as Kiro's `fileMatchPatternLiteralComma` issue), or a `[` with no closing `]`. Reported at the pattern.
**Fix**: Use the array form or braces (`**/*.{ts,tsx}`); close or escape the bracket
**Source**: kiro.dev/docs/steering/

<a id="kiro-004"></a>
### KIRO-004 [MEDIUM] Empty Kiro Steering File
**Requirement**: Kiro steering files in `.kiro/steering/` SHOULD have content
**Detection**: File is empty or whitespace-only
**Fix**: Add steering content to the file
**Source**: kiro.dev/docs/steering/

<a id="kiro-005"></a>
### KIRO-005 [MEDIUM] Empty Steering Body After Frontmatter
**Requirement**: Steering files SHOULD include instruction content below frontmatter
**Detection**: File has frontmatter delimiters but markdown body is empty
**Fix**: Add concrete steering instructions below frontmatter
**Source**: kiro.dev/docs/steering/

<a id="kiro-006"></a>
### KIRO-006 [HIGH] Secrets Detected in Steering File
**Requirement**: Steering files MUST NOT include hardcoded credentials
**Detection**: A secret-like key (`api_key`, `token`, `password`, `*secret`) assigned a literal value. Values that name code instead of holding a literal are skipped: identifiers (`hashedPassword`, `SecretString`), member access (`user.password`), calls, `$VAR` references and templates. Quoted literals are always checked. Reported at the match.
**Fix**: Remove plaintext secrets and use environment variable expansion
**Source**: kiro.dev/docs/steering/

<a id="kiro-007"></a>
### KIRO-007 [MEDIUM] fileMatchPattern Without fileMatch Inclusion
**Requirement**: `fileMatchPattern` SHOULD only be used with `inclusion: fileMatch`; otherwise Kiro ignores the pattern and loads the file by its actual mode (`always` when unset)
**Detection**: A non-null `fileMatchPattern` while inclusion is missing or not `fileMatch`. Reported at the key.
**Fix**: Set `inclusion: fileMatch` or remove `fileMatchPattern`
**Source**: kiro.dev/docs/steering/

<a id="kiro-008"></a>
### KIRO-008 [MEDIUM] Unknown Steering Frontmatter Field
**Requirement**: Steering frontmatter SHOULD use only documented keys; Kiro drops the others
**Detection**: Top-level key outside `inclusion`, `name`, `description`, `fileMatchPattern`. Reported at the key.
**Fix**: Rename or remove unknown frontmatter keys
**Source**: kiro.dev/docs/steering/

<a id="kiro-009"></a>
### KIRO-009 [MEDIUM] Broken Inline Steering Reference
**Requirement**: Inline `#[[file:...]]` and `#[[folder:...]]` references SHOULD resolve to existing targets. File references may select one line or an inclusive line range.
**Detection**: Inline file or folder reference points to a missing target; line selectors are removed before resolving file paths.
**Fix**: Correct the reference path or create the missing file or folder
**Source**: kiro.dev/docs/steering/

<a id="kiro-010"></a>
### KIRO-010 [MEDIUM] On-Demand Steering Fields Without Inclusion Mode
**Requirement**: A steering file that sets `name` or `description` SHOULD declare an inclusion mode. Kiro reads those fields only for `auto` steering; without `inclusion` (or with `inclusion: null`) the file is `always` included.
**Detection**: `inclusion` missing or null while `description` or `name` is set. Files without frontmatter, or with frontmatter but no such field, are the documented default and are not reported.
**Fix**: No auto-fix (add `inclusion: auto` with a description, or `inclusion: manual`)
**Source**: kiro.dev/docs/steering/

<a id="kiro-011"></a>
### KIRO-011 [LOW] Always-Included Steering Doc Excessively Long
**Requirement**: A steering file Kiro includes in every interaction (no frontmatter, `inclusion: always` or unset, or frontmatter Kiro cannot read) SHOULD stay under 50,000 characters. The number is agnix guidance: Kiro documents no steering limit, only "Keep Files Focused", and context files consume tokens on every request.
**Detection**: Character count of the whole file when the file is always included; `fileMatch`, `manual` and `auto` files are loaded on demand and are not checked
**Fix**: No auto-fix (split into smaller files or load detail on demand)
**Source**: kiro.dev/docs/steering/, kiro.dev/docs/cli/chat/context/

<a id="kiro-015"></a>
### KIRO-015 [HIGH] Steering Frontmatter Kiro Cannot Read
**Requirement**: Steering frontmatter MUST be readable by Kiro: it starts on the very first line, has a closing `---`, is valid YAML without duplicate keys, is a mapping, and `name`/`description` are strings and `fileMatchPattern` a string or string array. Otherwise Kiro CLI V3 includes the whole file, frontmatter text included, in every interaction, so the inclusion mode is lost.
**Detection**: Frontmatter after blank lines or text (a `---` block within the first ten lines that closes and holds steering keys with `inclusion` or `fileMatchPattern`, so horizontal rules are not mistaken for it; a warning when that block's mode is `always` or unset, since only its text leaks into the context), an unclosed block, a YAML error (reported at the error, or at a repeated key), or a non-mapping document: error. A wrong type for `name`, `description` (including null) or `fileMatchPattern`: the V2 engine reads only `inclusion`, so this is an error when only V3 is targeted (`[tool_versions] kiro = "3.x"`), a warning naming V3 when both engines are, and not reported when V2 is pinned. An empty or comments-only block is no frontmatter (always included) and is not reported. A repeated `inclusion` key is a YAML error reported here.
**Fix**: No auto-fix (fix the YAML or the field type)
**Source**: kiro.dev/docs/steering/

<a id="kiro-016"></a>
### KIRO-016 [MEDIUM] AGENTS.md Exceeds Kiro Truncation Limit
**Requirement**: An AGENTS.md Kiro loads (workspace root or nested) SHOULD stay within 50,000 characters: Kiro CLI V3 keeps only the first 50,000 (JavaScript string length, UTF-16 code units) and appends "[Truncated: AGENTS.md exceeds the maximum steering document size.]". The limit comes from the shipped V3 engine (@kiro/agent 0.66.48 in Kiro CLI 2.32.1); the docs do not state it.
**Detection**: Files named exactly `AGENTS.md` outside `.kiro/steering/` (which are steering documents) whose UTF-16 length exceeds 50,000, reported at the first dropped character. Runs only for Kiro projects: Kiro selected with `tools`/`target`, or no tool selected and a `.kiro` directory next to the file or above it. Not reported when `[tool_versions] kiro` pins 2.x.
**Fix**: No auto-fix (move scoped guidance into .kiro/steering/ or nested AGENTS.md files)
**Source**: kiro.dev/docs/steering/ (AGENTS.md support); Kiro CLI V3 engine

<a id="kiro-017"></a>
### KIRO-017 [MEDIUM] Kiro Steering Frontmatter in AGENTS.md
**Requirement**: AGENTS.md SHOULD NOT carry Kiro steering frontmatter: Kiro reads AGENTS.md as plain text, so `inclusion` and `fileMatchPattern` have no effect and the block reaches the model as text ("AGENTS.md files do not support inclusion modes and are always included")
**Detection**: An AGENTS.md (outside `.kiro/steering/`, Kiro projects only, as KIRO-016) that starts with a closed frontmatter block whose mapping has `inclusion` or `fileMatchPattern`; other keys such as Amp's `globs` are not reported
**Fix**: Move scoped guidance into a .kiro/steering/ file with that frontmatter, or remove the block
**Source**: kiro.dev/docs/steering/

<a id="kiro-018"></a>
### KIRO-018 [LOW] Vague Auto Steering Description
**Requirement**: An `inclusion: auto` description SHOULD say what the file covers and when to use it; Kiro matches requests against it
**Detection**: The description has fewer than four words (fewer than 12 characters for text written without spaces) or starts with a generic "Helps with" / "Assists with" phrase, the docs' own vague example. Info level.
**Fix**: No auto-fix (write "<what>. Use when <situation>.")
**Source**: kiro.dev/docs/steering/ (Auto inclusion), kiro.dev/docs/skills/ (Best practices)

<a id="kiro-026"></a>
### KIRO-026 [MEDIUM] Kiro Configuration File Never Loaded
**Requirement**: A Kiro configuration file MUST use the name and location Kiro loads. Kiro lists `.kiro/agents/` (`*.json`; V3 also `*.md`, recursively), the top level of `.kiro/hooks/` (`*.json`) and `.kiro/steering/` (`**/*.md`) and compares extensions case-sensitively; it lists the top-level `*.workflow.{json,yaml,yml}` of `.kiro/workflows/`; it opens `.kiro/settings/mcp.json`, `.kiro/settings/cli.json`, and `permissions.yaml` or `permissions.json` in `~/.kiro/settings/` and `~/.kiro/workspace-roots/<hash>/`. Kiro CLI does not read `.kiro/settings.json` (only the CLI 2.x session tool's description still names it).
**Detection**: Report, as a warning, a file no Kiro engine loads although its name shows the intent: an extension that differs only by case (`reviewer.JSON`, `style.MD`) or a JSON variant (`reviewer.jsonc`, `lint.yaml`) in `.kiro/agents/`, `.kiro/hooks/` or `.kiro/steering/`; `permissions.yml`, `mcp.jsonc`, `cli.jsonc` or a settings name with surrounding whitespace (` permissions.yaml`); `mcp.json`, `cli.json` or `permissions.*` placed directly in `.kiro/`; a hook document (`hooks` array, or `when` and `then`) in a subdirectory of `.kiro/hooks/`; a workflow recipe in a subdirectory of `.kiro/workflows/`, with a case-variant suffix (`plan.Workflow.json`), or without the `.workflow` infix when its content is a recipe (`plan.json` with a `steps` array); and a `.kiro/settings.json` that holds a Kiro CLI setting key (`chat.defaultModel`, `toolSearch.enabled`, ...). Unrelated files in those directories (scripts, `package.json`, editor settings) are not reported.
**Fix**: No auto-fix (rename or move the file)
**Source**: kiro.dev/docs/configuration, kiro.dev/docs/custom-agents, kiro.dev/docs/hooks, kiro.dev/docs/steering, kiro.dev/docs/reference/settings, kiro.dev/docs/permissions

---

## KIRO POWERS RULES

<a id="kr-pw-001"></a>
### KR-PW-001 [HIGH] POWER.md Frontmatter Kiro Cannot Use
**Requirement**: A legacy `POWER.md` MUST have frontmatter Kiro can read and SHOULD set `description` and a `keywords` array, which Kiro uses to describe and activate the power. Kiro takes the power name from its directory, so `name` is not required.
**Detection**: Error: invalid YAML or an unclosed frontmatter block (Kiro cannot read the power and skips it). Warning: no frontmatter, frontmatter not on the first line, or no `description` / no array `keywords` (a non-array `keywords` counts as none).
**Fix**: Fix the YAML; add description and keywords
**Source**: kiro.dev/docs/powers, kiro.dev/docs/powers/installation

<a id="kr-pw-002"></a>
### KR-PW-002 [MEDIUM] Empty POWER.md Keywords Array
**Requirement**: `keywords` SHOULD contain one or more activation keywords
**Detection**: `keywords` exists but is an empty array. Reported at the key.
**Fix**: Add one or more keywords used for power activation
**Source**: kiro.dev/docs/powers/

<a id="kr-pw-003"></a>
### KR-PW-003 [MEDIUM] Empty POWER.md Body
**Requirement**: `POWER.md` SHOULD include onboarding/workflow/reference content
**Detection**: Readable frontmatter with an empty markdown body
**Fix**: Add body content describing usage and behavior
**Source**: kiro.dev/docs/powers/create

<a id="kr-pw-004"></a>
### KR-PW-004 [MEDIUM] Adjacent Power mcp.json Kiro Cannot Use
**Requirement**: A legacy power's adjacent `mcp.json` MUST be strict JSON (Kiro reads it with JSON.parse; otherwise it skips the whole power) and SHOULD define an `mcpServers` object
**Detection**: Error: the adjacent `mcp.json` is unreadable or not valid JSON (comments and trailing commas included). Warning: `mcpServers` is missing or not an object. Server contents are left to the MCP rules.
Kiro CLI 3.7.1 and later skips an adjacent `mcp.json` symlink whose target lies outside the Power directory. Agnix reports the skipped file and validates links to files inside the Power directory.
**Fix**: Fix the JSON; use an `mcpServers` object keyed by server name
**Source**: kiro.dev/docs/powers/, kiro.dev/docs/powers/installation

<a id="kr-pw-006"></a>
### KR-PW-006 [LOW] Duplicate Keywords
**Requirement**: Power activation keywords SHOULD be unique (POWER.md `keywords` and plugin.json `keywords`)
**Detection**: Duplicate entries in the keywords array (case-insensitive), listed in one info diagnostic at the key
**Fix**: No auto-fix (remove duplicate keywords)
**Source**: kiro.dev/docs/powers/create

<a id="kr-pw-007"></a>
### KR-PW-007 [MEDIUM] Name Invalid Characters
**Requirement**: POWER.md name SHOULD use lowercase letters, digits and hyphens only
**Detection**: Validate name against `^[a-z0-9][a-z0-9-]*$`. Reported at the key.
**Fix**: No auto-fix (rename to valid format)
**Source**: kiro.dev/docs/powers/create

<a id="kr-pw-008"></a>
### KR-PW-008 [HIGH] Secrets in Power Body
**Requirement**: POWER.md body MUST NOT contain hardcoded credentials
**Detection**: The KIRO-006 secret check on the body, so identifiers, member access and calls in code samples are skipped. Reported at the match.
**Fix**: No auto-fix (use environment variables)
**Source**: kiro.dev/docs/powers/create

<a id="kr-pw-009"></a>
### KR-PW-009 [HIGH] plugin.json Is Not a JSON Object
**Requirement**: An Agent Plugins power's `plugin.json` MUST be strict JSON holding an object; otherwise Kiro rejects the power
**Detection**: JSON syntax error (comments and trailing commas included), reported at the error; or a top-level value that is not an object
**Fix**: Fix the JSON
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/plugin.schema.json

<a id="kr-pw-010"></a>
### KR-PW-010 [HIGH] Missing or Unsupported plugin.json $schema
**Requirement**: `plugin.json` MUST set `$schema` to an Agent Plugins 1.x manifest schema (`https://agent-plugins.org/schemas/1.x.y/plugin.schema.json`); otherwise Kiro rejects the power
**Detection**: `$schema` missing, not a string, or not matching `^https://agent-plugins.org/schemas/1.\d+.\d+/plugin.schema.json$`. Reported at the value.
**Fix**: Set `"$schema": "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json"`
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/plugin.schema.json

<a id="kr-pw-011"></a>
### KR-PW-011 [HIGH] Missing or Invalid plugin.json Name
**Requirement**: `plugin.json` MUST set `name` to 1-64 characters of `a-z`, `0-9`, `.` and `-`, starting and ending with a letter or digit, without `--` or `..`; otherwise Kiro rejects the power
**Detection**: `name` missing, not a string, or not matching the Agent Plugins name rule. Reported at the value.
**Fix**: Rename to a valid plugin name
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/plugin.schema.json

<a id="kr-pw-012"></a>
### KR-PW-012 [MEDIUM] plugin.json Field Outside the Agent Plugins Manifest
**Requirement**: `plugin.json` SHOULD contain only manifest fields (`$schema`, `name`, `displayName`, `version`, `description`, `author`, `homepage`, `repository`, `license`, `keywords`, `extensions`). Kiro ignores other keys (and reports an issue); the Agent Plugins schema rejects them. `displayName` is accepted by Kiro although the 1.0.0 schema lacks it.
**Detection**: Any other top-level key, reported at the key; `mcpServers` and component keys (`skills`, `steering`, `hooks`, ...) get a targeted suggestion
**Fix**: Remove the key, or move client-specific data under `extensions`; put MCP servers in `mcp.json`
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/plugin.schema.json

<a id="kr-pw-013"></a>
### KR-PW-013 [MEDIUM] plugin.json Value Kiro Ignores
**Requirement**: `plugin.json` field values SHOULD have the manifest types; Kiro drops values of the wrong type
**Detection**: `version`, `description`, `displayName`, `homepage`, `repository`, `license` not strings; `author` not an object, or with a key other than `name`/`email`/`url` (Kiro then drops the whole author), or with non-string values; `keywords` not an array, or with non-string items (dropped); `extensions` not an object. Reported at the value or item.
**Fix**: Fix the value type
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/plugin.schema.json

<a id="kr-pw-014"></a>
### KR-PW-014 [HIGH] Plugin Skill Kiro Skips
**Requirement**: Skills of an Agent Plugins power MUST be loadable: `skills/` is a directory, each `skills/<dir>/SKILL.md` sits in a directory whose name is a valid skill name, and no two skills declare the same name
Kiro CLI 3.7.1 and newer skip linked skills that resolve outside the Power. Only the remaining skills take part in duplicate-name checks.
**Detection**: From the manifest's directory: `skills` exists but is not a directory (no skills load); a skill directory with a `SKILL.md` whose name is not a valid skill name (Kiro skips it); two skills declaring the same frontmatter `name` (Kiro keeps the first in name order and skips the rest). Reported on plugin.json.
**Fix**: Rename the directory or the skill
**Source**: kiro.dev/docs/powers/create, kiro.dev/docs/skills

<a id="kr-pw-015"></a>
### KR-PW-015 [MEDIUM] Power Without Activation Description or Keywords
**Requirement**: `plugin.json` SHOULD set a non-empty `description` and at least one string in `keywords`; Kiro describes and activates powers by them
**Detection**: `description` missing or blank; `keywords` missing, not an array, or with no string items
**Fix**: Add a description and keywords
**Source**: kiro.dev/docs/powers/create

<a id="kr-pw-016"></a>
### KR-PW-016 [LOW] Documented plugin.json Field Missing or Not Semver
**Requirement**: The powers docs list `version` (semantic version, e.g. 1.0.0) and `author` (with `name`) as required; Kiro loads a power without them and accepts any version string
**Detection**: `version` missing or not a semantic version, or no `author.name` string. Info level.
**Fix**: Add a MAJOR.MINOR.PATCH version and an author object with a name
**Source**: kiro.dev/docs/powers/create

<a id="kr-pw-017"></a>
### KR-PW-017 [MEDIUM] POWER.md Ignored Next to plugin.json
**Requirement**: A power directory SHOULD NOT mix formats: when `plugin.json` exists Kiro loads the power from it and never reads `POWER.md`, its `steering/` or its legacy `mcp.json` layout
**Detection**: A `POWER.md` whose directory also has a `plugin.json`; other POWER.md checks are skipped for it
**Fix**: Finish the migration and delete POWER.md, or remove plugin.json
**Source**: kiro.dev/docs/powers, kiro.dev/docs/powers/installation

<a id="kr-pw-018"></a>
### KR-PW-018 [MEDIUM] Legacy steering Directory in a plugin.json Power
**Requirement**: An Agent Plugins power SHOULD NOT rely on a `steering/` directory: Kiro loads plugin steering only from `dev.kiro/steering/`
**Detection**: A `steering/` directory next to `plugin.json`
**Fix**: Move the guidance into `skills/<name>/SKILL.md` or `dev.kiro/steering/`
**Source**: kiro.dev/docs/powers/create

<a id="kr-pw-019"></a>
### KR-PW-019 [LOW] Legacy POWER.md Power Format
**Requirement**: New powers SHOULD use the Agent Plugins format (`plugin.json`, `skills/`, `mcp.json`); POWER.md powers still load ("For new powers, we recommend using the Agent Plugins format")
**Detection**: Any POWER.md without a sibling plugin.json (with one, KR-PW-017 applies). Info level.
**Fix**: No auto-fix (migrate with Kiro's power-builder power, or keep POWER.md)
**Source**: kiro.dev/docs/powers, kiro.dev/docs/powers/create

---

## KIRO IDE HOOKS RULES

Kiro IDE 0.x stored each hook in `.kiro/hooks/*.kiro.hook`: `{ "name", "description", "version", "enabled", "when": { "type", "patterns", "toolTypes" }, "then": { "type": "askAgent" | "runCommand", "prompt" | "command" } }`. Kiro CLI never reads these files; Kiro IDE 1.0 lists them as legacy hooks and offers to upgrade each one to the `.kiro/hooks/*.json` v1 format (see the Kiro V3 hook rules below). The documented `when.type` values are `fileEdited`, `fileCreated`, `fileDeleted`, `promptSubmit`, `agentStop`, `preToolUse`, `postToolUse`, `preTaskExecution`, `postTaskExecution`, `sessionStart` and `userTriggered`, plus `agentSpawn` from the IDE 1.0 migration table. The flat `event` / `patterns` / `runCommand` / `askAgent` spellings are still read for compatibility.

<a id="kr-hk-001"></a>
### KR-HK-001 [HIGH] Invalid Kiro IDE Hook Event Type
**Requirement**: The IDE hook event (`when.type`, or `event`) MUST be one of the documented IDE 0.x trigger names
**Detection**: Error when the event is missing or unknown (for example `userPrompt`). Warning for the undocumented spellings `fileCreate`, `fileDelete` and `manual` (documented: `fileCreated`, `fileDeleted`, `userTriggered`); they are not errors because whether IDE 0.x accepted them is unverified, and the IDE-generated files in the corpus use the documented names. The CLI spellings `SessionEnd`, `AgentSpawn`, `userPromptSubmit` and `stop` get the KR-HK-014 hint instead. A non-string event is reported by KR-HK-026. The diagnostic points at the `when.type` value.
**Fix**: [AUTO-FIX, unsafe] Replace `fileCreate` / `fileDelete` / `manual` with the documented name, on the exact value span. Unsafe because the IDE's handling of the old spelling is unverified. Other unknown events are fixed manually (for example `promptSubmit` instead of `userPrompt`).
**Source**: kiro.dev/docs/ide/0x-reference, kiro.dev/docs/ide/whats-new-v1/hooks

<a id="kr-hk-002"></a>
### KR-HK-002 [HIGH] File Event Hook Missing Patterns
**Requirement**: File event IDE hooks MUST include `when.patterns`
**Detection**: The event is `fileEdited`, `fileCreated` or `fileDeleted` (or the tolerated `fileCreate` / `fileDelete`) and `when.patterns` is missing or has only blank entries. A `patterns` value of the wrong type is reported by KR-HK-026 instead.
**Fix**: Add one or more patterns in `when.patterns`
**Source**: kiro.dev/docs/ide/0x-reference

<a id="kr-hk-003"></a>
### KR-HK-003 [HIGH] IDE Hook Missing Action
**Requirement**: IDE hooks MUST define an action: `then.prompt` (askAgent) or `then.command` (runCommand)
**Detection**: Neither `then.command` / `then.runCommand` / `runCommand` nor `then.prompt` / `then.askAgent` / `askAgent` has non-blank text. Action fields of the wrong type are reported by KR-HK-026 instead.
**Fix**: Add a `then` block with a prompt or a command
**Source**: kiro.dev/docs/ide/0x-reference

<a id="kr-hk-004"></a>
### KR-HK-004 [MEDIUM] Tool Hook Missing toolTypes Filter
**Requirement**: `preToolUse`/`postToolUse` hooks SHOULD name the tools they match in `when.patterns` (the IDE 0.x reference says tool events match `when.patterns` against the tool name; the hooks best practices ask for precise tool matchers)
**Detection**: Tool hook event has no non-blank `when.patterns`. The undocumented `when.toolTypes` key is still accepted because real IDE files use it.
**Fix**: Add `when.patterns` with the tool names to match. The V3 counterpart is KR-HK-027.
**Source**: kiro.dev/docs/ide/0x-reference, kiro.dev/docs/hooks/best-practices

<a id="kr-hk-009"></a>
### KR-HK-009 [LOW] Command Uses Absolute Path
**Requirement**: IDE hook commands SHOULD avoid machine-specific absolute paths. This is an agnix portability heuristic: Kiro does not require relative paths, it runs command actions "in your project root", so relative paths work on every checkout. (Windsurf's docs recommend absolute paths for its own hooks; this rule is not applied to other tools.)
**Detection**: Info when the run command starts with `/` or a drive letter; the diagnostic points at the command value
**Fix**: No auto-fix (use relative paths or a tool on PATH)
**Source**: kiro.dev/docs/hooks

<a id="kr-hk-010"></a>
### KR-HK-010 [HIGH] Secrets in Hook Command
**Requirement**: Kiro hook commands MUST NOT contain hardcoded credentials
**Detection**: Checks `action.command` and `confirm.confirmCommand` in `.kiro/hooks/*.json` (and `~/.kiro/hooks/*.json`), and the run command of legacy `.kiro.hook` files, enabled or not (a committed credential leaks either way). Reports a token prefix that starts a word and is followed by a token-shaped body (`sk-` with 16+ characters, `ghp_` / `gho_` / `github_pat_` with 30+, `xoxb-` / `xoxp-` with 10+, `glpat-` with 20+, `AKIA` + 16 uppercase characters), or a literal value after `api_key=`, `apikey=`, `api-key=`, `token=`, `password=`, `secret=` or `Bearer `. Values that are references (`$VAR`, `${VAR}`, `$(cmd)`, `%VAR%`, `<...>`, `{{...}}`) or shorter than 8 characters are not secrets, so `flask-lint`, `task-check` and `--token=$DEPLOY_TOKEN` are not reported. The diagnostic points at the command value. (This section lists the rule because it started with IDE hooks; since 0.59.0 it also covers v1 hook files.)
**Fix**: No auto-fix (use environment variables; the hook process inherits Kiro's environment)
**Source**: kiro.dev/docs/mcp/security ("Never hardcode API keys or tokens in configuration files"), kiro.dev/docs/hooks, kiro.dev/docs/ide/0x-reference. The hooks pages say nothing about secrets.

<a id="kr-hk-016"></a>
### KR-HK-016 [HIGH] V3 Hook File Saved as .kiro.hook
**Requirement**: v1 hook documents MUST be saved as `.kiro/hooks/*.json`
**Detection**: A `.kiro.hook` file has a `hooks` array, or a v1 `trigger` / `action`, and no IDE 0.x `when` / `then` / `event` fields. Kiro CLI V3 and IDE 1.0 load v1 hooks only from `.json` files, so these hooks never run. No other IDE hook rule is reported for the file.
**Fix**: No auto-fix (rename the file to `.json`)
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/ide/whats-new-v1/hooks

<a id="kr-hk-026"></a>
### KR-HK-026 [HIGH] Invalid Kiro IDE Hook File
**Requirement**: An IDE hook file MUST be a JSON object whose fields have the documented types
**Detection**: Error for invalid JSON or a non-object document. Warning, at the offending value, for `when` / `then` that are not objects, `when.type` and command or prompt fields that are not strings, `patterns` / `toolTypes` that are not arrays of strings, and a `timeout` / `then.timeout` that is not a number or is negative (the IDE documents `timeout` in seconds, example 10; 0 is allowed and there is no upper bound). The remaining checks still run. (JSON syntax and type errors were previously reported as KR-HK-001; the former millisecond range check for legacy timeouts is retired.)
**Fix**: No auto-fix (repair the JSON)
**Source**: kiro.dev/docs/ide/0x-reference

---

## KIRO V3 HOOK RULES

Kiro CLI V3 (opt-in in CLI 2.x with `kiro-cli --v3`, the default from CLI 3.0) and Kiro IDE 1.0 load `.kiro/hooks/*.json` in the workspace and, for the CLI, `~/.kiro/hooks/*.json`: `{ "version": "v1", "hooks": [ { "name", "trigger", "matcher"?, "action": { "type": "command" | "agent", "command" | "prompt" }, "timeout"?, "enabled"?, "description"?, "confirm"? } ] }`. Kiro CLI 2.x does not load these files. The engine reads each file with strict `JSON.parse` (no comments; the last copy of a duplicate key wins) and validates the whole document with one schema: a single malformed hook makes Kiro skip the whole file ("Hook file does not match v2 schema"), while an unrecognized trigger name skips only that hook. Unknown keys are stripped silently. Every diagnostic points at the offending key or value. These rules follow the V3 engine bundled with kiro-cli 2.32.1 (`@kiro/agent` 0.66.48) where it is more precise than the docs.

<a id="kr-hk-011"></a>
### KR-HK-011 [HIGH] Invalid Kiro V3 Hook Document Version
**Requirement**: A standalone hook file MUST set `version` to the string `"v1"`; any other value makes Kiro skip the whole file
**Detection**: Error when `version` is missing, not a string, or not exactly `"v1"`. Not reported when the file also has no `hooks` array (KR-HK-012 covers it) or is a legacy when/then document (KR-HK-015 covers it).
**Fix**: [AUTO-FIX, unsafe] Replace only the decoded version strings `"1"` or `"1.0"` with `"v1"`, on the exact top-level value span and only when `version` is not duplicated. Unsafe because it activates hooks Kiro currently skips. Numeric, missing, legacy (`"1.0.0"`) and future versions are not guessed.
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/cli/v3/hooks-migration

<a id="kr-hk-012"></a>
### KR-HK-012 [HIGH] Invalid Kiro V3 Hook Entry
**Requirement**: A hook file MUST be a JSON object with a non-empty `hooks` array of objects, and each hook MUST have a non-empty string `name`, a recognized `trigger` and an `action` object
**Detection**: Invalid JSON (with serde's line and column); a non-object document; `hooks` missing, not an array or empty; a bare hook definition without the wrapper; an entry that is not an object; `name` / `trigger` missing, not a string or empty (whitespace-only passes the schema); `action` missing (with a hint when `command` or `prompt` sits at the hook level). These skip the whole file. An unrecognized trigger name skips only that hook: the lookup is exact and case-sensitive over SessionStart, SessionEnd, Stop, PreToolUse, PostToolUse, PreTaskExec, PostTaskExec, UserPromptSubmit, PostFileCreate, PostFileSave, PostFileDelete, Manual and the aliases sessionStart, agentSpawn, agentStop, stop, promptSubmit, userPromptSubmit, preToolUse, postToolUse, preTaskExecution, postTaskExecution, fileEdited, AfterFileEdit, fileCreated, fileDeleted and userTriggered. `AgentSpawn` is not accepted, although the hook-types docs say it is. V3 triggers that the mirrored 2.32.1 engine table does not know are accepted by name: `PreCompact` and `PostCompact` (3.1.0, KR-HK-031), `PermissionRequest` (3.4.0, KR-HK-032) and `SubagentStop` (3.6.0: in a V3 session it "runs when a subagent dispatched with `invoke_sub_agent` finishes a turn, before its result returns to the parent"). An explicit CLI pin below 3.6.0 gets an info diagnostic for `SubagentStop`, without a fix.
**Fix**: [AUTO-FIX, unsafe] An unrecognized trigger that matches a canonical name or alias ignoring case (for example `AgentSpawn`, `postfilesave`) is replaced with the canonical name. Unsafe because the hook starts running.
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/hooks/types, kiro.dev/docs/cli/v3/hooks-migration, kiro.dev/changelog/cli

<a id="kr-hk-013"></a>
### KR-HK-013 [HIGH] Invalid Kiro V3 Hook Action
**Requirement**: `action.type` MUST be `command` (with a non-empty string `command`) or `agent` (with a non-empty string `prompt`)
**Detection**: Error, because Kiro skips the whole file, when `action` is not an object, `type` is missing, not a string or another value, or the matching payload is missing, not a string or empty. Warning when the payload contains only whitespace (it passes the schema but does nothing). The timeout check moved to KR-HK-017.
**Fix**: [AUTO-FIX, unsafe] `type` values `runCommand` / `askAgent` (IDE 0.x spellings) and case variants of `command` / `agent` are replaced when the matching `command` / `prompt` field is present. Unsafe because it activates the file.
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/hooks/actions

<a id="kr-hk-014"></a>
### KR-HK-014 [LOW] Kiro Hook Migration and Canonical Trigger Hint
**Requirement**: Prefer canonical trigger names when editing V3 hooks; the accepted aliases remain valid. Legacy IDE manual hooks may stay in their original format.
**Detection**: In standalone `.kiro/hooks/*.json`, any accepted alias (see KR-HK-012) gets an info diagnostic naming its canonical trigger. In legacy `.kiro.hook` files, advise migration for the CLI-only spellings `SessionEnd`, `AgentSpawn`, `userPromptSubmit` and `stop` only when no parsed, enabled `v1` sibling contains the same canonical trigger and action. Unrelated, disabled, or invalid siblings do not suppress the hint; an unreadable directory is inconclusive. Lowercase `agentSpawn` and legacy manual `userTriggered` are not misplaced-CLI hints.
**Fix**: [AUTO-FIX, safe] Replace the alias with its canonical name using the exact structural string span (never when the trigger or a containing key is duplicated). Safe because the engine resolves the alias to that canonical name before anything else, and the stdin payload already carries the canonical name. Legacy file migration is manual; do not rename a file or convert an IDE hook automatically.
**Source**: kiro.dev/docs/hooks/types, kiro.dev/docs/ide/whats-new-v1/hooks, kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-hk-015"></a>
### KR-HK-015 [HIGH] Legacy IDE Hook Saved as a V3 Hook File
**Requirement**: `.kiro/hooks/*.json` files MUST use the v1 format; Kiro CLI V3 and IDE 1.0 skip a legacy IDE `when` / `then` document saved there
**Detection**: A `.json` hook file with no `hooks` array and a top-level `when` or `then`, or a `hooks` entry with `when` / `then` and no `trigger` / `action` (the "Current format (1.0)" example on the IDE 0.x reference page has this shape and is wrong). One diagnostic replaces the former KR-HK-011 plus KR-HK-012 pair.
**Fix**: No auto-fix. Rename the file to `.kiro.hook` to keep it as a legacy IDE hook (IDE 1.0 offers to upgrade it), or convert it: `when.type` becomes `trigger` (for example `fileEdited` becomes `PostFileSave`), `when.patterns` becomes a regex `matcher`, and `then` becomes `action`.
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/ide/whats-new-v1/hooks, kiro.dev/docs/ide/0x-reference

<a id="kr-hk-017"></a>
### KR-HK-017 [HIGH] Invalid Kiro V3 Hook Field Value
**Requirement**: `description` and `matcher` MUST be strings (from Kiro CLI 3.12.0 a SessionStart or SessionEnd `matcher` can also be an object with `session_type`), `enabled` MUST be a boolean, and `timeout` MUST be a non-negative whole number of seconds (default 60, `0` disables it)
**Detection**: Error, because Kiro skips the whole file, for any other type, a fractional or a negative timeout. There is no upper bound: the engine passes `timeout` x 1000 ms to the process runner (agnix's former 3,600-second ceiling had no vendor basis and was removed). `timeout` is ignored for agent actions. A `session_type` is `main`, `subagent` or `workflow_step`, or a list of them; "An invalid `session_type` value skips every Hook in that file." An object matcher on another trigger, or with a CLI pin below 3.12.0, is still reported. KR-HK-006 applies the same check to hook arrays in agent files.
**Fix**: [AUTO-FIX, unsafe] `"true"` / `"false"` strings in `enabled` become booleans and plain integer strings in `timeout` become numbers. Unsafe because the file starts loading.
**Source**: kiro.dev/docs/hooks

<a id="kr-hk-018"></a>
### KR-HK-018 [HIGH] Invalid Kiro V3 Hook Confirm Block
**Requirement**: `confirm` MUST be an object with a non-empty string `question` and a non-empty `options` array of `{ "id": non-empty string, "label": non-empty string, "run": boolean, "continueReason"?: string }`, plus an optional non-empty string `confirmCommand`
**Detection**: Error (Kiro skips the whole file) for any shape violation. Warning when a valid `confirm` sits on a hook that is not a Stop hook with a command action, where Kiro ignores it.
**Fix**: No auto-fix
**Source**: kiro.dev/docs/hooks

<a id="kr-hk-019"></a>
### KR-HK-019 [HIGH] Kiro V3 Hook Matcher Is Not a Valid Regex
**Requirement**: A hook `matcher` MUST compile as a JavaScript regular expression, unless it is a glob selector on a tool trigger
**Detection**: The matcher fails to compile with ECMAScript syntax (checked with the `regress` engine, which never rejects a pattern V8 accepts). On PreToolUse / PostToolUse a matcher without the metacharacters `\ ^ $ ( ) [ ] { } | +` that contains `*` or `?` is kept as a glob selector and is not reported. Otherwise the engine logs "Hook matcher regex failed to compile" and the hook never fires, on any trigger. The usual cause is a glob such as `*.ts` or `src/**` on a file trigger.
**Fix**: No auto-fix (write a regex such as `\.ts$`)
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/hooks/types

<a id="kr-hk-020"></a>
### KR-HK-020 [MEDIUM] Kiro V3 Hook Matcher Has No Effect
**Requirement**: A `matcher` SHOULD only be set on triggers that use it: PreToolUse, PostToolUse, PostFileCreate, PostFileSave and PostFileDelete
**Detection**: Warning for a non-empty, compilable matcher on any other trigger. The engine ignores it (logging "Hook matcher has no effect for this trigger") and the hook runs on every event; the hook-types page says "Stop Hooks do not use matchers." The IDE 1.0 page says UserPromptSubmit matches the prompt text; the engine does not. A matcher that does not compile disables the hook on any trigger (KR-HK-019).
**Fix**: No auto-fix (remove the matcher or filter inside the command)
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/hooks/types

<a id="kr-hk-021"></a>
### KR-HK-021 [MEDIUM] Kiro V3 Tool Matcher Uses Non-V3 Tool Names
**Requirement**: Tool trigger matchers SHOULD use V3 tool ids or tags
**Detection**: Warning when a PreToolUse / PostToolUse matcher cannot match any V3 built-in tool id or tag under the V3 rules (a selector-shaped matcher matches ids or tags, with `*` / `?` globs and the execute_bash / execute_pwsh equivalence, and is also an unanchored regex over ids; any other matcher is only a regex over ids) and names Kiro CLI 2.x tools (`fs_read`, `execute_cmd`, `use_aws`, `aws`, `glob`, ...; the hook-types page: "V3 does not expand CLI 2.x tool names") or Claude Code tools (`Bash`, `Write`, `Edit`, `Task`, ...). Matchers that mention `@` or `mcp_` (MCP selectors and ids) are not checked.
**Fix**: No auto-fix (use ids such as `read_file`, `fs_write`, `execute_bash` or tags such as `read`, `write`, `shell`, `@mcp`)
**Source**: kiro.dev/docs/hooks/types, kiro.dev/docs/cli/v3/hooks-migration

<a id="kr-hk-022"></a>
### KR-HK-022 [MEDIUM] Misplaced or Misspelled Kiro V3 Hook Field
**Requirement**: Hook fields SHOULD be spelled and placed as documented; Kiro strips unknown keys silently
**Detection**: Warning, at the key, only where dropping the key changes what the hook does: `timeout` inside `action` (the hook uses the default 60 seconds), the CLI 2.x `timeout_ms` / `timeoutMs`, the IDE 0.x `patterns` / `toolTypes` (the hook runs on every event), hook-level `command` / `prompt` / `type` next to an `action`, and case variants of documented keys such as `Matcher`. Other unknown keys are not reported.
**Fix**: No auto-fix (move or rename the key)
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/cli/v3/hooks-migration

<a id="kr-hk-023"></a>
### KR-HK-023 [MEDIUM] Kiro V3 Hook Command Uses Unsupported Placeholder
**Requirement**: Hook commands SHOULD read event data from the JSON on stdin; Kiro substitutes only `${WORKSPACE_ROOT}` in `action.command` and `$HOME` in `confirm.confirmCommand`, and adds only `KIRO_SESSION_ID` to the environment
**Detection**: Warning for `{{filePath}}`-style templates (filePath, file, fileName, prompt, toolName, toolInput and their snake_case forms; the IDE 1.0 docs example uses `{{filePath}}` but the V3 engine does not substitute it), bare `$WORKSPACE_ROOT` (the shell expands it to an empty string), `${WORKSPACE_ROOT}` in `confirmCommand`, and the variables `USER_PROMPT` (set by CLI 2.x only), `FILE_PATH`, `TOOL_NAME`, `TOOL_INPUT` and `TOOL_RESPONSE`. Hook commands run in a shell, so other `$VAR` and `${VAR}` references expand from the process environment as usual.
**Fix**: No auto-fix (for example `jq -r .file_path`)
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/hooks/actions

<a id="kr-hk-024"></a>
### KR-HK-024 [MEDIUM] Kiro V3 Hook Never Runs
**Requirement**: Hooks SHOULD use a trigger and action combination that Kiro runs
**Detection**: Warning for a SessionEnd hook with an agent action (SessionEnd runs only command actions, within a 5-second budget). Info for a Manual (or `userTriggered`) hook: Kiro CLI V3 lists it but `/hooks` has no action to run it.
**Fix**: No auto-fix
**Source**: kiro.dev/docs/hooks/types

<a id="kr-hk-025"></a>
### KR-HK-025 [LOW] Standalone Hook File Ignored by Pinned Kiro CLI 2.x
**Requirement**: Projects that pin Kiro CLI 2.x SHOULD know that the default 2.x engine does not load `.kiro/hooks/*.json`
**Detection**: Info once per standalone hook file when `[tool_versions] kiro` selects the 2.x engine. The file is still validated, because Kiro IDE 1.0 and the V3 engine load it.
**Fix**: No auto-fix (define CLI 2.x hooks in an agent's `hooks` field)
**Source**: kiro.dev/docs/hooks, kiro.dev/docs/cli/v3/hooks-migration

<a id="kr-hk-027"></a>
### KR-HK-027 [LOW] Kiro Tool Hook Without a Specific Matcher
**Requirement**: PreToolUse / PostToolUse hooks SHOULD target specific tools ("Use precise `matcher` values ... rather than matching all tools with `"*"` when possible")
**Detection**: Info when a tool hook's matcher is missing, empty, `*`, `**` or a match-all regex such as `.*`; the engine also warns "Hook has no matcher and will run on every tool call". Deliberate audit-everything hooks are a known false positive, hence the info level. (The legacy IDE counterpart is KR-HK-004.)
**Fix**: No auto-fix (use a tag such as `shell` or `write`, an MCP selector such as `@github`, or an anchored regex)
**Source**: kiro.dev/docs/hooks/best-practices, kiro.dev/docs/hooks

<a id="kr-hk-028"></a>
### KR-HK-028 [LOW] Kiro File Hook Matching Every File
**Requirement**: File hooks SHOULD use specific file patterns ("Use specific file glob patterns (e.g., `src/**/*.ts`) rather than broad patterns that match everything")
**Detection**: Info for a PostFileCreate / PostFileSave / PostFileDelete hook (or alias) whose matcher is missing, empty or a match-all regex such as `.*`, and for a legacy `.kiro.hook` file event whose `when.patterns` are all match-all globs (`*`, `**`, `**/*`, `**/*.*`, `*.*`). Globs such as `*` on a V3 file trigger do not compile and are KR-HK-019 errors instead; a legacy file hook with no patterns is KR-HK-002.
**Fix**: No auto-fix (match the files the hook is for, for example `\.ts$`)
**Source**: kiro.dev/docs/hooks/best-practices, kiro.dev/docs/hooks

<a id="kr-hk-029"></a>
### KR-HK-029 [LOW] Kiro Tool Matcher Is an Unanchored Regex
**Requirement**: Regex tool matchers SHOULD be anchored ("A matcher that contains regex metacharacters is evaluated only as an unanchored regular expression against the tool ID. Anchor it (`^...$`) to match exactly.")
**Detection**: Info for a PreToolUse / PostToolUse matcher in regex form (it contains one of `\ ^ $ ( ) [ ] { } | +`) with an alternation or group that does not both start with `^` and end with `$`, for example `fs_write|str_replace`, which also matches any id containing those names. Not reported when KR-HK-021 already reports the matcher, or for file triggers.
**Fix**: No auto-fix (anchoring can break intentional substring matching such as `([Ss]hell|[Bb]ash)`)
**Source**: kiro.dev/docs/hooks/types

<a id="kr-hk-030"></a>
### KR-HK-030 [LOW] Kiro Hook File Name Not Kebab-Case
**Requirement**: Hook files SHOULD have descriptive kebab-case names ("Any `.json` filename works - use descriptive kebab-case names (e.g., `lint-on-save.json`, `guard-writes.json`)")
**Detection**: Info when the file name without `.json` has uppercase letters, underscores, spaces, other characters, or empty words. Dot-separated parts such as `lint.hook.json` are accepted. Style only: Kiro loads any `.json` name.
**Fix**: No auto-fix (rename the file)
**Source**: kiro.dev/docs/hooks

<a id="kr-hk-031"></a>
### KR-HK-031 [LOW] Kiro Compaction Hook Requires Kiro CLI 3.1.0
**Requirement**: A hook with the `PreCompact` or `PostCompact` trigger only runs on Kiro CLI 3.1.0 or later. Kiro CLI 3.1.0 ("Compaction Hooks and Session Credits", 2026-11-05) added them: "`PreCompact` fires before manual/automatic compaction and can refuse it; `PostCompact` fires afterward and receives the summary." The V3 engine this validator mirrors is kiro-cli 2.32.1, whose trigger table does not know them: an unrecognized trigger name makes the engine skip just that hook.
**Detection**: Info at the `trigger` value. The file itself is well-formed for current CLI; an install on 3.0.x or older silently skips the hook. A matcher on a compaction trigger has no documented behavior yet, so KR-HK-020 stays silent. Agent-embedded hooks (`.kiro/agents` object key or array `trigger`) get the same info instead of the KR-HK-005 unknown-trigger warning when they target V3.
**Fix**: No auto-fix (keep it only when every environment that reads the file runs Kiro CLI 3.1.0+)
**Source**: kiro.dev/changelog/cli

<a id="kr-hk-032"></a>
### KR-HK-032 [LOW] Kiro PermissionRequest Hook Requires Kiro CLI 3.4.0
**Requirement**: A hook with the `PermissionRequest` trigger only runs on Kiro CLI 3.4.0 or later, in V3 sessions. Kiro CLI 3.4.0 ("Hooks That Rewrite Tool Inputs and Answer Permission Prompts", 2026-11-16) added it: "the `PermissionRequest` trigger runs in a V3 session after Kiro has evaluated its permission policy, immediately before a tool call would prompt you"; its command answers `allow` or `deny` and "each answer applies to that one tool call only". The camelCase alias `permissionRequest` is accepted there too, and "the `matcher` field works as it does for Pre Tool Use". CLI 2.x has no equivalent, and the V3 engine this validator mirrors is kiro-cli 2.32.1, whose trigger table knows neither spelling: an unrecognized trigger name makes the engine skip just that hook.
**Detection**: Info at the `trigger` value for `PermissionRequest` or `permissionRequest`, when the resolved Kiro CLI version is unpinned or pinned below 3.4.0 (silent at 3.4.0+, where the trigger is fully supported; the pin is parsed the way the engine selection reads it - optional `v` prefix, missing components 0, suffixes ignored - so `3`, `v3.3.2` and `3.4` resolve, and a major-only `3` counts as below because it proves no minor). The file is well-formed for current CLI; an install on 3.3.x or older silently skips the hook. The matcher is checked with Pre Tool Use semantics (KR-HK-020 stays silent, KR-HK-027/028/029 apply). Agent-embedded hooks (`.kiro/agents` object key or array `trigger`) get the same version-gated info instead of the KR-HK-005 unknown-trigger warning when they target V3. Only command actions run on this trigger; an agent action is left to KR-HK-024's future coverage.
**Fix**: No auto-fix (keep it only when every environment that reads the file runs Kiro CLI 3.4.0+ in V3 sessions)
**Source**: kiro.dev/changelog/cli, kiro.dev/docs/hooks/types

<a id="kr-hk-033"></a>
### KR-HK-033 [LOW] Kiro PreToolUse updatedInput Decision Requires Kiro CLI 3.4.0
**Requirement**: A PreToolUse hook's STDOUT JSON decision carrying `updatedInput` only rewrites the tool call on Kiro CLI 3.4.0 or later, in V3 sessions. Kiro CLI 3.4.0 ("Hooks That Rewrite Tool Inputs and Answer Permission Prompts", 2026-11-16): "In Kiro CLI 3.4.0 or later, a V3 Hook that exits 0 can also print a JSON decision on STDOUT. Before 3.4.0, the exit code was the only decision a CLI Hook could make." `updatedInput` "replaces the whole `tool_input` object. It is not merged, and later Pre Tool Use Hooks receive the replacement."
**Detection**: Info at `action.command` when the resolved trigger is PreToolUse, the action type is `command`, and the command text references `updatedInput`, with the Kiro CLI version unpinned or pinned below 3.4.0 (silent at 3.4.0+). On older CLI the JSON is plain output: the rewrite never happens and the exit code alone decides.
**Fix**: No auto-fix (keep the rewrite only when every environment that reads the file runs Kiro CLI 3.4.0+)
**Source**: kiro.dev/changelog/cli, kiro.dev/docs/hooks/types

---

## KIRO PERMISSIONS RULES

Capability policies are read by the V3 engine (and Kiro IDE 1.0) from `~/.kiro/settings/permissions.yaml` (or `permissions.json`; the YAML file wins when both exist), from `~/.kiro/workspace-roots/<hash>/permissions.yaml` (workspace scope, stored outside the repository) and from an administrator `managed-settings.json` (`/Library/Application Support/Kiro/`, `/etc/kiro/`, `C:\ProgramData\Kiro\`; deny and ask only). `$KIRO_HOME` replaces `~/.kiro`. `permissions.yml` is never read (KIRO-026). A repository-local `.kiro/settings/permissions.yaml` is linted as a template; Kiro does not read it (KR-PM-009). The engine's parser is strict: a fatal problem drops every rule of the file and the session fails closed, denying all tool calls until the file is fixed. An unknown capability, and an unknown preset only skip that entry. All corrections below are manual because permissions affect access.

<a id="kr-pm-001"></a>
### KR-PM-001 [HIGH] Invalid Kiro Permissions Document
**Requirement**: A permissions document MUST parse (YAML for `.yaml`/`.yml`, strict JSON otherwise) to a mapping with a `rules` array whose entries are mappings. `rules: []` is valid.
**Detection**: Flag parse errors (duplicate keys included), an empty or comment-only file, a non-mapping document, a missing or non-array `rules`, and non-mapping rule entries. Each is fatal: Kiro rejects the file and fails closed.
**Fix**: No auto-fix - repair the document shape without guessing access policy.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/cli/v3/permissions, kiro.dev/docs/enterprise/governance/permissions

<a id="kr-pm-002"></a>
### KR-PM-002 [HIGH] Invalid Kiro Permission Capability
**Requirement**: Each rule MUST have a case-sensitive string `capability` the engine knows: `fs_read`, `fs_write`, `shell`, `web_fetch`, `web_search`, `mcp`, `subagent`, `skill`, `power`, `context`, `diagnostics`, `workflow` (accepted by the engine, not listed on kiro.dev), `sandbox_network`, or the meta-capabilities `all`, `builtin`, `filesystem`.
**Detection**: A missing or non-string capability is fatal for the file. An unknown capability string (for example `*` or `execute_bash`) makes Kiro skip that rule before reading its other fields; problems in the rest of such a rule are reported by KR-PM-003..005 as warnings because they become fatal once the capability is fixed.
**Fix**: No auto-fix - choose the intended capability after reviewing access scope.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/cli/v3/permissions

<a id="kr-pm-003"></a>
### KR-PM-003 [HIGH] Invalid Kiro Permission Effect
**Requirement**: Each rule MUST have a string `effect` of `allow`, `deny`, `ask` or `evaluate` ("Both scopes support all effects (`deny`, `ask`, `allow`, and `evaluate`)"); an administrator `managed-settings.json` may use only `deny` and `ask`.
**Detection**: A missing, wrong-type or unknown effect (`permit`, `Allow`) and an `allow` or `evaluate` rule in managed-settings.json are fatal (error).
**Fix**: No auto-fix - explicitly select the intended access decision.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/cli/v3/permissions, kiro.dev/docs/enterprise/governance/permissions

<a id="kr-pm-004"></a>
### KR-PM-004 [HIGH] Invalid Kiro Permission Patterns
**Requirement**: Optional `match` and `exclude` MUST be arrays of strings. Omitting `match` means every resource.
**Detection**: Flag a scalar, mapping, null, or any non-string array member; each is fatal for the file. `match: ["git *"]` is valid; `match: "git *"` is not.
**Fix**: No auto-fix - supply string arrays after reviewing their scope.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/cli/v3/permissions

<a id="kr-pm-005"></a>
### KR-PM-005 [HIGH] Unknown Field in Kiro Permission Rule
**Requirement**: A rule MUST contain only `capability`, `effect`, `match` and `exclude`.
**Detection**: Any other key in a rule (`comment`, `note`, `description`) is fatal: the engine reports "Unknown field(s) ... in rule N" and rejects the file. kiro.dev documents the same for administrator files ("Rules with extra fields not in the schema cause the entire file to be rejected").
**Fix**: No auto-fix - remove the field or move the note into a YAML comment.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/enterprise/governance/permissions

<a id="kr-pm-006"></a>
### KR-PM-006 [HIGH] Invalid Kiro Permission Policy Presets
**Requirement**: The optional top-level `policies` list MUST be an array of preset id strings: `allow-all`, `edit-workspace`, `read-workspace`, `read-all`, `read-only-shell`, `dev-shell`, `approve-for-me`.
**Detection**: A non-array `policies` or a non-string entry is fatal (error). An unknown preset id is skipped (warning). In managed-settings.json every preset is skipped because presets contain allow rules (and, for `approve-for-me`, evaluate rules) (warning). The permissions reference's preset table lists `approve-for-me` as "The `edit-workspace` and `read-only-shell` sets, plus an `evaluate` rule for every capability".
**Fix**: No auto-fix - list valid preset ids or write explicit rules.
**Source**: kiro.dev/docs/permissions ("Policy presets"), kiro.dev/docs/cli/v3/permissions, kiro.dev/changelog/cli

<a id="kr-pm-007"></a>
### KR-PM-007 [MEDIUM] Kiro Permission Pattern Has No Effect
**Requirement**: Patterns SHOULD use the resource form Kiro compares for the capability and target paths an allow rule can open.
**Detection**: Warn on an `mcp` pattern that starts with `@` (resources are `server/tool`; `@server` is the CLI 2.x tools selector form), a `web_fetch` pattern containing `://` or `/` (rules are compared with the URL host name, as read from the V3 engine; for example the upgrader's `https://docs.aws.amazon.com/*`), a `web_search` or `diagnostics` match pattern other than `*` (those requests carry no other resource), and an `fs_write` allow for `.git`, `.vscode`, `.kiroignore`, `*.code-workspace` or the `.kiro` agents, hooks, workflows, powers, settings and workspace-roots directories, which Kiro always asks about or denies whatever allow rule exists.
**Fix**: No auto-fix - rewrite the pattern (`@github` becomes `github/*`, `https://docs.example.com/*` becomes `docs.example.com`) or remove the ineffective allow.
**Source**: kiro.dev/docs/permissions ("Pattern matching", "Default behavior"), kiro.dev/docs/enterprise/governance/permissions

<a id="kr-pm-008"></a>
### KR-PM-008 [MEDIUM] Empty Kiro Permission match List Matches Everything
**Requirement**: A rule meant to cover specific resources SHOULD list them; `match: []` is treated like an omitted `match` (and like `["*"]`).
**Detection**: Warn on `match: []`, which applies the rule's effect to every resource of the capability (an `allow` rule allows everything).
**Fix**: No auto-fix - list the intended resources, or omit `match` to make the full scope explicit.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/cli/v3/permissions

<a id="kr-pm-009"></a>
### KR-PM-009 [LOW] Kiro Does Not Read This Permissions File
**Requirement**: Policies take effect only in the locations Kiro reads.
**Detection**: Info for a permissions file outside `<kiro>/settings/` and `<kiro>/workspace-roots/<hash>/` (`<kiro>` = `~/.kiro`, `$KIRO_HOME`, or another account's `/home/<user>/.kiro` or `/Users/<user>/.kiro`), for a managed-settings.json outside its operating-system path, and for a `permissions.json` next to a `permissions.yaml` (the YAML file is read instead).
**Fix**: No auto-fix - install the policy where Kiro reads it, or keep the file as a template.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/cli/v3/permissions

<a id="kr-pm-010"></a>
### KR-PM-010 [MEDIUM] Unrestricted Kiro Allow Rule for a Write-Capable Capability
**Requirement**: Allow rules for `shell`, `fs_write`, `filesystem`, `mcp`, `all` and `builtin` SHOULD name the commands, paths or servers they cover ("Use specific patterns over wildcards", "Start restrictive").
**Detection**: Warn on an `allow` rule for one of these capabilities whose `match` is omitted or only `*` / `**` and that has no `exclude`. `match: []` is KR-PM-008.
**Fix**: No auto-fix - list what the agent needs, or add exclude patterns.
**Source**: kiro.dev/docs/permissions, kiro.dev/docs/custom-agents/configuration-reference ("Security best practices")

<a id="kr-pm-011"></a>
### KR-PM-011 [MEDIUM] Unsupported Pattern Syntax in Kiro Shell, Web or MCP Rule
**Requirement**: Shell, web and MCP patterns MUST use only `*` as a wildcard; `**`, `?` and character classes are not supported.
**Detection**: Warn on a `shell`, `web_fetch`, `web_search` or `mcp` pattern containing `**` (treated as `*`), `?` or `[...]` (matched literally). File-system patterns support these globs and are not checked.
**Fix**: No auto-fix - rewrite the pattern with `*`.
**Source**: kiro.dev/docs/permissions ("Pattern matching")

<a id="kr-pm-012"></a>
### KR-PM-012 [MEDIUM] Shadowed Kiro sandbox_network Deny
**Requirement**: A specific `sandbox_network` deny SHOULD come before a broader allow that also matches; host rules are first-match in order.
**Detection**: Within one file, warn on a `sandbox_network` deny whose host an earlier `sandbox_network` allow already matches (omitted match, `*`, or a `*` pattern such as `*.example.com`) without excluding it.
**Fix**: No auto-fix - move the deny before the allow.
**Source**: kiro.dev/docs/permissions ("Sandbox network rules")

---

## KIRO MCP RULES

Kiro reads MCP servers from `~/.kiro/settings/mcp.json` and `<workspace>/.kiro/settings/mcp.json`, from a legacy power's `mcp.json` (next to `POWER.md`) and from an Agent Plugins power's `mcp.json` (next to `plugin.json`). Kiro CLI 2.x (the V2 engine) parses settings files with strict JSON and rejects the whole file when any field has the wrong type; the V3 engine accepts comments and trailing commas and skips only an invalid server. Severity follows the targeted engines: a condition fatal in every targeted engine is an error, fatal in one engine a warning naming it. Pin the engine with `[tool_versions] kiro`. Powers are V3 only.

<a id="kr-mcp-001"></a>
### KR-MCP-001 [HIGH] Kiro MCP Config Fails to Load
**Requirement**: An mcp.json MUST parse and contain an `mcpServers` object, and each server MUST define `command` (local) or `url` (remote).
**Detection**: Error on invalid JSON, a missing or non-object `mcpServers` (Kiro loads no server from the file), and a server with neither `command` nor `url` (skipped; `"disabled": true` and `"type": "registry"` servers are exempt). Comments or trailing commas are accepted by the V3 engine in settings files but make Kiro CLI 2.x reject the file (warning naming V2, or an error when V2 is pinned). Power mcp.json files are read with `JSON.parse` (plain JSON); for a legacy power with a POWER.md, parse and `mcpServers` problems are reported once, by KR-PW-004 on the POWER.md.
**Fix**: No auto-fix - repair the JSON or define `command` or `url`.
**Source**: kiro.dev/docs/mcp/configuration, kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-mcp-002"></a>
### KR-MCP-002 [MEDIUM] Hardcoded Secret in Kiro MCP Server Config
**Requirement**: Credentials in MCP `env`, `headers` and `args` SHOULD use `${VAR}` expansion instead of plaintext ("Never hardcode API keys or tokens in configuration files"; powers: "Use environment variables for API keys and secrets").
**Detection**: Warn when an `env` or `headers` entry whose name denotes a credential (API_KEY, SECRET, TOKEN, PASSWORD, PAT, Authorization, ...; not names ending in DIR, PATH, URL, NAME and similar) holds a value that looks like a real secret, and on command-line credentials in `args` (`--api-key=VALUE`, `--token VALUE`, `Authorization: Bearer VALUE`). References (`${VAR}`, `$VAR`, `%VAR%`), placeholders (`YOUR_API_KEY`, `your-token-here`, `<KEY>`, an upper-case variable name), file paths and values shorter than 8 characters are not flagged. A `Bearer` / `Basic` / `Token` scheme prefix is skipped. Settings, legacy power and Agent Plugins mcp.json files are checked.
**Fix**: No auto-fix - move the secret to an environment variable and reference it as `${NAME}`.
**Source**: kiro.dev/docs/mcp/configuration, kiro.dev/docs/mcp/security, kiro.dev/docs/powers/create

<a id="kr-mcp-003"></a>
### KR-MCP-003 [MEDIUM] Kiro MCP Command Includes Arguments
**Requirement**: `command` SHOULD name only the executable; arguments belong in `args` (which is optional, `[]` included).
**Detection**: Warn when `command` contains whitespace and its first word has no path separator or quote (`"npx -y @scope/server"`). Kiro starts the command without a shell (Kiro CLI 2.x on every platform, the V3 engine through cross-spawn on macOS and Linux), so such a server fails to start. Paths with spaces and commands containing `${` are not flagged.
**Fix**: No auto-fix - split the command into `command` and `args`.
**Source**: kiro.dev/docs/mcp/configuration

<a id="kr-mcp-004"></a>
### KR-MCP-004 [HIGH] Invalid Kiro MCP Server URL
**Requirement**: A remote server `url` MUST be a valid `https://` URL, or `http://` for localhost, 127.0.0.1 or ::1.
**Detection**: Error on a URL that does not parse and on another scheme (`ws://`, `wss://`, `sse://`, `ftp://`) for a non-local host, which the V3 engine rejects and an HTTP transport cannot use. A non-HTTP scheme on a loopback host is a warning (the V3 engine accepts it at load, but kiro.dev documents only HTTPS and localhost HTTP). URLs containing `${VAR}` are not checked (expanded first). Checked only when `url` is the transport (no `command`).
**Fix**: No auto-fix - correct the URL.
**Source**: kiro.dev/docs/mcp/configuration

<a id="kr-mcp-005"></a>
### KR-MCP-005 [MEDIUM] Duplicate Kiro MCP Server Name in One File
**Requirement**: A server name SHOULD appear once per `mcpServers` object.
**Detection**: Warn on the earlier definition of a repeated name; JSON keeps the last one, so the earlier entry is silently ignored. Same-named servers in different files are documented overrides and are not flagged.
**Fix**: No auto-fix - remove or rename one definition.
**Source**: kiro.dev/docs/mcp/configuration

<a id="kr-mcp-006"></a>
### KR-MCP-006 [MEDIUM] Invalid OAuth Configuration
**Requirement**: An `oauth` block SHOULD be used on an HTTP(S) remote server. `clientId` and `clientSecret` SHOULD be non-empty, `clientSecret` requires `clientId`, `redirectUri` SHOULD be `:port`, `localhost:port`, `127.0.0.1:port` or `http://localhost:port[/path]` (port 1-65535, no query or fragment), and `clientMetadataUrl` SHOULD be an https URL with a path. `clientId` is optional (dynamic client registration).
**Detection**: Warn on the problems above, on `clientMetadataUrl` together with `clientId` ("When a `clientId` is present, Kiro uses it and never consults `clientMetadataUrl`") and on `clientMetadataUrl` without a pinned `redirectUri` ("an unpinned callback is rejected on every connect"). An invalid `redirectUri` or `clientMetadataUrl` makes the V3 engine skip the server (warning naming V3, error when V3 is pinned). Wrong value types are KR-MCP-007.
**Fix**: No auto-fix - correct the OAuth fields or remove the block.
**Source**: kiro.dev/docs/mcp/configuration, kiro.dev/changelog/cli/2-12/

<a id="kr-mcp-007"></a>
### KR-MCP-007 [HIGH] Invalid Kiro MCP Server Field Type
**Requirement**: Server fields MUST have the documented types: `command`, `url`, `cwd`, `type` strings; `args`, `disabledTools`, `autoApprove`, `oauthScopes` arrays of strings; `env`, `headers` objects of strings; `disabled`, `waitForReady` booleans; `timeout` a whole number of milliseconds of at least 1; `versionNegotiation` `"auto"` or `"legacy"`; `oauth` an object with string `clientId`, `redirectUri`, `clientMetadataUrl`, `clientSecret` and a string-array `oauthScopes`.
**3.5.0 refresh**: `oauth.mode` joins the typed `oauth.*` fields as a string: "How Kiro IDE (1.4.236 or later) or a Kiro CLI V3 session (3.5.0 or later) gets the server's token: `browser` (default), `enterprise`, or `auto`. ... Kiro CLI V2 sessions ignore it" (MCP configuration reference, "OAuth properties", verified 2026-11-20). Only a V3 session fails on a wrong type; V2 ignores the key, so the finding is V3-only, and a Kiro pin below 3.5.0 skips the type check entirely because the pre-3.5.0 V3 contract strips the unknown field. The documented `browser`/`enterprise`/`auto` value set is not enforced because no vendor source states what an unrecognized value does. The 3.5.0 top-level `identityProvider` block (issuer/clientId/...) needs no rule change: it is read only from the user-level `mcp.json`, and the settings-file variant has no unknown-top-level-key rule.
**Detection**: Kiro CLI 2.x rejects the whole file on any wrong type it reads (`null` included, except for `env`, `type` and `oauth`), observed with `kiro-cli mcp list` 2.32.1; the V3 engine skips the server (`null` never passes). Severity follows the engines each value fails in, for example `timeout: 0` fails only in V3 and `timeout: 1.5` only in V2. A server entry that is not an object is an error.
**Fix**: No auto-fix - write the value with the documented type.
**Source**: kiro.dev/docs/mcp/configuration, kiro.dev/docs/custom-agents/configuration-reference, kiro.dev/changelog/cli

<a id="kr-mcp-008"></a>
### KR-MCP-008 [HIGH] Kiro MCP Remote URL Uses Plain HTTP
**Requirement**: A remote server on a host other than localhost, 127.0.0.1 or ::1 MUST use `https://`.
**Detection**: The V3 engine skips such a server ("must use https or a localhost url"); Kiro CLI 2.x does not check. Warning naming V3 when both engines are targeted, error when V3 is pinned, nothing when 2.x is pinned.
**Fix**: No auto-fix - switch the endpoint to HTTPS.
**Source**: kiro.dev/docs/mcp/configuration

<a id="kr-mcp-009"></a>
### KR-MCP-009 [MEDIUM] Unexpanded Variable Reference in Kiro MCP Config
**Requirement**: Environment references SHOULD use `${NAME}`, the only form Kiro expands.
**Detection**: Warn on a bare `$NAME`, `${env:NAME}` / `${input:...}` and VS Code variables such as `${workspaceFolder}` in `command`, `args`, `url`, `cwd`, `env` and `headers` values; the server receives the text literally. Arguments passed to a shell command (`bash -c ...`) are not checked. Skipped when only Kiro CLI 2.x is targeted (its expansion beyond `${NAME}` is undocumented).
**Fix**: No auto-fix - use `${NAME}` or write the value out.
**Source**: kiro.dev/docs/mcp/configuration, kiro.dev/changelog/cli/2-4/

<a id="kr-mcp-010"></a>
### KR-MCP-010 [LOW] Unknown Kiro MCP Server Field
**Requirement**: Server entries SHOULD use only fields Kiro reads.
**Detection**: Info for any other field (`transport`, `description`, typos such as `evn`), with a suggestion when it is close to a known field. Kiro ignores these fields.
**Fix**: No auto-fix - remove the field or correct its spelling.
**Source**: kiro.dev/docs/mcp/configuration, kiro.dev/docs/custom-agents/configuration-reference

<a id="kr-mcp-011"></a>
### KR-MCP-011 [LOW] Kiro MCP Server Has Both command and url
**Requirement**: A server SHOULD define either `command` or `url`.
**Detection**: Info when both are set; the V3 engine starts the command and ignores `url`.
**Fix**: No auto-fix - keep the transport you intend.
**Source**: kiro.dev/docs/mcp/configuration

<a id="kr-mcp-012"></a>
### KR-MCP-012 [HIGH] Agent Plugins mcp.json Schema Missing or Mismatched
**Requirement**: A power's Agent Plugins mcp.json MUST set `$schema` to `https://agent-plugins.org/schemas/1.x.y/mcp.schema.json` with the same version as its plugin.json.
**Detection**: Error when `$schema` is missing, not an Agent Plugins MCP schema, or targets another version than plugin.json; Kiro then loads none of the power's servers.
**Fix**: No auto-fix - set the matching `$schema`.
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/mcp.schema.json

<a id="kr-mcp-013"></a>
### KR-MCP-013 [HIGH] Unknown Top-Level Field in Agent Plugins mcp.json
**Requirement**: A power's Agent Plugins mcp.json MUST contain only `$schema` and `mcpServers` at the top level.
**Detection**: Error on any other top-level key; Kiro disables all of the power's MCP servers.
**Fix**: No auto-fix - remove the field.
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/mcp.schema.json

<a id="kr-mcp-014"></a>
### KR-MCP-014 [HIGH] Invalid Agent Plugins MCP Server Entry
**Requirement**: Each Agent Plugins server MUST set `type` to `stdio`, `streamable-http` or `sse`. A stdio server takes only `type`, `command` (a bare executable name or a `./` path inside the power), `args`, `env` (no `PLUGIN_ROOT` / `PLUGIN_DATA`) and `cwd` (starting with `./`, `${PLUGIN_ROOT}` or `${PLUGIN_DATA}`, without `..`). A remote server takes only `type`, `url` (http or https, https for a non-local host, no user info or fragment) and `headers` (strings, no names differing only in case). Kiro-specific fields such as `disabled`, `autoApprove` and `disabledTools` are not part of the format.
**Detection**: Error on the first reason the loader skips the server. For Kiro CLI 3.7.1 and newer, this includes HTTP field names outside the token grammar and field values with control characters other than a tab. The check reports the affected server entry independently.
**Fix**: No auto-fix - follow the Agent Plugins MCP schema.
**Source**: kiro.dev/docs/powers/create, agent-plugins.org/schemas/1.0.0/mcp.schema.json, github.com/kirodotdev/powers power-builder migrate-plugin

<a id="kr-mcp-015"></a>
### KR-MCP-015 [MEDIUM] Kiro MCP autoApprove Wildcard
**Requirement**: `autoApprove` SHOULD list specific trusted tools; Kiro advises auto-approving only tools that do not have write access to sensitive systems, come from trusted sources and have limited scope.
**Detection**: Warn when `autoApprove` contains `"*"`, which approves every tool of the server without prompting (Kiro IDE; Kiro CLI V3 approves MCP tools through permission rules and ignores `autoApprove`).
**Fix**: No auto-fix - list the tool names to auto-approve.
**Source**: kiro.dev/docs/mcp/security ("Auto-approval guidelines"), kiro.dev/docs/mcp/configuration

---

## KIRO CLI SETTINGS RULES

Rules for the Kiro CLI settings files `~/.kiro/settings/cli.json` (global, `$KIRO_HOME/settings/cli.json` when set) and `<workspace>/.kiro/settings/cli.json`: a flat JSON object keyed by dotted setting names that `kiro-cli settings <key> <value>` and `/settings` write. The key list and types are those of `kiro-cli settings list --all` 2.32.1 (140 keys). A wrongly typed value is not coerced; Kiro keeps the default. Kiro CLI does not read `.kiro/settings.json`.

<a id="kr-set-001"></a>
### KR-SET-001 [MEDIUM] Invalid toolSearch.enabled Value
**Requirement**: `toolSearch.enabled` SHOULD be a boolean (true or false); other values are not read.
**Detection**: Warn on a non-boolean top-level `toolSearch.enabled` (the last occurrence when the key repeats).
**Fix**: [AUTO-FIX, unsafe] Replace an exact quoted `"true"`/`"false"` (any case) with the JSON boolean, on the value span of the top-level key. Unsafe because Kiro ignores the quoted value today, so the conversion activates the setting.
**Source**: kiro.dev/docs/reference/settings, kiro.dev/docs/mcp/tool-search/

<a id="kr-set-002"></a>
### KR-SET-002 [MEDIUM] Invalid toolSearch.minPct Value
**Requirement**: `toolSearch.minPct` SHOULD be a number from 0 to 100 (default 5; 0 means always active; the V3 engine accepts only 0 to 100).
**Detection**: Warn on a non-number, a negative value and a value above 100.
**Fix**: [AUTO-FIX, unsafe] Replace a quoted plain decimal (`"5"`, `"2.5"`) with the bare number. Exponents, signs, leading zeros and out-of-range values are left manual, so the result always parses.
**Source**: kiro.dev/docs/reference/settings, kiro.dev/docs/mcp/tool-search/

<a id="kr-set-003"></a>
### KR-SET-003 [MEDIUM] Invalid toolSearch.minTokens Value
**Requirement**: `toolSearch.minTokens` SHOULD be a non-negative integer (default 50000; 0 means always active).
**Detection**: Warn on a non-number, a negative value and a fractional value.
**Fix**: [AUTO-FIX, unsafe] Replace a quoted plain integer (`"50000"`) with the bare integer.
**Source**: kiro.dev/docs/reference/settings, kiro.dev/docs/mcp/tool-search/

<a id="kr-set-004"></a>
### KR-SET-004 [HIGH] Unparseable Kiro CLI Settings File
**Requirement**: cli.json MUST be strict JSON with a top-level object.
**Detection**: Error on a syntax error, comments, trailing commas, an empty file or a non-object root. kiro-cli 2.32.1 then exits with "failed to parse" for every command, chat included, for a global or a workspace file.
**Fix**: No auto-fix - repair the JSON.
**Source**: kiro.dev/docs/reference/settings

<a id="kr-set-005"></a>
### KR-SET-005 [LOW] Unknown Kiro CLI Setting
**Requirement**: Keys SHOULD be Kiro CLI settings (`kiro-cli settings` refuses to write other keys).
**Detection**: Info for any other top-level key (`chat.autoCompact`, third-party keys), with a suggestion for a close or known spelling. Kiro ignores these keys.
**2.34 reference refresh**: `chat.workflowLaunch` is a documented string setting with `when-asked`, `large-tasks` and `delegate-all` choices. KR-SET-008/009 check its type and choices; no undocumented scope restriction is inferred.
**2.35 changelog refresh**: `app.warnOnElevatedPrivileges` is a documented boolean setting ("turn the warning off with `kiro-cli settings app.warnOnElevatedPrivileges false`", CLI 2.35.0 changelog). The settings reference now says it "is global; a workspace's `.kiro/settings/cli.json` cannot override it", so KR-SET-011 applies.
**2.36 reference refresh**: `acp.agentEngine` is a documented global string setting, the harness `kiro-cli acp` starts: "`v3`, `v2`, or `v1` (Kiro CLI 2.36 or later)". KR-SET-009 checks its choices.
**3.2.0 changelog refresh**: `chat.keybindings.viewDiagram` is a documented string setting ("Change the key with chat.keybindings.viewDiagram", CLI 3.2.0 changelog, 2026-11-10; opens the newest wide Mermaid diagram on its own screen). Added to the settings table and the not-loaded list, following the other `chat.keybindings.*` string settings.
**3.5.0 changelog refresh**: `auth.portalUrl` is a documented string setting: "Set `auth.portalUrl` and `kiro-cli login` opens that portal in your browser instead of the default one. Administrators can set the portal for their users through the `AuthPortalUrl` policy or `auth_portal_url` in `managed-settings.json`" (CLI 3.5.0 changelog, verified live 2026-11-20; the settings reference table has not caught up yet). Added to the settings table as a string. The managed-settings surfaces need no rule change: KR-PM validates only `rules` and `policies`, and Kiro "ignores" extra keys in the managed `settings` object by design (sign-in controls reference, "Validation and error handling").
**3.6.0 changelog refresh**: `chat.notificationSound` is a documented boolean setting ("Play Kiro's tone with each notification. Global only", settings reference; the CLI's notification controls "write `chat.enableNotifications`, `chat.notificationMethod`, and `chat.notificationSound`", CLI chat settings). Pins below 3.6.0 treat this key as unknown (KR-SET-005). From 3.6.0, or without a pin, the boolean and global-only checks apply (KR-SET-008 and KR-SET-011).
**3.10.0 changelog refresh**: `chat.mouseCapture` is a string setting ("Set `chat.mouseCapture` to `off`" to keep mouse handling in the terminal or tmux). Pins below 3.10.0 treat it as unknown; from 3.10.0, or without a pin, KR-SET-008 checks that it is a string. The settings reference now has a row (read 2026-12-23): the values are `on` and `off` (KR-SET-009) and the key is global only (KR-SET-011).
**3.13.0 changelog refresh**: 22 documented settings from 3.9.0 to 3.13.0 join the table (settings, chat settings, themes, permissions and kmux pages, read 2026-12-23). A pin below a setting's first documented version treats it as unknown. 3.9.0: `chat.enableAutoBackground`. 3.10.1: `chat.codeReviewLaunch`. 3.11.1: `chat.enableMcpAppViews`, `chat.mcpAppPreview`, `chat.keybindings.openMcpAppView`. 3.12.0: `chat.keybindings.kmuxPrefix`, `chat.keybindings.kmuxKeys`, `chat.kmux.idleStopMinutes`, `chat.theme`, `chat.activityTray`, `chat.surveyPrompt`, `chat.codeWrap`, `chat.syntaxHighlight`, `chat.mcpInitLine`, `chat.startupAnnouncement`, `chat.notificationStyle`. 3.13.0: `approveForMe.breakerConsecutiveSteps`, `approveForMe.breakerTotalBlocks`. The kmux page gives no first version for `chat.sessionAwareness`, `chat.sessionMessaging`, `chat.localSessions` and `chat.cloudSessions`, so no pin hides them. No page gives a scope for those four or for `chat.codeReviewLaunch`, so KR-SET-011 does not report them; the stored values of `chat.codeReviewLaunch` are not documented either, so KR-SET-009 does not check it.

**Fix**: No auto-fix - correct or remove the key.
**Source**: kiro.dev/docs/reference/settings

<a id="kr-set-006"></a>
### KR-SET-006 [MEDIUM] Config Section Misplaced in Kiro CLI Settings
**Requirement**: Sections of other Kiro files SHOULD NOT be pasted into cli.json.
**Detection**: Warn on top-level `mcpServers`/`powers` (belongs in .kiro/settings/mcp.json), `hooks` (agent or .kiro/hooks), `rules`/`permissions`/`policies` (permissions.yaml) and agent fields (`tools`, `allowedTools`, `toolsSettings`, `resources`, `prompt`, `includeMcpJson`); they have no effect here.
**Fix**: No auto-fix - move the section to the file Kiro reads it from.
**Source**: kiro.dev/docs/reference/settings, kiro.dev/docs/mcp/configuration

<a id="kr-set-007"></a>
### KR-SET-007 [MEDIUM] Nested Kiro CLI Settings Object
**Requirement**: Settings SHOULD be written as flat dotted keys.
**Detection**: Warn on a top-level object such as `{"toolSearch": {"enabled": true}}` whose nested paths are settings; Kiro reads only `"toolSearch.enabled"`, so the nested values stay unset (observed with kiro-cli 2.32.1).
**Fix**: No auto-fix - rewrite each setting as a dotted key.
**Source**: kiro.dev/docs/reference/settings

<a id="kr-set-008"></a>
### KR-SET-008 [MEDIUM] Kiro CLI Setting Has Wrong Value Type
**Requirement**: Each setting SHOULD have its declared type (boolean, number, string, array of strings, object).
**Detection**: Warn when a known setting other than `toolSearch.*` has another type, for example `"chat.enableKnowledge": "yes"` or `"cleanup.periodDays": "7d"`. Kiro does not read the value and keeps the default.
**Fix**: [AUTO-FIX, unsafe] Convert an exact quoted `"true"`/`"false"` for a boolean setting, or a quoted plain integer for a number setting, on the exact value span. Unsafe because it activates a value Kiro ignores today.
**Source**: kiro.dev/docs/reference/settings

<a id="kr-set-009"></a>
### KR-SET-009 [MEDIUM] Unrecognized Kiro CLI Setting Value
**Requirement**: Settings with documented values SHOULD use one of them.
**Detection**: Warn on values outside the documented sets: `chat.agentEngine` (v1, v2, v3), `acp.agentEngine` (v1, v2, v3), `chat.uiMode` (lite, tui, structured), `chat.ui` (legacy, classic, tui), `chat.notificationMethod`, `chat.screenReader`, `chat.historyMode`, `chat.defaultInterruptBehavior`, `chat.modelPicker.sortBy`, `chat.sessionDashboard.scope`, `memory.mode`, `chat.mouseCapture` (on, off), `chat.mcpAppPreview` (auto, text, off), `chat.notificationStyle` (alert, plain), `compaction.excludeContextWindowPercent` (0-100), `chat.fullscreenWheelRows` (1-3), `chat.kmux.idleStopMinutes` (a whole number, at least 1), `approveForMe.breakerConsecutiveSteps` (0-10) and `approveForMe.breakerTotalBlocks` (0-100).
**Fix**: No auto-fix - choose a documented value.
**Source**: kiro.dev/docs/reference/settings

<a id="kr-set-010"></a>
### KR-SET-010 [MEDIUM] Duplicate Kiro CLI Setting Key
**Requirement**: A key SHOULD appear once.
**Detection**: Warn on the earlier occurrence of a repeated top-level key; Kiro keeps only the last value (observed with kiro-cli 2.32.1). Other KR-SET rules check the last value.
**Fix**: No auto-fix - remove one occurrence.
**Source**: kiro.dev/docs/reference/settings

<a id="kr-set-011"></a>
### KR-SET-011 [LOW] Global-Only Kiro CLI Setting in Workspace File
**Requirement**: Global-only settings SHOULD be set in `~/.kiro/settings/cli.json`.
**Detection**: Info when a workspace `.kiro/settings/cli.json` (any cli.json outside `~/.kiro` or `$KIRO_HOME`) sets one of the keys `kiro-cli settings --workspace` refuses ("cannot be overridden at workspace level"), for example `chat.uiMode`, `chat.agentEngine` or `telemetry.enabled`; Kiro ignores the workspace value. `chat.enableAutoAgentUpgrade` is one of them; since 2.37 users set it themselves, so it no longer marks a file as a copy of the global file.
**Fix**: No auto-fix - move the key to the global file.
**Source**: kiro.dev/docs/reference/settings

<a id="kr-set-012"></a>
### KR-SET-012 [LOW] Classic-Only Kiro CLI Setting
**Requirement**: Settings for the retired Classic interface SHOULD be removed for Kiro CLI 3.0 or later. Vendor text: "Settings marked **classic only** configured the Classic interface. In Kiro CLI 3.0.0 or later, Classic no longer runs for interactive chat, so these settings have no effect in a terminal UI session." (settings reference)
**Detection**: Info for a classic-only key in any Kiro `cli.json` (`chat.diffTool`, `chat.editMode`, `chat.disableMarkdownRendering`, `chat.enableHistoryHints`, `chat.enableContextUsageIndicator`, `chat.enableTangentMode`, `introspect.tangentMode`, `chat.enableCheckpoint`, `chat.enableDelegate` and the Classic key bindings `chat.skimCommandKey`, `chat.autocompletionKey`, `chat.tangentModeKey`, `chat.delegateModeKey`), and for the values that selected or shaped Classic: `chat.agentEngine: "v1"` ("now opens the Classic upgrade prompt"), `chat.ui: "classic"` ("no longer runs for interactive chat") and `chat.uiMode: "structured"` ("has no effect in Kiro CLI 3.0.0 or later"). Not reported when `[tool_versions] kiro` pins 2.x. `chat.enableTodoList` is not marked classic only and is not reported.
**Fix**: No auto-fix - remove the setting, or pin Kiro to 2.x for a project that still runs Classic.
**Source**: kiro.dev/docs/reference/settings, kiro.dev/changelog/cli/3-0

<a id="kr-set-013"></a>
### KR-SET-013 [MEDIUM] Invalid compaction.autoCompactionThreshold Value
**3.3.0 changelog refresh**: Kiro CLI 3.3.0 made the auto-compaction threshold configurable: "The value is saved as `compaction.autoCompactionThreshold`, and a workspace `cli.json` can override it" (CLI changelog, "Choose when automatic compaction starts"), so the key is workspace-overridable and joins the known-settings list behind KR-SET-005 together with `chat.enableSessionRecap` (documented with 3.1.0).
**Requirement**: `compaction.autoCompactionThreshold` MUST be a number from 0 to 100 with at most two decimal places. Vendor text: "`kiro-cli settings` accepts 0 to 100 with at most two decimal places; interactive sessions apply the range the agent harness advertises" (settings reference). A wrong type is KR-SET-008's or KR-SET-009's finding.
**Detection**: Warning at the value in any Kiro `cli.json` when the number falls outside 0 to 100, or its literal has more than two decimal places.
**Fix**: No auto-fix - set a number from 0 to 100 with at most two decimal places, such as `70` or `82.5`.
**Source**: kiro.dev/docs/reference/settings, kiro.dev/changelog/cli

<a id="kr-wf-001"></a>
### KR-WF-001 [HIGH] Workflow Recipe Exceeds Kiro Limits
**Requirement**: A recipe MUST have at most 50 `step` nodes, nest nodes at most 8 levels deep, give every node a unique `id`, and use at most 50 `include` nodes.
**Detection**: Count step nodes, track nesting depth (a root-level node is depth 1) and node ids across the static recipe; report the first excess step, the first too-deep node, each duplicate id (at the duplicate), and an include count above 50.
**Fix**: No auto-fix (split the recipe or rename nodes)
**Source**: kiro.dev/docs/workflows/authoring ("Node types", "Validate before launch")

<a id="kr-wf-002"></a>
### KR-WF-002 [HIGH] Invalid Workflow Repeat Cap
**Requirement**: Every `repeat` MUST set `maxIterations` (a positive integer, at most 1000) and `onMaxIterations` (`abort`, `continue` or `pause`), and MUST NOT set both `stopCondition` and `stopWhen`.
**Detection**: Check each repeat node for the two required fields, the integer range and the enum, and for both stop forms.
**Fix**: No auto-fix (choose the cap and its behavior deliberately)
**Source**: kiro.dev/docs/workflows/authoring ("Node types", "Repeat", "Define stop conditions", "Authoring checklist")

<a id="kr-wf-003"></a>
### KR-WF-003 [MEDIUM] Workflow Recipe Suffix Conflict
**Requirement**: A recipe name SHOULD use one suffix. When `<name>.workflow.json` exists, Kiro loads it and reports `<name>.workflow.yaml` / `.workflow.yml` as a conflict.
**Detection**: For a `.workflow.yaml` or `.workflow.yml` recipe, check for a `.workflow.json` sibling with the same stem.
**Fix**: No auto-fix (delete or rename one file)
**Source**: kiro.dev/docs/workflows/authoring (introduction)

<a id="kr-wf-004"></a>
### KR-WF-004 [HIGH] Invalid Workflow Recipe Document
**Requirement**: A recipe MUST parse (JSON for `.workflow.json`, YAML otherwise) and match the workflow schema, or Kiro does not load it: an object with a string `name` and a `steps` array; `inputs` an object of string type hints; each node an object with a `type` of `step`, `sequence`, `repeat`, `parallel`, `watch` or `include`, a string `id`, and its required fields (`step`: `agent`, `prompt`; `sequence`/`repeat`: `steps`; `parallel`: `branches`, `joinPolicy` of `all`, `allSettled` or `any`; `watch`: `handler`; `include`: `path`).
**Detection**: Report parse errors at the parser's location and schema violations at the node: wrong types (`captureOutput`, `artifacts`, `modelId`, `effortLevel`, `config`, `idleTimeoutSec`), the removed step `input` field, unknown keys and malformed ids or paths in `include` nodes (absolute path, `bundled://<name>` or `generated://<id>`; relative paths are rejected).
**Fix**: No auto-fix
**Source**: kiro.dev/docs/workflows/authoring ("Root fields", "Node types", "Configure a step"); Kiro V3 recipe schema

<a id="kr-wf-005"></a>
### KR-WF-005 [HIGH] Interactive Workflow Step Inside Parallel
**Requirement**: A step with `completion` (interactive) MUST NOT be nested inside a `parallel` node.
**Detection**: Report a step that has `completion` and a `parallel` ancestor.
**Fix**: No auto-fix (move the step outside the parallel node)
**Source**: kiro.dev/docs/workflows/authoring ("Parallel")

<a id="kr-wf-006"></a>
### KR-WF-006 [HIGH] Invalid Workflow Stop Condition
**Requirement**: A `stopCondition` or step `completion` MUST set at least one of `containsText`, `fileCheck` or `completionSignal` (`success`, `need_input`, `error`); a `fileCheck` takes exactly `path`, `jsonPath` (a dotted key path) and `value` (not an empty array). A `stopWhen` MUST be `<watchId>.terminal` naming a watch node of the recipe, or `{{expr}} contains <text>`.
**Detection**: Validate each stop condition, completion and `stopWhen` against those forms.
**Fix**: No auto-fix
**Source**: kiro.dev/docs/workflows/authoring ("Define stop conditions"); Kiro V3 `stopWhen` parser

<a id="kr-wf-007"></a>
### KR-WF-007 [HIGH] Invalid Workflow Template Reference
**Requirement**: A structured template (`{{previous.output}}`, `{{<id>.output}}`, `{{steps.<id>.output}}`, `{{artifacts.<name>}}`) MUST point to a producer that runs before the consumer, or the consuming step fails. `{{previous.output}}` needs an earlier sibling that captures output and cannot be used inside a parallel branch or a stop condition. A bare `{{name}}` that is not a declared input stays literal text.
**Detection**: Apply Kiro's happens-before rule to step prompts, artifact paths and stop-condition templates (errors); warn on undeclared bare inputs in step prompts, as Kiro does.
**Fix**: No auto-fix
**Source**: kiro.dev/docs/workflows/authoring ("Use template variables")

<a id="kr-wf-008"></a>
### KR-WF-008 [HIGH] Invalid Workflow Watch Configuration
**Requirement**: A `command` watch MUST set `config.command` to one static command line (no `{{...}}` template, no `args` key) and poll no faster than every 10 seconds; `commandTimeoutSec` is positive. A `github-pr` watch MUST set `config.prRef` or `config.url` and poll no faster than every 30 seconds.
**Detection**: Check the config of watch nodes with the built-in handlers; other handlers are checked by Kiro when the run is created.
**Fix**: No auto-fix
**Source**: kiro.dev/docs/workflows/authoring ("Watch")

<a id="kr-wf-009"></a>
### KR-WF-009 [MEDIUM] Workflow Loop Stop File Never Written
**Requirement**: The `fileCheck` file of a repeat's stop condition SHOULD be written by a step inside the loop, or the loop never stops before its cap.
**Detection**: Warn when no step prompt or artifact path inside the repeat contains the `fileCheck` path (Kiro logs the same warning).
**Fix**: No auto-fix
**Source**: kiro.dev/docs/workflows/authoring ("Repeat"); Kiro V3 recipe validation

---

## KIRO IGNORE FILE RULES

Rules for `.kiroignore` (workspace root or any subdirectory; Kiro CLI V3 and IDE) and the global `~/.kiro/settings/kiroignore`. Both use gitignore syntax.

<a id="kr-ign-001"></a>
### KR-IGN-001 [MEDIUM] Ineffective Kiro Ignore Negation
**Requirement**: A negation SHOULD NOT try to re-include a file below an excluded directory: "You cannot re-include a file if a parent directory is excluded."
**Detection**: For a negation that names its parent directories literally (`!secrets/public.txt`), report it when the file's other patterns leave one of those directories excluded (`secrets/`, `/secrets`, `**/secrets`), with gitignore semantics: the last matching pattern wins and shorter directories are checked first.
**Fix**: No auto-fix (exclude the directory's contents, for example `secrets/*`, instead of the directory)
**Source**: kiro.dev/docs/kiroignore ("Pattern syntax")

---

## KIRO REVIEWER RULES

Rules for the two files Kiro reviewer (Preview, Kiro CLI 3.8.1) reads at the repository root: "Add a `REVIEW.md` file at the root of your repository with guidance in your own words, and a `REVIEW_RULES.yaml` file for specific checks." (kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli). The reviewer has no docs page yet; the limits and the rule file format are in the README of its GitHub Action, kirodotdev/kiro-reviewer-action, read at commit 38343df463d6795ee92c5dd62e5be6299b925e33.

KR-RV-001 to KR-RV-006 use one gate. The file sits directly in the repository root: the project root of the run (the CLI takes the nearest directory with `.git` or `.agnix.toml` above the linted paths), or else the nearest directory above the file with a `.git` entry. Kiro is in use: it is a selected tool, or no tool is selected and the repository has a `.kiro/` directory between the file and the root, a `.kiro/` directory in a project below the root, or a workflow under `.github/workflows/` that names `kirodotdev/kiro-reviewer-action`. The project search covers a monorepo where Kiro works in `packages/api`: Kiro reviewer still reads both files from the repository root there (the action requires "the repository root (git rev-parse --show-toplevel)" and runs `git show <merge-base>:REVIEW_RULES.yaml` and `git show <merge-base>:REVIEW.md` at it, `src/collect/git.ts` at 38343df; its README says a matching pull request "is reviewed in full, not just the files under `services/payments/`"). The search goes four levels below the root and reads at most 2,000 directories. It does not enter: hidden directories and symbolic links; a directory of test data, examples, scaffolding, build output or other people's code; another repository (a submodule or a nested clone, a directory with a `.git` entry), whose `.kiro/` belongs to that repository; and what the `exclude` and `[files] exclude` patterns of the configuration match (`node_modules/**`, `.git/**` and `target/**` by default) or a `.gitignore` ignores. The `.gitignore` files honored are the one in the repository root and those in the directories between the root and the directory judged, with Git's rules (the nearer file wins, `!pattern` takes a directory back in), whether or not the root is a Git repository. A `.gitignore` above the repository root, `.ignore` files, `.git/info/exclude` and the global ignore file are not read. A project run differs there: its walk applies `.gitignore` only inside a Git repository and also reads parent `.gitignore` files and `.ignore` files. So a fixture's, a template's or a build output's `.kiro/` does not count. A `.kiro/` below the root that is itself ignored or excluded does not count either, in the search or between the file and the root: Kiro reviewer reads committed files, and a CI checkout does not have an ignored `.kiro/`. A `.kiro/` in the repository root counts even when it is ignored or excluded, as it has since 0.64.0. A directory is one of test data, examples, scaffolding, build output or other people's code by its name, ignoring case. The whole name is one of the names CC-RV-001 lists (`tests`, `fixtures`, `examples`, `vendor`, `node_modules` and the rest) or one of `template`, `templates`, `scaffold`, `scaffolds`, `scaffolding`, `boilerplate`, `boilerplates`, `skeleton`, `skeletons`, `starter`, `starters`, `blueprint`, `blueprints`, `fixture`, `e2e`, `mock`, `mocks`, `__mocks__`, `dist`, `build`, `out`, `output`, `target`, `coverage`, `tmp`, `temp`. Or a part of the name between `-`, `_`, `.` or spaces is `tests`, `fixture`, `fixtures`, `e2e` or `templates`, so `test-fixtures`, `integration-tests` and `project-templates` count. No other word counts as a part: `build-tools`, `my-starter-app`, `output-service`, `vendor-portal`, `external-api`, `test-platform`, `demo-app`, `sample-service`, `pods-operator` and `example.com` are searched and checked like any project. The search runs only when its answer is used: for the root `REVIEW.md` when Claude Code does not show (the file's type depends on it) or when the file is over the Kiro size limit, and for a `REVIEW_RULES.yaml` in the repository's own sources. A selected tool, a `.kiro/` between the file and the root, a reviewer workflow or a Kiro CLI pin without the reviewer settles the question without it. Within one validation run it runs once per repository root. KR-RV-007 uses the same root and the same test for Kiro, for a `REVIEW_RULES.yaml` below the root. A Kiro CLI pin that names only releases before 3.8.1 (`3.8.0`, or the release line `3.7`) has no reviewer and is not checked; `3.8`, `3` and `latest` can name 3.8.1 and are checked. With Kiro alone in the repository only the root `REVIEW.md` is treated as review instructions; a `REVIEW.md` elsewhere stays an ordinary Markdown file.

<a id="kr-rv-001"></a>
### KR-RV-001 [MEDIUM] REVIEW.md Over the Kiro Reviewer Limit
**Requirement**: The root `REVIEW.md` MUST be 131,072 bytes or less: "`REVIEW.md` is plain Markdown that Kiro reads alongside the diff, written the way you would brief a human reviewer. It is redacted before it is sent and limited to 128 KB." (kiro-reviewer-action README at commit 38343df). The action's `src/limits.ts` at that commit sets `rulesReviewMdBytes: 131_072` and `checkLimit` throws when the size is greater. A limit error ends the run with "This pull request was NOT reviewed" and, unless the workflow sets `fail-on-skipped: false`, a failed job. MEDIUM like the same limit on `REVIEW_RULES.yaml` (KR-RV-004): the reviewer is a preview with no docs page.
**Detection**: a root `REVIEW.md` whose content is over 131,072 bytes, under the gate above. Subdirectory files are not checked, since Kiro reads the root file only. The action measures the text after redaction, which agnix does not reproduce.
**Fix**: Manual - shorten the file
**Source**: github.com/kirodotdev/kiro-reviewer-action README at 38343df ("Give Kiro repository-specific guidance") and `src/limits.ts`, `src/main.ts` at the same commit, kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli

Rules for `REVIEW_RULES.yaml`, the rule file of Kiro reviewer (Preview, Kiro CLI 3.8.1). The free-form guidance file `REVIEW.md` is covered by KR-RV-001 above.

<a id="kr-rv-002"></a>
### KR-RV-002 [MEDIUM] Invalid Kiro Review Rules YAML
**Requirement**: `REVIEW_RULES.yaml` MUST be valid YAML: "An unknown field or invalid YAML fails the review with `UNSUPPORTED_RULE_FIELD` or `INVALID_RULES`." Kiro reviewer (Preview, Kiro CLI 3.8.1) reads the file at the repository root ("Add a `REVIEW.md` file at the root of your repository with guidance in your own words, and a `REVIEW_RULES.yaml` file for specific checks."). The reviewer has no docs page yet; the file format is described in the README of its GitHub Action, read at commit 38343df.
**Detection**: A YAML syntax error in a `REVIEW_RULES.yaml` that Kiro reads, under the gate at the top of this section (repository root, Kiro in use, no Kiro CLI pin below 3.8.1). A document that only some YAML parsers reject (repeated keys, several documents) is neither reported nor checked by the other KR-RV rules. All KR-RV rules use this gate.
**Fix**: No auto-fix (correct the YAML syntax)
**Source**: github.com/kirodotdev/kiro-reviewer-action README at 38343df ("Give Kiro repository-specific guidance"), kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli
**Parsing guards**: Before the document is built, the file passes the YAML nesting limit the other YAML validators apply (32 levels) and a bound on alias expansion (100,000 nodes with every alias counted as a copy of its anchor). A file past either is not checked by KR-RV-002 to KR-RV-006. A syntax error is still reported for a file within the nesting limit, since that parse builds nothing.

<a id="kr-rv-003"></a>
### KR-RV-003 [MEDIUM] Kiro Review Rule Without A Valid ID Or Rule Text
**Requirement**: Each entry of `custom-rules` MUST have a valid, unique `id` and a `rule`: "Each rule needs an `id` (letters, digits, `-` and `_`, at most 64 characters, unique) and a `rule` (at most 4,000 characters)."
**Detection**: A custom rule without an `id` or without a `rule` (absent, null or blank, or an entry that is not a mapping), an `id` with a character other than ASCII letters, digits, `-` and `_`, an `id` longer than 64 characters, and an `id` that an earlier rule already uses (ids are compared exactly, so `A` and `a` differ). An `id` that YAML reads as a number or a boolean is not judged: the README does not say how Kiro reads it.
**Fix**: No auto-fix (give the rule a unique id and a rule text)
**Source**: github.com/kirodotdev/kiro-reviewer-action README at 38343df ("Give Kiro repository-specific guidance")

<a id="kr-rv-004"></a>
### KR-RV-004 [MEDIUM] Kiro Review Rules Limit Exceeded
**Requirement**: `REVIEW_RULES.yaml` MUST stay within the documented limits: "a `rule` (at most 4,000 characters)", "each with up to 20 patterns", and "it is read from the common ancestor, redacted before it is sent, and limited to 128 KB". The action enforces the file size as `rulesAutosdeYamlBytes: 131_072` and counts characters as Unicode code points ("matches the service").
**Detection**: A `rule` text longer than 4,000 code points, a `file-patterns` list with more than 20 entries, and a file larger than 131,072 bytes. The number of rules is not checked: "a file can have up to 20 rules" can mean the rules file or a changed file.
**Fix**: No auto-fix (shorten the rule text, merge patterns or split the rule)
**Source**: github.com/kirodotdev/kiro-reviewer-action README and src/limits.ts at 38343df

<a id="kr-rv-005"></a>
### KR-RV-005 [LOW] Unknown Kiro Review Rule Field
**Requirement**: A custom rule SHOULD use only the documented fields `id`, `rule`, `blocking` and `file-patterns`: "An unknown field or invalid YAML fails the review with `UNSUPPORTED_RULE_FIELD` or `INVALID_RULES`."
**Detection**: Info for any other key of a `custom-rules` entry, such as `file_patterns` or `severity`. The README names these four fields for a rule and does not state that the list is complete, which is why this is an info. Keys of `default-rule`, `file-exclusions` and the top level are not judged: the README shows them only in an example.
**Fix**: No auto-fix (rename or remove the field)
**Source**: github.com/kirodotdev/kiro-reviewer-action README at 38343df ("Give Kiro repository-specific guidance")

<a id="kr-rv-006"></a>
### KR-RV-006 [MEDIUM] Kiro Review Confidence Threshold Out Of Range
**Requirement**: `default-rule.confidence-threshold` SHOULD be on the confidence scale of the findings: "Findings below this confidence (1-10) are dropped. Default: 8."
**Detection**: A numeric `confidence-threshold` below 1 or above 10, such as `0.8` (a 0-1 probability) or `80`. A threshold above the scale drops every finding and one below it drops none, if Kiro accepts the value at all. A value that is not a number is not judged.
**Fix**: No auto-fix (use a number from 1 to 10)
**Source**: github.com/kirodotdev/kiro-reviewer-action README at 38343df ("Give Kiro repository-specific guidance")

<a id="kr-rv-007"></a>
### KR-RV-007 [LOW] REVIEW_RULES.yaml Below The Repository Root
**Requirement**: `REVIEW_RULES.yaml` SHOULD sit at the repository root: "For rules Kiro must enforce, add a `REVIEW_RULES.yaml` file at the repository root." Kiro reviewer reads no other copy. Its action refuses a path that is not "the repository root (git rev-parse --show-toplevel)" and reads the file with `git show <merge-base>:REVIEW_RULES.yaml` there, and the Kiro CLI changelog says "Add a `REVIEW.md` file at the root of your repository with guidance in your own words, and a `REVIEW_RULES.yaml` file for specific checks." A monorepo has one rule file: a rule is limited to one project with `file-patterns` ("A rule with `file-patterns` applies only when the PR touches a matching file").
**Detection**: Info for a `REVIEW_RULES.yaml` below the root of a repository that uses Kiro (the root and the test for Kiro of the gate above; a Kiro CLI pin below 3.8.1 is not checked). The content rules KR-RV-002 to KR-RV-006 do not run on it. Not reported: a copy in or below a directory the search of the gate above does not enter for its name (test data, examples, scaffolding such as `templates/`, build output such as `dist/`, other people's code); a copy in a directory that the `exclude` or `[files] exclude` patterns match or one of the `.gitignore` files the gate above honors ignores; and a copy in a folder that is another repository (the folder, or one above it below the root, has a `.git` entry), which has its own root. A copy in a hidden directory such as `.github/` is reported.
**Fix**: No auto-fix (move the rules to the root file and limit them with `file-patterns`)
**Source**: github.com/kirodotdev/kiro-reviewer-action README ("Give Kiro repository-specific guidance", "Review one service in a monorepo") and src/collect/git.ts at 38343df, kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli

---

## UNIVERSAL RULES (XML)

<a id="xml-001"></a>
### XML-001 [MEDIUM] Unclosed XML Tag
**Requirement**: XML tags used to structure a prompt SHOULD be closed. Anthropic recommends tags as structure ("Use consistent, descriptive tag names across your prompts." / "Nest tags when content has a natural hierarchy"); no tool rejects an unbalanced tag, but an unclosed one leaves the rest of the file inside it.
**Detection**: Parse tags, check balance with stack. Crossed tags (`<a><b></a></b>`) are one XML-002 finding: the out-of-order closing tag closes its own opening tag, which is not reported as unclosed. A name that reads as a type parameter (`Vec<Item>`) or as a part of a path (`src/<name>/`) counts as a tag only when the file closes it.
**Fix**: [AUTO-FIX, unsafe] Insert the matching closing tag at the end of the content
**Source**: platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices; developers.openai.com/api/docs/guides/prompt-engineering ("XML tags can help delineate where one piece of content (like a supporting document used for reference) begins and ends")

<a id="xml-002"></a>
### XML-002 [MEDIUM] Mismatched Closing Tag
**Requirement**: A closing tag SHOULD match the open tag
**Detection**: `stack.last().name != closing_tag.name`
**Fix**: Replace with correct closing tag
**Source**: XML parsing standard (w3.org/TR/xml), platform.claude.com prompting best practices; developers.openai.com/api/docs/guides/prompt-engineering ("XML tags can help delineate where one piece of content (like a supporting document used for reference) begins and ends")

<a id="xml-003"></a>
### XML-003 [MEDIUM] Unmatched Closing Tag
**Requirement**: A closing tag SHOULD have a corresponding opening tag
**Detection**: `stack.is_empty() && found_closing_tag`
**Fix**: Remove or add opening tag
**Source**: XML parsing standard (w3.org/TR/xml), platform.claude.com prompting best practices; developers.openai.com/api/docs/guides/prompt-engineering ("XML tags can help delineate where one piece of content (like a supporting document used for reference) begins and ends")

---

## UNIVERSAL RULES (REFERENCES)

<a id="ref-001"></a>
### REF-001 [HIGH] Import File Not Found
**Requirement**: `@path` references MUST point to existing files: Claude Code, Gemini CLI ("importing content from other files using the `@file.md` syntax"), Amp ("@-mention them in agent files") and Copilot CLI load the referenced file, so a missing target loses the content. CLAUDE.md imports are CC-MEM-001.
**Detection**: Resolve the path (relative to the file, then the project root) and check existence. Absolute paths and paths that leave the project are reported, except in GEMINI.md and GEMINI.local.md, where Gemini allows them ("The import processor supports both relative and absolute paths"; its path formats include `@../file.md` and `@/absolute/path/to/file.md`): there only a missing target is reported. Rule files under `.claude/rules/` are checked when a CLAUDE.md imports them. They are Claude Code memory, so there also only a missing target is reported, and the project root is not tried.
**Fix**: Show resolved path, suggest alternatives
**Source**: code.claude.com/docs/en/memory, geminicli.com/docs/reference/memport, ampcode.com/docs/customize/agents-md, docs.github.com Copilot CLI custom instructions

<a id="ref-002"></a>
### REF-002 [HIGH] Broken Markdown Link
**Requirement**: Markdown links SHOULD point to existing files
**Detection**: Check links in agent configuration files and direct `references/*.md` files next to a `SKILL.md`, including references the skill does not link to. Extract `[text](path)`, check existence. A path is relative to the file; one with a leading `/` is relative to the repository root ("Links starting with `/` will be relative to the repository root"). Links with a URL scheme (`https:`, `mailto:`, `vscode:`, `slack:`) are not checked.
**Fix**: Show available files
**Source**: Standard markdown validation (spec.commonmark.org), docs.github.com relative links ("Basic writing and formatting syntax")

<a id="ref-003"></a>
### REF-003 [LOW] Duplicate Import
**Requirement**: Each `@import` path SHOULD appear only once per file. An agnix tidiness heuristic: Claude Code loads each file once ("Claude Code skips an `AGENTS.md` it has already loaded"), so a duplicate import adds nothing.
**Detection**: Extract @imports, normalize paths (strip `./` prefix), flag duplicates. Info level.
**Fix**: [AUTO-FIX, unsafe] Remove the line of the duplicate @import. Offered only when the line holds nothing but that import: `@path` alone or behind block quote (`>`), list (`-`, `*`, `+`, `1.`, `1)`) and task (`[ ]`, `[x]`) markers, with nothing after it but the punctuation that is not part of the path. A list item is removed only when nothing after it can belong to it: it is the last line, the next line, at the same or a shallower indentation, is a bullet item with text, a heading, the next item of the same ordered list or an ordered item numbered 1, or a blank line follows and the next text is not indented deeper (tabs count to the next multiple of four columns). An indented or quoted line, a paragraph line right below the item, and an item with a tab after its marker keep the item
**Source**: community heuristic; code.claude.com/docs/en/memory

---

## PROMPT ENGINEERING RULES

Each rule runs only on files whose vendor documents its advice: CLAUDE.md and CLAUDE.local.md get PE-002, PE-004, PE-005 and PE-006; AGENTS.md, AGENTS.local.md and AGENTS.override.md get PE-004 and PE-005. Native AGENTS.md also gets PE-006 when `tools` includes `claude-code` (including mixed-tool runs), or the legacy `target` selects `ClaudeCode` without a `tools` list. Claude Code can read AGENTS.md directly since v2.1.277; it does not read AGENTS.local.md, AGENTS.override.md or files beneath `.agents/`. Cursor rule files get PE-004; GEMINI.md gets none (Gemini advises "**Use negative constraints:** Explicitly telling the agent what _not_ to do ... is often more effective than vague positive instructions.").

<a id="pe-002"></a>
### PE-002 [LOW] Chain-of-Thought on Simple Task
**Requirement**: SHOULD NOT add "think step by step" to a simple operation. Anthropic: "**Prefer general instructions over prescriptive steps.** A prompt such as "think thoroughly" often produces better reasoning than a hand-written step-by-step plan." Claude Code's best practices add: "Phrases like `think step by step` or `be thorough` are ordinary prompt text rather than keywords. The main control for how hard Claude thinks is the effort level".
**Detection**: A chain-of-thought phrase within 5 lines of a simple task (file reads, basic commands) in CLAUDE.md or CLAUDE.local.md
**Fix**: Remove the step-by-step instruction
**Source**: platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices, code.claude.com/docs/en/best-practices

<a id="pe-004"></a>
### PE-004 [MEDIUM] Ambiguous Instructions
**Requirement**: Instructions SHOULD be specific. Claude Code: "Write instructions that are concrete enough to verify". Cursor: "Avoid vague guidance". Codex: "A short, accurate AGENTS.md is more useful than a long file full of vague rules." Cline: "**Be specific, not vague.**"
**Detection**: Hedges such as usually, sometimes, if possible, when appropriate outside code and parentheses, on lines that read as instructions (a directive word such as should, must, always, prefer, avoid, or an imperative verb at the start), in CLAUDE.md, CLAUDE.local.md, AGENTS.md variants and Cursor rules. Descriptions, headings and table rows are skipped.
**Fix**: Replace the hedge with a condition that can be checked
**Source**: code.claude.com/docs/en/memory, cursor.com/docs/rules, learn.chatgpt.com/guides/best-practices, docs.cline.bot/customization/cline-rules

<a id="pe-005"></a>
### PE-005 [MEDIUM] Redundant Generic Instructions
**Requirement**: Instructions SHOULD NOT include generic directives. Claude Code: "Write instructions that are concrete enough to verify" (memory page; its first example is "Use 2-space indentation" instead of "Format code properly"), and its best practices say "Only write down what Claude can't find by reading the repo, or what it would otherwise spend time rediscovering every session." Windsurf: "Skip generic rules such as "write good code"." VS Code: "Name real paths, commands, and conventions instead of generic advice." Copilot code review: "Vague quality improvements" such as "Be more accurate" "add noise". Response-length instructions such as "be concise" are not flagged: Anthropic now says to "Prompt explicitly for conciseness" for Claude Opus 5.
**Detection**: Phrases like "be helpful", "be accurate", "follow instructions", "do your best", "write clean code", "write good code" outside code blocks, in CLAUDE.md, CLAUDE.local.md and AGENTS.md variants
**Fix**: [AUTO-FIX, unsafe] Delete the line, offered only when the line holds nothing but generic phrases
**Source**: code.claude.com/docs/en/memory, code.claude.com/docs/en/best-practices, docs.devin.ai/desktop/devin-local/customizations, code.visualstudio.com/docs/agents/guides/customize-copilot-guide, docs.github.com/en/copilot/tutorials/customize-code-review

<a id="pe-006"></a>
### PE-006 [MEDIUM] Negative-Only Instructions
**Requirement**: In Claude memory files, a negative instruction SHOULD say what to do instead: "**Tell Claude what to do instead of what not to do**". Also applies to native AGENTS.md when Claude Code is explicitly selected, even alongside other tools. The diagnostic identifies Claude prompting guidance. Unscoped AGENTS.md, AGENTS.local.md, AGENTS.override.md, AGENTS.md beneath `.agents/` and GEMINI.md are excluded.
**Detection**: Check for "don't/do not/never/avoid" without "instead/rather/prefer" within a 3-line window, in CLAUDE.md, CLAUDE.local.md and Claude-targeted AGENTS.md. A second clause on the same line after a dash, semicolon, colon, full stop or "because" counts as the alternative or the reason. Rule disabling and per-file overrides still apply.
**Fix**: Add positive alternative (e.g., "Instead, use..."), or give the reason
**Source**: platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices, code.claude.com/docs/en/memory#agents-md

---

## CROSS-PLATFORM RULES

<a id="xp-001"></a>
### XP-001 [LOW] Inert or Partly Supported Content in AGENTS.md
**Requirement**: AGENTS.md SHOULD NOT rely on content that only some of its readers use. An agnix heuristic. `@path` references are expanded by Amp ("To include other files as context, @-mention them in agent files."), Copilot CLI ("use `@` followed by a relative path to include another file") and Claude Code, but not by Codex, Cursor or OpenCode. Hook definitions and skill or subagent frontmatter fields (`context: fork`, `agent:`, `allowed-tools:`) configure nothing in an instruction file, for any tool.
**Detection**: In AGENTS.md, AGENTS.local.md and AGENTS.override.md, outside code and outside sections marked as tool-specific (`## Claude Code Specific`, `<!-- Claude Specific -->`): hook definitions (`type:`/`event:` with a Claude Code hook event), `context: fork`, `agent:`, `allowed-tools:`, and `@path` references. `@path` references are not reported when every selected tool expands them (Amp, Copilot, Claude Code). Info level.
**Fix**: Move configuration to the file that configures it; inline referenced content or name the file in prose
**Source**: community heuristic; ampcode.com/docs/customize/agents-md, docs.github.com Copilot CLI custom instructions

## Claude Code Specific
- type: PreToolExecution
  command: echo "lint"
context: fork
agent: reviewer
```
**Source**: multi-platform research

<a id="xp-002"></a>
### XP-002 [LOW] AGENTS.md Heading Hierarchy
**Requirement**: AGENTS.md headings SHOULD NOT skip levels. A Markdown style heuristic: agents.md allows any headings ("Use any headings you like"), and a file with no headings at all is AGM-002's finding. AGENTS.md is read by Codex CLI, OpenCode, GitHub Copilot, Cursor, Cline, Amp, Gemini CLI (when configured), Windsurf, Kiro, and Claude Code ("Claude Code can read AGENTS.md as your project instructions", v2.1.277 or later, when no CLAUDE.md exists).
**Detection**: A heading more than one level deeper than the previous heading (`#` then `###`), outside code fences. Info level.
**Fix**: Use the next heading level
**Source**: community heuristic; agents.md, code.claude.com/docs/en/memory

<a id="xp-003"></a>
### XP-003 [MEDIUM] Hard-Coded User Home Path
**Requirement**: Files agents load SHOULD NOT hard-code one person's home directory (`/Users/<name>/`, `/home/<name>/`, `C:\Users\<name>\`): the path resolves on no other machine and names its author. An agnix heuristic, in line with the Agent Skills advice to use relative paths. Tool directories (`.claude/`, `.cursor/`, `.github/copilot/`, `~/.codex/`) are not reported: vendors document those locations and ask for them by name (Cursor hooks use `.cursor/hooks/format.sh`; Copilot reads `.github/copilot/settings.json`).
**Detection**: Absolute home paths with a real user name (placeholders such as `user`, `<name>` and `you` skipped; `/home/` inside a longer path or URL skipped) in every file type except generic Markdown, where such paths mostly document where a tool keeps its data.
**Fix**: Use a path relative to the project, `~/`, or an environment variable such as `$HOME`
**Source**: community heuristic; agentskills.io/specification

<a id="xp-004"></a>
### XP-004 [MEDIUM] Conflicting Build/Test Commands
**Requirement**: Instruction files SHOULD NOT contradict each other on the package manager: Copilot "Whenever possible, try to avoid providing conflicting sets of instructions."; VS Code "Keep shared requirements consistent across personal, repository, and organization guidance. Don't rely on a universal precedence order: combination rules differ by harness."; Claude Code "if two instructions contradict each other, Claude may pick one arbitrarily". The npm/pnpm/yarn/bun detection is an agnix heuristic.
**Detection**: Extract build commands (npm/pnpm/yarn/bun) from multiple instruction files, detect conflicts when different managers are used for the same command type
**Fix**: Standardize on a single package manager across all instruction files
**Source**: docs.github.com Copilot response customization, code.visualstudio.com custom instructions, code.claude.com/docs/en/memory

<a id="xp-005"></a>
### XP-005 [MEDIUM] Conflicting Tool Constraints
**Requirement**: Instruction files SHOULD NOT allow a tool in one file and forbid it in another (same sources as XP-004: "try to avoid providing conflicting sets of instructions"). A warning: the tools load both files; the constraint extraction is an agnix heuristic.
**Detection**: Extract tool allow/disallow patterns from multiple instruction files, detect when one file allows a tool and another disallows it
**Fix**: Resolve the conflict by consistently allowing or disallowing the tool
**Source**: docs.github.com Copilot response customization, code.visualstudio.com custom instructions, code.claude.com/docs/en/memory

<a id="xp-006"></a>
### XP-006 [LOW] Several Tools' Instruction Files Without a Note
**Requirement**: When instruction files for several tools exist (CLAUDE.md, AGENTS.md, Cursor rules, Copilot instructions, GEMINI.md, .clinerules), they SHOULD be kept consistent. An agnix heuristic. Each tool applies its own precedence: Claude Code "All discovered files are concatenated into context rather than overriding each other"; Codex "concatenates files from the root down"; Cursor "Team Rules → Project Rules → User Rules"; agents.md "The closest AGENTS.md to the edited file wins". VS Code: "Don't rely on a universal precedence order: combination rules differ by harness."
**Detection**: Instruction files of two or more different kinds (several files of one kind, such as nested AGENTS.md, are that tool's own hierarchy) and none mentions precedence, priority, override or hierarchy. Files with identical content count once; files in `.opencode/` are agents, commands and skills, and `.github/copilot/` settings and hook files configure Copilot; neither is an instruction layer. Info level.
**Fix**: Keep the files consistent, or say which tool each file is for
**Source**: community heuristic; code.visualstudio.com custom instructions, code.claude.com/docs/en/memory, cursor.com/docs/rules

<a id="xp-008"></a>
### XP-008 [MEDIUM] CLAUDE.md @-Imports Cursor Does Not Inline
**Requirement**: When Cursor reads a CLAUDE.md, content Cursor needs SHOULD NOT live only behind `@` imports. Cursor "reads `CLAUDE.md` files the same way it reads `AGENTS.md`" and applies them "to every conversation", but an `@` reference is a pointer: "The file's contents are not inlined into the prompt". Claude Code expands the same imports. Skipping sections marked Claude-specific is an agnix convention.
**Detection**: CLAUDE.md, when Cursor is in scope: selected with `tools` or `--target`, or unscoped with `.cursor/` or `.cursorrules` next to the file or above it. Each `@path` reference outside code and outside a Claude-specific section.
**Fix**: No auto-fix - put the instructions Cursor needs in CLAUDE.md itself or in `.cursor/rules/`, and keep `@` imports for Claude Code
**Source**: cursor.com/help/customization/rules, cursor.com/docs/rules

### XP-010 [LOW] Missing Final Newline in Markdown
**Requirement**: End Markdown files with a newline.
**Detection**: A nonempty validated .md, .mdc or .markdown file lacks a final newline. Extra newlines are preserved.
**Fix**: Append one newline (safe auto-fix).
**Source**: https://github.com/DavidAnson/markdownlint/blob/main/doc/md047.md

### XP-011 [MEDIUM] Stale Inline Suppression
**Requirement**: Use active rule IDs in inline suppressions.
**Detection**: An inline disable, disable-next-line or noqa comment names a removed or unknown rule. Reports the comment line.
**Fix**: Replace retired IDs where possible or correct the spelling.
**Source**: https://github.com/agent-sh/agnix/blob/main/docs/CONFIGURATION.md

<a id="xp-sk-001"></a>
### XP-SK-001 [LOW] Skill Uses Client-Specific Features
**Requirement**: Skills SHOULD keep client-specific frontmatter out of the top level for portability: the spec defines `metadata` so "Clients can use this to store additional properties not defined by the Agent Skills spec", and the reference validator (skills-ref) reports "Unexpected fields in frontmatter" for any other top-level key.
**Detection**: Skill frontmatter uses a top-level field outside the Agent Skills set (`name`, `description`, `license`, `compatibility`, `metadata`, `allowed-tools`). Not reported on Claude Code skills, nor on Kiro skills while KR-SK-001 is enabled, which reports the same fields. A field the reading client's own rule reports is reported once, by that rule: the per-client rule (CR-SK-001, CL-SK-001, CP-SK-001, CX-SK-001, OC-SK-001, WS-SK-001, AMP-SK-001) for a field the client ignores, and CC-SK-017 for a field Claude Code does not know on a skill outside any client directory when the run selects Claude Code (since 0.59.0; both used to report the same key). Unscoped, such a skill has no known reader, so XP-SK-001 reports its non-universal fields.
**Fix**: No auto-fix - remove the field or move it under `metadata`
**Source**: agentskills.io/specification, agentskills/agentskills skills-ref validator.py

<a id="xp-sk-002"></a>
### XP-SK-002 [MEDIUM] Hardcoded User Directory Path In Skill
**Requirement**: A skill owned by a client other than Claude Code SHOULD NOT contain hardcoded user-home paths (`/Users/<name>/`, `/home/<name>/`, `C:\Users\<name>\`). The Agent Skills spec says "When referencing other files in your skill, use relative paths from the skill root"; a home path leaks the author's identity and does not resolve on another machine. This is the client-neutral twin of CC-SK-021, which covers Claude Code and unscoped skills, so a path is reported by exactly one of the two rules.
**Detection**: Same scan as CC-SK-021: the SKILL.md body, `.md` bodies bundled in the skill directory, and bundled scripts, skipping placeholder names such as `<name>`, `user` and `...`.
**Fix**: Manual - use a path relative to the skill root, `~/`, `$HOME/`, or an environment variable.
**Source**: agentskills.io/specification

<a id="xp-sk-003"></a>
### XP-SK-003 [MEDIUM] Hardcoded Secret in Skill Files
**Requirement**: Skill files SHOULD NOT contain credentials. Gemini: "**Avoid hardcoded secrets**: Never include API keys or passwords in your skill's scripts or documentation." Cline: "Keep secrets out of the repo."
**Detection**: SKILL.md and the text files bundled in the skill directory (Markdown, scripts, JSON/YAML/TOML, `.env`): well-known token formats (`ghp_`, `gho_`, `github_pat_`, `glpat-`, `sk-ant-`, `sk-proj-`, Slack `xox*-`, AWS `AKIA...`, Google `AIza...`) and private key blocks. Reported on the file and line. A credential inside an MCP server entry that MCP-018 or MCP-028 reports (SKILL.md `mcpServers`, the skill's `mcp.json`) is left to that rule.
**Fix**: No auto-fix - remove the secret and read it from an environment variable or secret store at run time
**Source**: geminicli.com/docs/cli/skills-best-practices, docs.cline.bot/getting-started/config

<a id="xp-sk-004"></a>
### XP-SK-004 [LOW] Backslash Path in Skill
**Requirement**: Paths in a skill SHOULD use forward slashes. Anthropic: "Always use forward slashes in file paths, even on Windows"; "Unix-style paths work across all platforms, while Windows-style paths cause errors on Unix systems." VS Code: "Use Unix-style `/` path separators to keep skills portable across operating systems."
**Detection**: A backslash path into a bundled directory (`scripts\`, `references\`, `assets\`, `templates\`, `examples\`, `resources\`) in the SKILL.md body (lowercase directory name, not inside a longer path such as `.venv\Scripts\`). Fences marked as PowerShell, batch or cmd show Windows commands and are skipped, and so are lines that name Windows or PowerShell or mark a counterexample ("Avoid", "Don't", a cross mark). Info level.
**Fix**: No auto-fix - write the path with `/`
**Source**: platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices, code.visualstudio.com/docs/agent-customization/agent-skills

---

## VERSION AWARENESS RULES (VER)

<a id="ver-001"></a>
### VER-001 [LOW] No Tool/Spec Versions Pinned
**Requirement**: Projects SHOULD pin tool/spec versions for deterministic validation
**Detection**: Check if any versions are configured in .agnix.toml [tool_versions] or [spec_revisions]
**Fix**: Add version configuration to .agnix.toml:
```toml
[tool_versions]
claude_code = "2.1.3"

[spec_revisions]
mcp_protocol = "2025-11-25"
```
**Source**: Best practice for reproducible validation

---

## PRIORITY MATRIX

### P0 (MVP - Week 3)
Implement these 30 rules first:
- AS-001 through AS-009 (Skills frontmatter)
- CC-SK-001 through CC-SK-008 (Claude skills)
- CC-HK-001 through CC-HK-008 (Hooks)
- CC-MEM-001 (Memory critical)
- XML-001 through XML-003 (XML balance)
- REF-001 through REF-003 (Import/reference validation)

### P1 (Week 4)
Add these 15 rules:
- AS-011 through AS-013 and AS-015 (Skills best practices)
- CC-MEM-004, CC-MEM-010, CC-MEM-014 through CC-MEM-022 (Memory quality)
- CC-AG-001 through CC-AG-012 (Agents)
- CC-PL-001 through CC-PL-010 (Plugins)

### P2 (Week 5-6)
Complete coverage:
- MCP-001 through MCP-004, MCP-006 (MCP protocol); MCP-027 through MCP-033 (MCP server and tool hygiene)
- PE-002, PE-004, PE-005, PE-006 (Prompt engineering)
- XP-001 through XP-008, XP-SK-001 through XP-SK-002 (Cross-platform)
- CR-SK-001, CL-SK-001, CP-SK-001, CX-SK-001, OC-SK-001, WS-SK-001, KR-SK-001, KR-AG-001 to KR-AG-006, KR-AG-008 to KR-AG-030, KR-HK-001 through KR-HK-006, KR-PW-001 through KR-PW-004, KR-MCP-001 through KR-MCP-002, AMP-SK-001 (Per-client and Kiro rules)
- Remaining MEDIUM/LOW certainty rules

---

## Implementation Reference

### Detection Pseudocode

```rust
pub fn validate_skill(path: &Path, content: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    // AS-001: Check frontmatter exists
    if !content.starts_with("---") {
        diagnostics.push(Diagnostic::error(
            path, 1, 0, "AS-001",
            "Missing YAML frontmatter".to_string()
        ));
        return diagnostics; // Can't continue without frontmatter
    }

    // Parse frontmatter
    let (frontmatter, body) = parse_frontmatter::<SkillSchema>(content)?;

    // AS-002: Check name exists
    if frontmatter.name.is_empty() {
        diagnostics.push(Diagnostic::error(
            path, 2, 0, "AS-002",
            "Missing required field: name".to_string()
        ));
    }

    // AS-004: Check name format
    if !is_valid_skill_name(&frontmatter.name) {
        diagnostics.push(Diagnostic::error(
            path, 2, 0, "AS-004",
            format!("Invalid name format: {}", frontmatter.name)
        ).with_suggestion("Use a bare skill name or '<plugin>:<skill-name>' with kebab-case segments"));
    }

    // Continue with other rules...
    diagnostics
}
```

### Auto-Fix Priority

| Rule | Auto-Fix | Safety |
|------|----------|--------|
| AS-004 | Convert name to kebab-case | safe/unsafe |
| AS-005 | Strip leading/trailing hyphens | safe |
| AS-006 | Collapse consecutive hyphens | safe |
| CC-SK-001 | Default invalid model to sonnet | unsafe |
| CC-SK-002 | Normalize context to fork | unsafe |
| CC-SK-004 | Insert context: fork before agent key | unsafe |
| CC-SK-007 | Suggest Bash(git:*) matcher | unsafe |
| CC-SK-014 | Convert string to boolean | safe |
| CC-SK-015 | Convert string to boolean | safe |
| CC-HK-001 | Correct event name casing/typo | safe/unsafe |
| CC-HK-011 | Remove redundant wildcard matcher | unsafe |
| CC-HK-013 | Remove async field | safe |
| CC-HK-015 | Remove model field | safe |
| CC-HK-018 | Remove matcher field | safe |
| CC-AG-003 | Default invalid model to sonnet | unsafe |
| CC-AG-004 | Default invalid permission mode | unsafe |
| CC-AG-008 | Replace with closest memory scope | unsafe |
| CC-PL-005 | Normalize plugin name | unsafe |
| CC-PL-007 | Prepend ./ to relative path | safe |
| MCP-001 | Set jsonrpc to "2.0" | safe |
| MCP-008 | Update protocolVersion | unsafe |
| MCP-011 | Replace with closest server type | unsafe |
| MCP-012 | Change sse to http | unsafe |
| COP-002 | Insert template frontmatter with applyTo | unsafe |
| COP-004 | Remove unknown frontmatter key | safe |
| COP-005 | Replace with closest excludeAgent value | unsafe |
| CUR-005 | Remove unknown frontmatter key | safe |
| CUR-007 | Remove redundant globs field | safe |
| CUR-008 | Convert quoted string to boolean | safe |
| CLN-003 | Remove unknown frontmatter key | unsafe |
| XML-001 | Add missing closing tag | unsafe |
| XML-002 | Fix mismatched closing tag | unsafe |
| XML-003 | Remove orphaned closing tag | unsafe |
| AS-001 | Insert empty frontmatter block | unsafe |
| AS-002 | Insert name field derived from filename | unsafe |
| AS-003 | Insert description placeholder | unsafe |
| AS-009 | Strip XML tags from skill description | unsafe |
| CC-AG-001 | Insert name field derived from filename | unsafe |
| CC-AG-002 | Insert description placeholder | unsafe |
| CC-HK-033 | Append `__.*` to a bare MCP server matcher | unsafe |
| CC-MCP-004 | Convert quoted true/false alwaysLoad to a JSON boolean | unsafe |
| CC-SK-006 | Insert disable-model-invocation: true | unsafe |
| CC-PL-003 | Normalize partial semver | unsafe |
| AGM-001 | Append closing code fence for unclosed blocks | unsafe |
| GM-001 | Append closing code fence for unclosed blocks | unsafe |
| PE-005 | Delete redundant instruction line | unsafe |
| REF-003 | Delete duplicate import line | unsafe |
| CUR-011 | Replace invalid cursor hook event with closest match | unsafe |
| CUR-013 | Replace invalid cursor hook type with closest match | unsafe |
| KIRO-001 | Replace invalid inclusion mode with closest match | unsafe |
| KR-SK-001 | Move unsupported skill field under metadata, or delete it | safe/unsafe |
| OC-008 | Replace invalid permission mode with closest match | unsafe |
| OC-DEP-001 | Rename `mode` key to `agent` | safe |
| OC-DEP-005 | Remove TUI keys after manual migration to tui.json | unsafe |
| CC-SET-016 | Replace never-consulted Write/NotebookEdit/MultiEdit/Glob path rules with Edit/Read | unsafe |
| CC-OS-007 | Replace outputStyle with the exact style name | unsafe |
| COP-027 | Migrate infer while preserving explicit invocation fields | unsafe |
| KR-HK-001 | Replace fileCreate / fileDelete / manual with the documented IDE event | unsafe |
| KR-HK-011 | Normalize version strings 1 / 1.0 to v1 | unsafe |
| KR-HK-012 | Replace a case-mismatched trigger with its canonical name | unsafe |
| KR-HK-013 | Replace runCommand / askAgent action types with command / agent | unsafe |
| KR-HK-014 | Normalize supported V3 trigger aliases | safe |
| KR-SET-001 | Convert quoted true/false to a JSON boolean | unsafe |
| KR-SET-002 | Convert a quoted plain decimal to a JSON number | unsafe |
| KR-SET-003 | Convert a quoted plain integer to a JSON number | unsafe |
| KR-SET-008 | Convert a quoted boolean or integer to its JSON type | unsafe |
| KR-HK-005 | Rename a mis-cased agent hook trigger to the accepted name | unsafe |
| KR-AG-015 | Remove empty CLI 2.x trust fields so V3 loads the agent | unsafe |
| KR-HK-017 | Unquote boolean enabled and integer timeout values | unsafe |
| OC-DEP-003 | Rename `autoshare` key to `share` | safe |
| OC-CFG-008 | Replace logLevel with closest valid value | unsafe |
| OC-AG-006 | Replace color with closest named color | unsafe |
| OC-TUI-003 | Replace diff_style with closest valid value | unsafe |
| MCP-013 | Sanitize invalid tool name characters | unsafe |
| MCP-017 | Replace http:// with https:// in non-localhost URL | unsafe |
| MCP-021 | Replace 0.0.0.0 with localhost in URL | unsafe |
| COP-008 | Delete unknown agent frontmatter key | safe |
| COP-009 | Replace invalid agent target | unsafe |
| COP-012 | Delete unsupported GitHub.com agent field | safe |
| COP-014 | Delete unknown prompt frontmatter key | safe |
| COP-015 | Replace invalid prompt type | unsafe |
| AMP-001 | Delete unknown check frontmatter key and its value lines | unsafe |
| AMP-004 | Delete unknown settings key and its comma | unsafe |
| GM-009 | Delete unknown top-level settings key (and one comma) | unsafe |
| CDX-004 | Delete unknown TOML config key | unsafe |
| AMP-002 | Replace invalid severity-default with closest match | unsafe |

---

## Rule Count Summary

| Category | Total Rules | HIGH | MEDIUM | LOW | Auto-Fixable |
|----------|-------------|------|--------|-----|--------------|
| Pi | 20 | 15 | 4 | 1 | 0 |
| Oh My Pi (OMP) | 14 | 7 | 7 | 0 | 0 |
| Antigravity CLI | 18 | 12 | 6 | 0 | 0 |
| Grok Code | 25 | 13 | 11 | 1 | 0 |
| Agent Skills | 23 | 11 | 7 | 5 | 7 |
| AGENTS.md | 6 | 0 | 1 | 5 | 1 |
| Amp Checks | 9 | 4 | 4 | 1 | 3 |
| Amp Skills | 3 | 0 | 2 | 1 | 1 |
| Claude Agents | 21 | 10 | 10 | 1 | 7 |
| Claude Hooks | 32 | 19 | 10 | 3 | 8 |
| Claude Memory | 16 | 4 | 7 | 5 | 1 |
| Claude Output Styles | 6 | 2 | 3 | 1 | 2 |
| Claude Plugins | 26 | 11 | 12 | 3 | 3 |
| Claude Marketplaces | 5 | 4 | 0 | 1 | 0 |
| Claude Code Review | 4 | 0 | 3 | 1 | 0 |
| Claude MCP | 5 | 2 | 2 | 1 | 1 |
| Claude Settings | 36 | 2 | 33 | 1 | 12 |
| Claude Skills | 30 | 10 | 9 | 11 | 6 |
| Cline | 14 | 6 | 7 | 1 | 2 |
| Cline Skills | 2 | 0 | 2 | 0 | 1 |
| Codex CLI | 86 | 32 | 38 | 16 | 4 |
| Codex Skills | 4 | 0 | 2 | 2 | 1 |
| GitHub Copilot | 33 | 13 | 13 | 7 | 7 |
| Copilot Skills | 2 | 0 | 2 | 0 | 1 |
| Cross-Platform | 13 | 0 | 7 | 6 | 1 |
| Cursor | 39 | 14 | 14 | 11 | 8 |
| Cursor Skills | 1 | 0 | 1 | 0 | 1 |
| Gemini Agents | 6 | 4 | 1 | 1 | 0 |
| Gemini CLI | 29 | 7 | 12 | 10 | 2 |
| Kiro Agents | 29 | 11 | 15 | 3 | 1 |
| Kiro Hooks | 31 | 15 | 6 | 10 | 7 |
| Kiro Permissions | 12 | 6 | 5 | 1 | 0 |
| Kiro MCP | 15 | 7 | 6 | 2 | 0 |
| Kiro Powers | 18 | 6 | 9 | 3 | 0 |
| Kiro Settings | 13 | 1 | 9 | 3 | 4 |
| Kiro Workflows | 9 | 7 | 2 | 0 | 0 |
| Kiro Ignore | 1 | 0 | 1 | 0 | 0 |
| Kiro Reviewer | 7 | 0 | 5 | 2 | 0 |
| Kiro Skills | 2 | 0 | 1 | 1 | 1 |
| Kiro Steering | 16 | 4 | 10 | 2 | 1 |
| MCP | 30 | 14 | 12 | 4 | 7 |
| OpenCode | 68 | 25 | 31 | 12 | 10 |
| OpenCode Skills | 1 | 0 | 1 | 0 | 1 |
| Prompt Eng | 4 | 0 | 3 | 1 | 1 |
| References | 3 | 2 | 0 | 1 | 1 |
| Version Awareness | 1 | 0 | 0 | 1 | 0 |
| Windsurf | 16 | 4 | 7 | 5 | 0 |
| Windsurf Skills | 1 | 0 | 1 | 0 | 1 |
| XML | 3 | 0 | 3 | 0 | 3 |
| **TOTAL** | **808** | **304** | **357** | **147** | **118** |


---

## Sources

### Standards
- agentskills.io (Agent Skills specification)
- modelcontextprotocol.io (MCP specification)
- code.claude.com/docs (Claude Code documentation)
- cursor.com/docs (Cursor AI documentation)
- docs.devin.ai (Devin Desktop, formerly Windsurf; docs.windsurf.com redirects there)
- github.com/cline/cline (Cline repository)

### Research Papers
- Zhao et al. (2021) - Few-shot calibration

### Production Code
- agentsys/plugins/enhance/* (70 patterns, tested on 1000+ files)

### Community
- 15+ platforms researched
- GitHub repos and documentation
- Community conventions and patterns

---

**Total Coverage**: 808 validation rules across 49 categories

**Knowledge Base**: 11,036 lines, 320KB, 75+ sources
**Certainty**: 304 HIGH, 357 MEDIUM, 147 LOW
**Auto-Fixable**: 118 rules (15%)

## Pi Native Configuration

### PI-CFG-001 [HIGH] Invalid Pi Configuration JSON

Detection: Use the file's native JSON dialect, with an object at its root. models.json additionally accepts line comments and trailing commas.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [settings.md](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/docs/settings.md), [settings.schema.json](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/schemas/settings.schema.json), [settings-manager.ts](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/src/core/settings-manager.ts).

### PI-CFG-002 [HIGH] Invalid Pi Settings Value

Detection: Pi settings must satisfy the published field types, enums and numeric constraints. [Pi v1.9.1](https://github.com/earendil-works/pi/blob/v1.9.1/packages/coding-agent/schemas/settings.schema.json) adds the boolean `radiusIntroShown`. An older pin leaves this field unconstrained. [Pi v1.11.0](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/schemas/settings.schema.json) adds the boolean `markdown.showLinkUrls`, checked the same way from that release. `notices` is an object with boolean `cacheMisses`, `cacheWarming`, `compactionCosts` and `reasoningDrops` fields in v1.6.1 and v1.7.0. The deprecated `showCacheMissNotices` is still a boolean. v1.7.0 removes `enableInstallTelemetry`, so a stale value is no longer type-checked. Unknown settings remain permitted.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [settings.md](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/docs/settings.md), [settings.schema.json](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/schemas/settings.schema.json), [settings-manager.ts](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/src/core/settings-manager.ts).

### PI-CFG-003 [MEDIUM] Ignored Pi Project Configuration

Detection: Global-only settings, models and keybindings belong in the agent directory rather than project .pi configuration.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [settings.md](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/docs/settings.md), [settings.schema.json](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/schemas/settings.schema.json), [settings-manager.ts](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/src/core/settings-manager.ts).

### PI-MDL-001 [HIGH] Invalid Pi Model Definition

Detection: Provider and model definitions must match the published models schema, including nested compatibility settings. v1.7.0 types `compat.supportsReasoningReplay` as a boolean and `cost.imageOutput` as a number. From v1.11.0 an entry in `models` is a chat, image or classifier model by its `type` (omitted: chat) and is checked against that form only: a classifier needs `contextWindow`, and an image model's `output` must contain `image`. `imageModelOverrides`, `classifierModelOverrides`, `compat.requiresToolCallId` and `compat.thinkingConfig` are checked from v1.11.0 too. A pin below v1.11.0 ignores these fields and reads every entry as a chat model.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [models.md](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/docs/models.md), [models.schema.json](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/schemas/models.schema.json), [model-config.ts](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/src/core/model-config.ts).

### PI-MDL-002 [HIGH] Unusable Pi Provider Configuration

Detection: OAuth needs an explicit baseUrl. A provider entry must change models, connection parameters or authentication rather than being a no-op. From v1.11.0 `imageModelOverrides` and `classifierModelOverrides` count as such a change.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [models.md](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/docs/models.md), [models.schema.json](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/schemas/models.schema.json), [model-config.ts](https://github.com/earendil-works/pi/blob/v1.11.0/packages/coding-agent/src/core/model-config.ts).

### PI-KB-001 [HIGH] Invalid Pi Keybinding

Detection: Keybinding values and chord syntax must match Pi's published keybindings schema.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-MCP-001 [HIGH] Invalid Pi MCP Configuration

Detection: mcpServers must be an object and autoEnableCodemode a boolean when supplied.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-MCP-002 [HIGH] Invalid Pi MCP Server

Detection: Use a supported transport and the native option types. Project-only overrides can contain enabled, exposure and toolExposure without repeating the global transport. v1.8.0 adds the per-server `protocol` option, which must be `auto` or `2026-07-28` on stdio and HTTP servers; any other value makes Pi reject the server. Earlier releases ignore the field.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [mcp.md](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/mcp.md), [mcp-servers.ts](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/src/core/mcp-servers.ts), [config.ts](https://github.com/earendil-works/pi/blob/v1.8.0/packages/mcp/src/config.ts), [mcp.schema.json](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/schemas/mcp.schema.json).

### PI-MCP-003 [HIGH] Invalid Pi Provider Authentication Scope

Detection: auth.provider is global-only and requires HTTPS or a loopback endpoint.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-MCP-004 [HIGH] Colliding Pi MCP Namespaces

Detection: Server names must remain distinct after hyphens are normalized to underscores.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-MCP-005 [HIGH] Invalid Pi MCP OAuth Configuration

Detection: Use supported registration modes (`auto`, the v1.5.0 default, `dcr` or `cimd`) and valid loopback callback settings with consistent ports.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-MCP-006 [HIGH] Pi MCP Command With Embedded Arguments

Detection: A stdio server's `command` must be one executable. Pi passes it to the process spawner without a shell ("`command` is one executable and `args` contains its arguments. It is not a shell command string."), so `"npx -y foo"` names a program that does not exist and the server fails to start. The v1.8.0 notes say such a command "is now quoted as one command and fails, as it already did on Linux; put the arguments in `args`"; before v1.8.0 it still worked on Windows. A command with a path separator is a path to Pi, resolved against the server's working directory and not looked up on PATH: the shipped transport (pi-mcp 1.8.0 with cross-spawn 7.1.2, run on Linux on 2026-12-06) starts `"my tools/server"` when that file exists in its `cwd` and fails with ENOENT for `"node dist/index.js"` although `dist/index.js` exists. The working directory is `resolve(cwd, expandHome(config.cwd ?? "."))` ("Relative `cwd` values resolve against the session directory."), and a project file is read from `join(options.cwd, CONFIG_DIR_NAME, "mcp.json")`, so for a project `mcp.json` the session directory is the folder that holds `.pi`; the user-level file serves every session and has no one directory. Files are looked at only inside the configured project root. Reported: (1) a first word without a path separator, followed by whitespace, when no later word has a separator (`npx -y foo`: a program name looked up on PATH with arguments); (2) such a first word when a later word can only be an argument: an option (`-y`), or a path that starts at a root, at `~`, at `./` or `../`, or at a Windows drive (`npx -y @scope/pkg`, `node /srv/server.js`); (3) a command of the shape `name word/...` (`node dist/index.js`) when the server's directory is known and no folder up to a separator exists there; (4) a command of that shape where the server's directory is not known, when its first word is a launcher: `node`, `npx`, `npm`, `pnpm`, `yarn`, `bun`, `bunx`, `deno`, `tsx`, `ts-node`, `python` (also followed by digits and dots: `python3`, `python3.12`), `uv`, `uvx`, `pipx`, `poetry`, `pdm`, `go`, `cargo`, `java`, `dotnet`, `php`, `ruby`, `perl`, `docker`, `sh`, `bash`, `zsh`, `pwsh`, `powershell` or `cmd`, ignoring case and a `.exe`, `.cmd` or `.bat` ending (`node dist/index.js`, `npx @scope/pkg`, `bun run src/index.ts`, `bash scripts/start.sh`, `go run cmd/server`). Pi's documentation calls such programs wrappers ("This also stops servers launched through wrappers such as `npx` or `uvx`.") and writes them as the `command` with the rest in `args` (`"command": "npx"`, `pi mcp add -l tools --env API_KEY='${TOOLS_KEY}' -- uvx tools-mcp`); the other names are the common runners, interpreters and shells, and a relative path whose first folder is called `node dist` or `bash scripts` is not plausible; (5) any command of which a leading part, up to some space, is an existing file in the project while the whole string is not (`bin/server --stdio`). Not reported: a command that names an existing file or folder in the project; a relative path whose folder with the space exists in the server's directory, even when the file in it does not (`my tools/server` with a `my tools` folder); a command of the shape `name word/...` where the server's directory is not known (no project root, a `cwd` outside the project or under `~`, the user-level file, a path with `..`) and the first word is not a launcher (`my tools/server`, `server tools/run`), since a path with a space and a program with a path argument cannot be told apart there; a first word that is a path and cannot be settled (`C:\Program Files\nodejs\node.exe`, `/opt/my tools/server`, `/usr/bin/node /srv/server.js`); and a path under `~`. Severity by pin: an error without a `[tool_versions] pi` pin and for 1.8.0 or later; a warning that names the platforms (Linux and macOS, and Windows from 1.8.0) when every release the pin can name is older than 1.8.0, since such a command still ran on Windows there. A partial pin that can name 1.8.0 or later (`1`, `1.8`) counts as current. The release notes name Linux; macOS takes the same code path, because cross-spawn changes a command only on Windows. The diagnostic does not quote the command, which can carry credentials.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [mcp.md](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/mcp.md), [stdio.ts](https://github.com/earendil-works/pi/blob/v1.8.0/packages/mcp/src/transports/stdio.ts), [runtime.ts](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/src/extensions/mcp/runtime.ts), [v1.8.0 release notes](https://github.com/earendil-works/pi/releases/tag/v1.8.0).

### PI-MCP-007 [LOW] Unknown Pi MCP Field

Detection: Info for a field that Pi's published `mcp.json` schema does not list: at the top level, in a stdio or HTTP server entry, and in an HTTP server's `oauth` and `auth` objects. The schema is closed (`additionalProperties: false`) while the runtime is not: "Pi keeps unknown fields at load time, so a mistyped field name changes behavior silently; the schema flags it in the editor." The field names are read from the bundled copy of the v1.8.0 schema, so they follow the schema when it is refreshed. A server with both `url` and `command` is an HTTP server to Pi, which keeps `command` as an unknown field, so the stdio fields are reported there. Project override entries and entries without a transport are left to PI-MCP-002.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [mcp.schema.json](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/schemas/mcp.schema.json), [mcp.md](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/mcp.md), [mcp-config-schema.ts](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/src/core/mcp-config-schema.ts).

### PI-PKG-001 [HIGH] Invalid Pi Package Resources

Detection: Declare Pi resources in an object with string path arrays, string gallery media paths and a string `changelogPath`.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-PKG-002 [MEDIUM] Bundled Pi Host Dependency

Detection: Host-provided Pi runtime packages belong in peerDependencies rather than dependencies to avoid duplicate module instances.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-TH-001 [HIGH] Invalid Pi Theme Structure

Detection: Themes must match the published schema, including required color roles and supported value types.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-TH-002 [HIGH] Invalid Pi Theme Resolution

Detection: Theme names cannot be system or contain slashes. Color variables must exist and be acyclic; literal colors must use supported syntax.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-PR-001 [HIGH] Invalid Pi Prompt YAML

Detection: When frontmatter is parsed as YAML, it must be syntactically valid and within the linter's YAML parser bounds.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-PR-002 [MEDIUM] Ignored Pi Prompt Metadata

Detection: Pi ignores non-string description and argument-hint metadata and uses its normal fallback behavior.

Applies to: `pi`; qualified configuration reference `>=1.4.0`.

Sources: [reference 1](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/configuration.md), [reference 2](https://github.com/earendil-works/pi/blob/v1.5.2/packages/coding-agent/docs/settings.md), [reference 3](https://github.com/earendil-works/pi/tree/v1.5.2/packages/coding-agent/src).

### PI-SK-001 [MEDIUM] Unrecognized Pi Tool Name
**Requirement**: Check portable allowed-tools metadata against Pi built-ins. Pi does not enforce this field.
**Detection**: A name outside read, bash, powershell, edit, write, grep, find and ls (case-sensitive). Extensions can add names.
**Fix**: Check spelling and installed extensions.
**Source**: https://github.com/earendil-works/pi/blob/v1.12.0/packages/coding-agent/src/core/tools/index.ts

## Antigravity CLI Native Configuration

### AGY-CFG-001 [HIGH] Invalid Antigravity Configuration JSON

Detection: Native Antigravity configuration files must contain valid JSON objects.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-CFG-002 [HIGH] Invalid Antigravity Setting

Detection: Settings must satisfy the published types and choices. From 1.5.30, `voice` and the legacy `live` alias are objects: `voiceMode` is `auto`, `live` or `dictation`, `volume` is an integer from 0 to 100, `playbackSpeed` is a number of at least 0, and unknown members are rejected. An older pin ignores those two keys. `live` stays marked deprecated. From 1.5.14, `showThinking` is a boolean and `orchestrator` is an object of `planner` and `executor` strings with no unknown members. A pin below 1.5.14 ignores those keys. From 1.5.28, `usageIndicators` must be an array of distinct values drawn from `context`, `quota` and `reset`. From 1.5.23, `lightColorScheme` and `darkColorScheme` each use their own list of choices. From 1.6.0, custom color schemes exist, so the three scheme settings take any non-empty name; `sharedServer` must be `off`, `attach` or `auto-start` and `agentViewOnStart` a boolean. A pin below 1.6.0 accepts the built-in scheme names only and ignores the other two keys. Unknown settings and editor schema hints remain permitted. `title` is checked like `statusLine`: a command object or the deprecated boolean. `colorScheme: "adaptive"` is accepted for CLI 1.5.23 and later, and when no Antigravity version is pinned; an older pin reports it, because that CLI opens its Settings Error screen for the value. A pin that does not name one release counts as no pin when it can name a release at or above 1.5.23 (`1.5`, `1`, `latest`); a release line that ended earlier (`1.4`) is an older pin.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-CFG-003 [MEDIUM] Misplaced Antigravity Customization

Detection: Hooks and MCP servers are loaded from their dedicated files, not inline settings.json blocks.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-CFG-004 [MEDIUM] Ignored Antigravity Permission Resource

Detection: Use documented action(target) resources without a space before the opening parenthesis. Unparseable resources are ignored.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-CFG-005 [MEDIUM] Antigravity Formatter Fallback

Detection: Unrecognized toolFormatterType values fall back to XML; use a documented formatter or omit the field.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-KB-001 [MEDIUM] Invalid Antigravity Keybinding

Detection: Map actions to arrays of hotkeys. Protected cli.exit and cli.enter shortcuts cannot be disabled.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-MCP-001 [HIGH] Invalid Antigravity MCP Server

Detection: Use a stdio command or Streamable HTTP serverUrl/url and the documented option types. Zero and negative integer timeoutSeconds values are valid.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-MCP-002 [HIGH] Unsupported Antigravity MCP Transport

Detection: Antigravity CLI does not support legacy HTTP+SSE or httpUrl; use Streamable HTTP.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-PL-001 [HIGH] Invalid Antigravity Plugin Field

Detection: Recognized manifest fields must match the native plugin schema. Plugin versions are opaque strings.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-PL-002 [MEDIUM] Ignored Antigravity Plugin Metadata

Detection: Unknown metadata and unsupported string logos are ignored. Name is needed for CLI installation even though folder loading can derive one.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-HK-001 [HIGH] Invalid Antigravity Hook Structure

Detection: Use named hook definitions, matcher groups for tool events, and direct command handlers for other events. The command type is optional. A plugin `hooks.json` in the Agent Plugins format is not checked: the owning `plugin.json` declares an `https://agent-plugins.org/schemas/` `$schema`, and the file holds one `hooks` object with flat handler arrays. A manifest that does not declare the format keeps the checks, whatever `hooks.json` declares. Only when no manifest can be read does a `hooks.json` at a plugin root select the format with its own `$schema`. A workspace or global `hooks.json` is always checked.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-HK-002 [MEDIUM] Unknown Antigravity Hook Event

Detection: Use one of the lifecycle events supported by the native CLI; unrelated client events are not interchangeable. A plugin `hooks.json` in the Agent Plugins format (see AGY-HK-001) is not checked; its `UserPromptSubmit` event belongs to that format.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-RL-001 [HIGH] Invalid Antigravity Rule Trigger

Detection: Modular rules need YAML frontmatter with always_on, model_decision, glob or manual as the trigger.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents), [reference 6](https://antigravity.google/docs/customization-discovery).

### AGY-RL-002 [HIGH] Invalid Antigravity Rule Metadata

Detection: model_decision requires a description; glob requires a non-empty globs or glob string. Declared metadata must use its native types.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents), [reference 6](https://antigravity.google/docs/customization-discovery).

### AGY-RL-003 [HIGH] Truncated Antigravity Rule

Detection: Antigravity truncates individual rules above 24,000 bytes after file includes are expanded.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents), [reference 6](https://antigravity.google/docs/customization-discovery).

### AGY-RL-004 [HIGH] Invalid Antigravity Rule Registry

Detection: Rule registry inherits and entries arrays contain path objects with optional include_only and exclude string lists.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents), [reference 6](https://antigravity.google/docs/customization-discovery).

### AGY-AG-001 [HIGH] Invalid Antigravity Agent YAML

Detection: Agent definitions need a complete YAML frontmatter object.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

### AGY-AG-002 [HIGH] Invalid Antigravity Agent Metadata

Detection: Set the required name and description and valid field types. Model identifiers are open strings, not a closed three-alias list.

Applies to: `antigravity`; qualified configuration reference `>=1.4.9`.

Sources: [reference 1](https://antigravity.google/docs/settings?tab=cli), [reference 2](https://antigravity.google/docs/plugins), [reference 3](https://antigravity.google/docs/hooks), [reference 4](https://antigravity.google/docs/rules), [reference 5](https://antigravity.google/docs/subagents).

## Grok Code Native Configuration

### GRK-CFG-001 [HIGH] Invalid Grok Configuration Syntax

Detection: Native Grok TOML and JSON files must use the syntax expected for their file type.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-CFG-002 [MEDIUM] Ignored Grok Project Setting

Detection: Project config.toml contributes mcp_servers, plugins and permission only. Other settings belong in user configuration.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-CFG-003 [MEDIUM] Invalid Grok Setting Value

Detection: Documented static settings must use their native field types and choices; extension and future settings remain open. The qualified contract now accepts `keys.vim = "all"` ("`/vim-mode all` enables full Vim editing inside the agent prompt", CLI 1.0.79) alongside `off` and `nav`. `[cli] channel` is a string, not a closed choice: blank, `stable`, `alpha` and `enterprise` are the public channels (compared trimmed and lowercased), and any other name is accepted when the same file defines a `[cli.channels.<name>]` table. The Grok Build 2.0 installer writes `channel = "unified"` (or `"unified-alpha"`) with that table. A name that is neither public nor defined in the file is reported, because "Grok ignores any other value, and `grok inspect` shows a warning" (the CLI's bundled configuration reference); a table kept in another configuration file is not visible to this check.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://grok.com/product/build/changelog), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8), [reference 6](https://x.ai/cli/unified/install.sh).

### GRK-CFG-004 [MEDIUM] Retired or Legacy Grok Setting

Detection: Remove retired settings and migrate legacy vim navigation configuration to keys.vim for current releases.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-CFG-005 [MEDIUM] Ignored Grok Policy Lock

Detection: The bypass-permissions lock is honored only from root-owned system policy, not user-writable configuration.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-CFG-006 [HIGH] Invalid Grok Version Override

Detection: Version override bounds must be semantic versions; reversed bounds cannot select a release.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-SBX-001 [HIGH] Redefined Grok Sandbox Builtin

Detection: Custom sandbox profiles cannot redefine off, workspace, read-only, strict, devbox or minimal (the `minimal` builtin added by CLI 1.0.82, "New `minimal` sandbox profile and `workspace_write` option"; x.ai changelog, verified 2026-11-20). `minimal` is reserved only when the pinned grok-code version is 1.0.82 or later; a pin below 1.0.82 has no such builtin, so its custom `profiles.minimal` is valid, and unpinned files are checked against the latest release. `workspace_write` (CLI 1.0.82) is typed under GRK-SBX-002: a boolean, from the bundled CLI guide's field table.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-SBX-002 [HIGH] Invalid Grok Sandbox Profile

Detection: Use a documented extends value and valid network/path-list fields in custom profiles. `extends` takes `workspace`, `devbox`, `read-only`, `strict` or `minimal`, and `workspace_write` is a boolean (both from CLI 1.0.82, "New `minimal` sandbox profile and `workspace_write` option"; the bundled CLI guide's field table). From CLI 1.0.90 the file is closed: "unknown keys in sandbox.toml are reported as errors", and the bundled guide says Grok "ignores the whole `sandbox.toml`". A key outside `profiles` at the root and an unknown key inside a profile are errors for grok-code pinned to 1.0.90 or later, or unpinned; a pin below 1.0.90 keeps the open shape.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-MCP-001 [HIGH] Invalid Grok MCP Server

Detection: Configure native stdio or remote servers with the documented field types and transport settings, including the `headers_helper` string command added by CLI 1.0.88 ("MCP servers can now specify a `headers_helper` command to provide dynamic request headers"; x.ai changelog, verified 2026-11-20). The string type is required only when the pinned grok-code version is 1.0.88 or later (or unpinned); a pin below 1.0.88 does not read the field, so any value keeps the unknown-field treatment.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-HK-001 [HIGH] Invalid Grok Hook Handler

Detection: Use native event matcher groups with command or HTTP handlers and valid option types, including current args support.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-HK-002 [MEDIUM] Unknown Grok Hook Event

Detection: Grok skips unknown events. Use supported native or compatibility event aliases.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-HK-003 [MEDIUM] Invalid Grok Hook Matcher

Detection: Hook matcher expressions must be valid in Grok's regex dialect, or use the match-all form.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-HK-004 [MEDIUM] Ignored Grok Hook failClosed

Detection: A hook handler with `"failClosed": true` under an event other than `PreToolUse` or `UserPromptSubmit`. The hooks guide: "It applies to the two events that gate what happens next, `PreToolUse` and `UserPromptSubmit`; on any other event it is ignored and logged." The other spellings the CLI maps to those two events count as them (`pre_tool_use`, `preToolUse`, `beforeShellExecution`, `beforeMCPExecution`, `beforeReadFile`, `user_prompt_submit`, `beforeSubmitPrompt`). Only a literal `true` is reported. The check covers hook files, `[hooks]` in `config.toml`, plugin hooks and hooks in agent frontmatter. `failClosed` arrived in CLI 1.0.71 ("Hooks accept `"failClosed": true`"), so a `grok_code` pin below 1.0.71 is not checked.

Applies to: `grok-code`; `>=1.0.71`.

Sources: [hooks guide](https://docs.grok.com/build/features/hooks), [changelog](https://grok.com/product/build/changelog), [hook event aliases](https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-hooks/src/event.rs).

### GRK-PL-001 [HIGH] Invalid Grok Plugin Manifest

Detection: A supplied manifest needs a valid native name and typed component metadata; versions remain opaque strings.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-PL-002 [MEDIUM] Escaping Grok Plugin Component

Detection: Component paths must resolve inside the plugin root. Absolute paths inside that root are valid.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-AG-001 [HIGH] Invalid Grok Agent YAML

Detection: Native agents need complete YAML frontmatter with the fields required by the native deserializer.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-AG-002 [HIGH] Invalid Grok Agent Metadata

Detection: Agent metadata must match native types, including YAML string coercion, MCP inheritance and complete recovery policies.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-AG-003 [HIGH] Invalid Grok Role or Persona

Detection: Use native role/persona types and complete declared input/output fields.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-AG-004 [MEDIUM] Restricted Grok Plugin Agent Field

Detection: Plugin agents cannot supply privileged hooks, inline MCP declarations or bypassPermissions.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-SK-001 [LOW] Grok Skill Tool Policy Advisory

Detection: allowed-tools in a Grok skill neither grants nor restricts tools; configure permissions or an agent policy for restrictions.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-SK-002 [MEDIUM] Ignored Grok Skill Boolean

Detection: Only literal true enables user-invocable and disable-model-invocation; use native booleans rather than yes/no or strings.

Applies to: `grok-code`; qualified configuration reference `>=1.0.70`.

Sources: [reference 1](https://docs.x.ai/build/settings/reference), [reference 2](https://docs.x.ai/build/features/hooks), [reference 3](https://docs.x.ai/build/features/skills-plugins-marketplaces), [reference 4](https://x.ai/changelog/build), [reference 5](https://github.com/xai-org/grok-build/tree/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8).

### GRK-WF-001 [HIGH] Grok Workflow Front-Matter Comment Does Not Load

Detection: A workflow module that does not open with a usable front-matter comment. A workflow is a `.js` file directly in `.grok/workflows/`, `~/.grok/workflows/` or `$GROK_HOME/workflows/`. Each branch takes its level from its source.

Error, stated by the public workflows guide ("The file opens with the comment shown above. Only blank lines and a `#!` line may come before it; an `import` or `"use strict";` above it stops the file from loading"): any line other than a blank line or a `#!` line before `/**`, and a file with no such comment.

Warning, read only in the 2.0.13 binary and stated by no public page yet: a first comment line that is not exactly `/**`; a `#!` line that is not the first line of the file (the public page allows "a `#!` line", the bundled guide "a `#!` first line"); a comment line that does not start with ` *`; a comment that does not close with a bare ` */` line (a value that contains `*/` ends it early); fewer than two `---` lines; and a UTF-8 BOM. These become errors when a public page states them.

A warning about the shape of the comment does not end the check, so it cannot hide an error further down the same comment. After a BOM, a `#!` line below line 1, an opening that is not exactly `/**`, a line without ` *` (read as the line it would be with the prefix) or a close that is not bare, the keys are still read wherever the two `---` lines can be found, and GRK-WF-002 to GRK-WF-004 run on them. Each shape problem is reported once per file. The check stops where the keys cannot be read: a comment that ends on its first line, a comment cut off before its closing `---` (a value that holds `*/` does that), and fewer than two `---` lines. A comment with no close at all is reported on the line where it breaks off. Grok names one reason per file (`/workflow list` "lists each file it left out and why"); reporting the later findings in the same run is an agnix choice and says nothing more about Grok.

The shape of the comment and the BOM come from a binary probe, not from the public page: `strings -a` on `agent-host-2.0.13-macos-aarch64` from `storage.googleapis.com/grok-build-public-artifacts/cli/unified/` (sha256 `f32e573dfcc432013d72bfba2f185999040760ca2a1609bbae72a63f599921aa`, equal to the published `.sha256`), read on 2026-12-05 and again on 2026-12-06. The guide bundled in that binary says "The first line is exactly `/**`, with no spaces around it and no byte-order mark before it (only blank lines and a `#!` first line may come before it), every line up to the closing ` */` starts with ` *`, and the keys sit between two `---` lines" and "Each value is one line and can't contain `*/`", and that `/workflow list` "lists each file it left out and why, such as a broken front matter or code above it". The loader's own messages in the binary name each refusal: "the workflow must start with a front-matter comment", "the front-matter comment's first line must be exactly `/**`, with no spaces around it", "every front-matter comment line must start with ` *`", "the front-matter comment must close with a bare ` */` line", "front matter is missing its opening ---", "front matter is missing its closing ---" and "the file starts with a byte-order mark (BOM): save it as UTF-8 without one". GRK-WF-002 to GRK-WF-004 use the same probe where they say so.

Applies to: `grok-code`; `>=2.0.5`, the release whose changelog introduces JavaScript workflows. A `grok_code` pin below 2.0.5 is not checked.

Sources: [workflows guide](https://docs.grok.com/build/features/workflows), [changelog](https://grok.com/product/build/changelog).

### GRK-WF-002 [HIGH] Grok Workflow Front-Matter Key Refused

Detection: Between the two `---` lines of a workflow's front matter. Error, stated by the public workflows guide ("Any other key, or a key other than `phase` given twice, stops the file from loading, and `/<name>` answers with the reason, such as `unknown front-matter key: model`."): a key other than `name`, `description`, `when_to_use` and `phase`, and a second `name`, `description` or `when_to_use` line. Warning, read only in the 2.0.13 binary and stated by no public page yet: a line with no colon, which rests on the loader message "front-matter lines must be `key: value`" (binary probe, see GRK-WF-001). An empty comment line is not reported.

Applies to: `grok-code`; `>=2.0.5`, the release whose changelog introduces JavaScript workflows. A `grok_code` pin below 2.0.5 is not checked.

Sources: [workflows guide](https://docs.grok.com/build/features/workflows), [changelog](https://grok.com/product/build/changelog).

### GRK-WF-003 [HIGH] Invalid Grok Workflow Name or Description

Detection: Error, stated by the public workflows guide: a workflow front matter with no `name` or no `description` (both "Required: Yes"), a `name` that is not "Lowercase letters and digits joined by single hyphens", and a `name` that differs from the file name ("It must match the file name without `.js`"; the loader message in the 2.0.13 binary is "the file stem is not the front-matter name"). Warning, read only in the 2.0.13 binary and stated by no public page yet: a value over the size limits of the guide bundled in the CLI, `name` "at most 64 bytes", `description` "at most 1024 bytes", `when_to_use` "at most 2048 bytes" (binary probe, see GRK-WF-001; the loader message is built from " must be at most " and " UTF-8 bytes (got "). An empty `description` value is not reported: no source says what Grok does with it.

Applies to: `grok-code`; `>=2.0.5`, the release whose changelog introduces JavaScript workflows. A `grok_code` pin below 2.0.5 is not checked.

Sources: [workflows guide](https://docs.grok.com/build/features/workflows), [changelog](https://grok.com/product/build/changelog).

### GRK-WF-004 [MEDIUM] Repeated Grok Workflow Phase Title

Detection: Both branches are warnings, which is why the rule is MEDIUM. Two `phase` lines with the same title, the text before ` -- `: the public workflows guide asks for different titles ("Repeat the key once per phase, in order, with a different title each time.") and does not say what Grok does with a repeated one; that the file is refused is read only in the 2.0.13 binary ("At most 64 phases, with unique titles" in the bundled guide, and the loader message "duplicate phase title"; binary probe, see GRK-WF-001). More than 64 `phase` lines: the same line of the bundled guide and the loader message built from "the front matter must have at most " and " `phase` lines (got "; no public page states a cap. Both become errors when a public page states the refusal. Titles are compared exactly.

Applies to: `grok-code`; `>=2.0.5`, the release whose changelog introduces JavaScript workflows. A `grok_code` pin below 2.0.5 is not checked.

Sources: [workflows guide](https://docs.grok.com/build/features/workflows), [changelog](https://grok.com/product/build/changelog).

## Oh My Pi (OMP) Native Configuration

### OMP-CFG-001 [HIGH] Invalid OMP Configuration YAML

Detection: `config.yml` and `config.yaml` must parse as YAML with an object at the root.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [settings.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/modes/settings.ts), [settings](https://omp.sh/docs/settings).

### OMP-CFG-002 [MEDIUM] Unknown OMP Setting

Detection: Every leaf in a settings file must be a setting declared by the upstream `register({...})` declarations, or a runtime key written by the CLI itself (`setupComplete`, `approvals`). Unknown containers are flagged once, at the container, when nothing below them matches a known setting.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [settings.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/modes/settings.ts), [settings-defs.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/settings-defs.ts), [settings](https://omp.sh/docs/settings).

### OMP-CFG-003 [MEDIUM] Invalid OMP Setting Value

Detection: Known settings must use their declared type (string, number, boolean, array, record) and, where declared, one of the declared enum values.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [settings.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/modes/settings.ts), [settings](https://omp.sh/docs/settings).

### OMP-CFG-004 [MEDIUM] Literal Credential in OMP Configuration

Detection: Credential-typed settings in `config.yml` must not hold literal secrets or unexpanded `$VAR` strings. `live.apiKey` accepts a bare environment variable name (for example `OPENAI_API_KEY`) or a `!command` helper; `mnemopi.embeddingApiKey` and `mnemopi.llmApiKey` accept a bare environment variable name; other credential settings rely on their dedicated environment variables when omitted from `config.yml`.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [live/settings.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/live/settings.ts), [settings](https://omp.sh/docs/settings).

### OMP-MDL-001 [HIGH] Invalid OMP Models Definition

Detection: `models.yml` must satisfy the ArkType bundle in `models-config-schema-bundle.ts`: provider `api`, `type` and `discovery.type` are closed enums, each model requires an `id`, and numeric fields must be numbers.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [models-config-schema-bundle.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/models-config-schema-bundle.ts), [models](https://omp.sh/docs/models).

### OMP-MDL-002 [MEDIUM] Literal API Key in OMP Models

Detection: Provider `apiKey` and secret-shaped `headers` values in `models.yml` must use a bare environment variable name (for example `ANTHROPIC_API_KEY`) or a `!command` helper, matching `resolveConfigValue`, rather than literals or unexpanded `$VAR` strings.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [resolve-config-value.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/resolve-config-value.ts), [models](https://omp.sh/docs/models).

### OMP-MDL-003 [HIGH] Duplicate Model ID in OMP Provider

Detection: A provider's `models` array must not repeat an `id`.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [models-config-schema-bundle.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/models-config-schema-bundle.ts), [models](https://omp.sh/docs/models).

### OMP-KB-001 [MEDIUM] Unknown OMP Keybinding Action

Detection: Every key in `keybindings.yml` must be an action ID declared in the keybinding tables (for example `app.model.cycleForward`, `tui.editor.redo`).

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [app-keybindings.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/keybindings/app-keybindings.ts), [keybindings](https://omp.sh/docs/keybindings).

### OMP-KB-002 [HIGH] Invalid OMP Keybinding Binding

Detection: A binding must be a chord string or an array of chord strings; an empty array unbinds the action.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [app-keybindings.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/keybindings/app-keybindings.ts), [keybindings](https://omp.sh/docs/keybindings).

### OMP-KB-003 [MEDIUM] Malformed OMP Keybinding Chord

Detection: Chords are modifiers (`ctrl`, `alt`, `shift`, `super`) joined with `+` to a final key: a single printable ASCII character (including `+` as in `ctrl++`), a named key (`enter`, `esc`, `clear`, `space`, ...) or `F1`-`F12`. Duplicate modifiers, empty segments and unsupported modifier names (`cmd`, `meta`, `option`, `control`) are reported.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [key-id.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/keybindings/key-id.ts), [keybindings](https://omp.sh/docs/keybindings).

### OMP-MCP-001 [HIGH] Invalid OMP MCP Configuration

Detection: `mcp.json` must satisfy the published `mcp-schema.json` (vendored verbatim): an object with an `mcpServers` map, `stdio` servers requiring `command`, `http`/`sse` servers requiring `url`, and a closed `type` enum.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [mcp-schema.json](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/mcp-schema.json), [mcp-config](https://omp.sh/docs/mcp-config).

### OMP-MCP-002 [MEDIUM] Literal Secret in OMP MCP Configuration

Detection: Credential fields (`apiKey`, `clientSecret`, `token`, `password`, `secret`) must use a `${VAR}` or `${VAR:-default}` placeholder, and secret-named `env` entries and secret-shaped `headers` values must use `${VAR}`, a bare environment variable name, or a `!command` helper rather than literals or unexpanded unbraced `$VAR` strings.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [mcp-schema.json](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/mcp-schema.json), [mcp-config](https://omp.sh/docs/mcp-config).

### OMP-PL-001 [HIGH] OMP Plugin Manifest Missing Name

Detection: A `plugin.json` manifest must declare a non-empty string `name`.

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [marketplace.md](https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/marketplace.md), [plugins.md](https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/plugins.md).

### OMP-PL-002 [HIGH] Invalid OMP Marketplace Catalog

Detection: A `.omp-plugin/marketplace.json` catalog must declare `name`, `owner.name`, and a `plugins` array whose entries each declare `name` and a valid `source` (a non-empty path/name string or a `github`, `url`, `git-subdir` or `npm` source object).

Applies to: `omp`; qualified configuration reference `>=19.9.1`.

Sources: [marketplace/types.ts](https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/extensibility/plugins/marketplace/types.ts), [marketplace.md](https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/marketplace.md).
