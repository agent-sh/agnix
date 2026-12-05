---
id: kr-rv-001
title: "KR-RV-001: REVIEW.md Over the Kiro Reviewer Limit"
sidebar_label: "KR-RV-001"
description: "agnix rule KR-RV-001 checks for review.md over the kiro reviewer limit in kiro reviewer files. Severity: HIGH. See examples and fix guidance."
keywords: ["KR-RV-001", "review.md over the kiro reviewer limit", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-001`
- **Severity**: `HIGH`
- **Category**: `Kiro Reviewer`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `kiro`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/kirodotdev/kiro-reviewer-action/blob/main/README.md
- https://github.com/kirodotdev/kiro-reviewer-action/blob/v0.0.2/src/limits.ts

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
REVIEW.md (140,000 bytes)
```

### Valid

```text
REVIEW.md (2,000 bytes):
# Review guidance

- All database access goes through `src/db/`.
```
