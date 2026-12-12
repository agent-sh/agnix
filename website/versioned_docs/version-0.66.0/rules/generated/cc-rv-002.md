---
id: cc-rv-002
title: "CC-RV-002: REVIEW.md Over a Byte Limit - Claude Code Review"
sidebar_label: "CC-RV-002"
description: "agnix rule CC-RV-002 checks for review.md over a byte limit in claude code review files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["CC-RV-002", "review.md over a byte limit", "claude code review", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-RV-002`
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
REVIEW.md (4,000 bytes):
@review-security.md

review-security.md (160,000 bytes)
```

### Valid

```text
REVIEW.md (4,000 bytes):
@review-security.md

review-security.md (20,000 bytes)
```
