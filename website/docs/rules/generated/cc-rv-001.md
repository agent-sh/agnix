---
id: cc-rv-001
title: "CC-RV-001: Subdirectory REVIEW.md in a Skipped Directory"
sidebar_label: "CC-RV-001"
description: "agnix rule CC-RV-001 checks for subdirectory review.md in a skipped directory in claude code review files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["CC-RV-001", "subdirectory review.md in a skipped directory", "claude code review", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-RV-001`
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
services/billing/tests/REVIEW.md
```

### Valid

```text
services/billing/REVIEW.md
```
