---
id: cc-rv-003
title: "CC-RV-003: REVIEW.md Include Line Not Applied"
sidebar_label: "CC-RV-003"
description: "agnix rule CC-RV-003 checks for review.md include line not applied in claude code review files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["CC-RV-003", "review.md include line not applied", "claude code review", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-RV-003`
- **Severity**: `MEDIUM`
- **Category**: `Claude Code Review`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/code-review-customize

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
# Review instructions

@docs/review-rules.md
@Review-Security.md
```

### Valid

```text
# Review instructions

@review-security.md
@.claude/skills/api-review/SKILL.md
```
