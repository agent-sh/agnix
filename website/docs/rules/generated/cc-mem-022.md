---
id: cc-mem-022
title: "CC-MEM-022: Instruction File Exceeds Character Limit"
sidebar_label: "CC-MEM-022"
description: "agnix rule CC-MEM-022 checks for instruction file exceeds character limit in claude memory files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["CC-MEM-022", "instruction file exceeds character limit", "claude memory", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-MEM-022`
- **Severity**: `MEDIUM`
- **Category**: `Claude Memory`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-24`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `>=2.1.309`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/memory
- https://code.claude.com/docs/en/model-config

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```markdown
# API rules

(150 lines of 300 characters each: 45,000 characters)
```

### Valid

```markdown
# API rules

(under 40,000 characters; other topics live in their own .claude/rules/ files)
```
