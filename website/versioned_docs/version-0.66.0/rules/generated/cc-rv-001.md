---
id: cc-rv-001
title: "CC-RV-001: REVIEW.md in a Skipped Test Directory"
sidebar_label: "CC-RV-001"
description: "agnix rule CC-RV-001 checks for review.md in a skipped test directory in claude code review files. Severity: LOW. See examples and fix guidance."
keywords: ["CC-RV-001", "review.md in a skipped test directory", "claude code review", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-RV-001`
- **Severity**: `LOW`
- **Category**: `Claude Code Review`
- **Normative Level**: `SHOULD`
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
services/billing/tests/REVIEW.md
```

### Valid

```text
services/billing/REVIEW.md
```
