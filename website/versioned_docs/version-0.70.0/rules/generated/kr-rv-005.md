---
id: kr-rv-005
title: "KR-RV-005: Unknown Kiro Review Rule Field - Kiro Reviewer"
sidebar_label: "KR-RV-005"
description: "agnix rule KR-RV-005 checks for unknown kiro review rule field in kiro reviewer files. Severity: LOW. See examples and fix guidance."
keywords: ["KR-RV-005", "unknown kiro review rule field", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-005`
- **Severity**: `LOW`
- **Category**: `Kiro Reviewer`
- **Normative Level**: `SHOULD`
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
  - id: no-sql-concat
    rule: Build SQL with parameters.
    file_patterns: ['src/**/*.ts']
```

### Valid

```text
custom-rules:
  - id: no-sql-concat
    rule: Build SQL with parameters.
    file-patterns: ['src/**/*.ts']
```
