---
id: kr-rv-003
title: "KR-RV-003: Kiro Review Rule Without A Valid ID Or Rule Text"
sidebar_label: "KR-RV-003"
description: "agnix rule KR-RV-003 checks for kiro review rule without a valid id or rule text in kiro reviewer files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["KR-RV-003", "kiro review rule without a valid id or rule text", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-003`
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
- https://kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli/

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `true`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
custom-rules:
  - id: no sql concat
    rule: Build SQL with parameters.
  - id: changelog-entry
```

### Valid

```text
custom-rules:
  - id: no-sql-concat
    rule: Build SQL with parameters.
    file-patterns: ['src/**/*.ts']
```
