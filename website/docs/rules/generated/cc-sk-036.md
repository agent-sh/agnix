---
id: cc-sk-036
title: "CC-SK-036: Tool Grant Without a Body Mention - Claude Skills"
sidebar_label: "CC-SK-036"
description: "agnix rule CC-SK-036 checks for tool grant without a body mention in claude skills files. Severity: LOW. See examples and fix guidance."
keywords: ["CC-SK-036", "tool grant without a body mention", "claude skills", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-SK-036`
- **Severity**: `LOW`
- **Category**: `Claude Skills`
- **Normative Level**: `BEST_PRACTICE`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-31`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/skills

## Test Coverage Metadata

- Unit tests: `false`
- Fixture tests: `false`
- E2E tests: `true`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```markdown
allowed-tools: Bash(git:*)
---
Run `uv test`.
```

### Valid

```markdown
allowed-tools: Bash(git:*)
---
Run `git status`.
```
