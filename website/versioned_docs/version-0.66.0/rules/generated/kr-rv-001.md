---
id: kr-rv-001
title: "KR-RV-001: REVIEW.md Over the Kiro Reviewer Limit"
sidebar_label: "KR-RV-001"
description: "agnix rule KR-RV-001 checks for review.md over the kiro reviewer limit in kiro reviewer files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["KR-RV-001", "review.md over the kiro reviewer limit", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-001`
- **Severity**: `MEDIUM`
- **Category**: `Kiro Reviewer`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `kiro`
- **Version Range**: `>=3.8.1`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/kirodotdev/kiro-reviewer-action/blob/38343df463d6795ee92c5dd62e5be6299b925e33/README.md
- https://github.com/kirodotdev/kiro-reviewer-action/blob/38343df463d6795ee92c5dd62e5be6299b925e33/src/limits.ts
- https://kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli/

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
