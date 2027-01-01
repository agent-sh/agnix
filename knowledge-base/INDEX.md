# agnix Knowledge Base - Master Index

> 808 validation rules across 49 categories, sourced from 75+ references


---

## Quick Navigation

| What You Need | Start Here |
|---------------|------------|
| **Implement validator** | [VALIDATION-RULES.md](./VALIDATION-RULES.md) - 808 rules with detection logic |

| **Understand a standard** | [standards/](#standards) - HARD-RULES files |
| **Learn best practices** | [standards/](#standards) - OPINIONS files |
| **Find patterns** | [PATTERNS-CATALOG.md](./PATTERNS-CATALOG.md) - 70 patterns from agentsys |
| **Get platform context** | [agent-docs/](#agent-docs) - 10 reference docs |
| **Cross-platform support** | [standards/multi-platform-HARD-RULES.md](./standards/multi-platform-HARD-RULES.md) |
| **Find rule gaps** | [agent-config-optional-fields.md](./agent-config-optional-fields.md) - Optional field coverage gaps |
| **Track tools/research** | [RESEARCH-TRACKING.md](./RESEARCH-TRACKING.md) - Tool inventory and monitoring |
| **Monthly review** | [MONTHLY-REVIEW.md](./MONTHLY-REVIEW.md) - Review checklist and completed reviews |

---

## Document Structure

```
knowledge-base/
├── INDEX.md                        # This file
├── README.md                       # Detailed navigation guide
├── VALIDATION-RULES.md             # Master validation reference (808 rules)

├── PATTERNS-CATALOG.md             # 70 production-tested patterns
├── RESEARCH-TRACKING.md            # Tool inventory and monitoring process
├── MONTHLY-REVIEW.md               # Monthly review checklist and history
├── agent-config-optional-fields.md # Gap analysis: optional fields across S/A-tier tools
│
├── standards/                      # HARD-RULES and OPINIONS by topic
│   ├── README.md                   # Standards navigation
│   ├── RESEARCH-SUMMARY.md         # Research methodology
│   │
│   ├── agent-skills-HARD-RULES.md  # 19KB - Non-negotiable requirements
│   ├── agent-skills-OPINIONS.md    # 36KB - Best practices
│   │
│   ├── mcp-HARD-RULES.md           # 33KB - Protocol requirements
│   ├── mcp-OPINIONS.md             # 36KB - Design patterns
│   │
│   ├── claude-code-HARD-RULES.md   # 34KB - Technical specs
│   ├── claude-code-OPINIONS.md     # 40KB - Usage patterns
│   │
│   ├── multi-platform-HARD-RULES.md # 15KB - Compatibility matrix
│   ├── multi-platform-OPINIONS.md  # 27KB - Cross-platform tips
│   │
│   ├── prompt-engineering-HARD-RULES.md  # 16KB - Research-backed
│   └── prompt-engineering-OPINIONS.md    # 21KB - Best practices
│
└── agent-docs/                     # 10 reference docs (mixed sources)
    ├── CLAUDE-CODE-REFERENCE.md
    ├── CODEX-REFERENCE.md
    ├── OPENCODE-REFERENCE.md
    ├── PROMPT-ENGINEERING-REFERENCE.md
    ├── FUNCTION-CALLING-TOOL-USE-REFERENCE.md
    ├── LLM-INSTRUCTION-FOLLOWING-RELIABILITY.md
    ├── CONTEXT-OPTIMIZATION-REFERENCE.md
    └── KNOWLEDGE-LIBRARY.md
```

---

## Coverage Summary

### Standards Researched

| Standard | Sources | HARD RULES | OPINIONS | Rules Extracted |
|----------|---------|------------|----------|-----------------|
| **Agent Skills** | 12 | 19KB | 36KB | 15 rules |
| **MCP** | 11 | 33KB | 36KB | 24 rules |
| **Claude Code** | 10 | 34KB | 40KB | 42 rules |
| **Multi-Platform** | 15 | 15KB | 27KB | 6 rules |
| **Prompt Eng** | 15 | 16KB | 21KB | 6 rules |
| **AGENTS.md** | 5 | - | - | 6 rules |
| **Cursor** | 2 | - | - | 9 rules |
| **agentsys** | 12 | - | - | 70 patterns |
| **Total** | **75+** | **117KB** | **160KB** | **808 rules** |


### Validation Rules by Category

| Category | Rules | HIGH | MEDIUM | LOW | Auto-Fix |
|----------|-------|------|--------|-----|----------|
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

## Key Findings

### Research-Backed Rules (Empirical Evidence)

1. **Lost in the Middle** (Liu et al., 2023) → PE-001
   - Critical content in middle loses recall
   - Position at start or end

2. **Positive Framing** (Multiple studies) → PE-006
   - "Do X" outperforms "Don't do Y"
   - Measured improvement in compliance

3. **Constraint Strength** (Instruction-following research) → CC-MEM-007
   - MUST > imperatives > should > try to
   - Weak language reduces compliance

4. **Claude Long-Context** (Anthropic, 2023) → PE-001
   - Single prompt change: 27% → 98% accuracy
   - "Here is the most relevant sentence" dramatically improved retrieval

### Surprising Discoveries

1. **AGENTS.md is supported by multiple tools** - but not universal (XP-002)
2. **Hook types restricted by event** - prompt, agent, http and mcp_tool hooks each run on a subset of events; `Setup` runs only command hooks (CC-HK-002)
3. **Windows paths break skills** - Must use `/` even on Windows (AS-014)
4. **No defense against prompt injection** - Unsolved problem (MCP security)

---

## Usage Guide

### For Implementation

**Start here**: [VALIDATION-RULES.md](./VALIDATION-RULES.md) - 808 rules with rule IDs (AS-001, CC-HK-001, etc.)

- Detection pseudocode
- Auto-fix implementations
- Priority matrix (P0/P1/P2)

**Reference**: [standards/](./standards/)
- HARD-RULES: What will break
- OPINIONS: What's better

### For Understanding Platforms

**Claude Code**:
- [claude-code-HARD-RULES.md](./standards/claude-code-HARD-RULES.md) - Complete technical specs
- [claude-code-OPINIONS.md](./standards/claude-code-OPINIONS.md) - Design patterns

**MCP**:
- [mcp-HARD-RULES.md](./standards/mcp-HARD-RULES.md) - Protocol compliance
- [mcp-OPINIONS.md](./standards/mcp-OPINIONS.md) - Tool design patterns

**Multi-Platform**:
- [multi-platform-HARD-RULES.md](./standards/multi-platform-HARD-RULES.md) - Compatibility matrix
- [multi-platform-OPINIONS.md](./standards/multi-platform-OPINIONS.md) - Best practices

### For Context

**Prompt Engineering**: [prompt-engineering-HARD-RULES.md](./standards/prompt-engineering-HARD-RULES.md)

---

## Validation Implementation Checklist

### Week 3: Core Rules (P0)

Parser Setup:
- [x] YAML frontmatter parser
- [x] JSON config parser
- [x] Markdown @import extractor
- [x] XML tag parser

Skills Validation:
- [x] AS-001: Frontmatter exists
- [x] AS-002: Name field exists
- [x] AS-003: Description field exists
- [x] AS-004: Name format valid
- [x] AS-010: Trigger phrase present
- [x] CC-SK-001: Model value valid
- [x] CC-SK-006: Dangerous auto-invocation
- [x] CC-SK-007: Unrestricted Bash

Hooks Validation:
- [x] CC-HK-001: Valid event name
- [x] CC-HK-002: Hook type on unsupported event
- [x] CC-HK-003: Matcher required
- [x] CC-HK-005: Type field exists
- [x] CC-HK-006: Missing command field
- [x] CC-HK-007: Missing prompt field
- [x] CC-HK-008: Script file not found
- [x] CC-HK-009: Dangerous command pattern

Memory Validation:
- [x] CC-MEM-001: Import paths exist
- [x] PE-005: Generic instructions

XML & References:
- [x] XML-001: Tag balance
- [x] REF-001: Import resolution

### Week 4: Quality Rules (P1)

Skills:
- [x] AS-011 through AS-015
- [x] CC-SK-002 through CC-SK-005

Memory:
- [x] CC-MEM-007, CC-MEM-009, CC-MEM-010

Agents:
- [x] CC-AG-001 through CC-AG-006

Plugins:
- [x] CC-PL-001 through CC-PL-005

### Week 5-6: Advanced (P2)

- [x] MCP protocol validation
- [x] Prompt engineering analysis
- [x] Cross-platform compatibility

---

## Maintenance

### Update Triggers

Update knowledge base when:
- Agent Skills spec updates
- MCP protocol version change
- Claude Code releases new features
- New research published on prompt engineering
- agentsys enhance patterns updated

### Update Process

1. Re-run research agents on updated sources
2. Extract new HARD-RULES
3. Update VALIDATION-RULES.md with new rule IDs
4. Add test fixtures for new patterns
5. Implement new validators
6. Update this index

### Monthly Review

Follow the structured monthly review process in [MONTHLY-REVIEW.md](./MONTHLY-REVIEW.md) to check for upstream changes across all monitored tools and research sources. The review cadence is the 1st week of each month, with per-tier checklists ensuring S-tier tools get the most attention.

---

## Statistics

```
Total Documents:       31 files
Total Lines:          18,900 lines
Total Size:           650KB
Standards Covered:     5 (Agent Skills, MCP, Claude Code, Multi-Platform, Prompt Eng)
Sources Consulted:    75+ (specs, docs, research papers, repos)
Research Agents:       5 (10+ sources each)
Validation Rules:     808 rules
Auto-Fixable Rules:   124 rules

Test Fixtures:        116 files
Platforms Analyzed:   9 (Claude Code, Codex CLI, OpenCode, Copilot, Cursor, Cline, Roo-Cline, Continue.dev, Aider)
```

---

**Status**: Knowledge base integrated with the active validation engine
**Next**: Keep `rules.json` and `VALIDATION-RULES.md` synchronized as rules evolve
**Confidence**: HIGH - all rules sourced from official specs or research
