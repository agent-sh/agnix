---
id: kr-rv-004
title: "KR-RV-004: Kiro Review Rules Limit Exceeded - Kiro Reviewer"
sidebar_label: "KR-RV-004"
description: "agnix rule KR-RV-004 checks for kiro review rules limit exceeded in kiro reviewer files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["KR-RV-004", "kiro review rules limit exceeded", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-004`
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
- E2E tests: `true`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
custom-rules:
  - id: service-owners
    rule: Changes to a service need a CODEOWNERS entry.
    file-patterns: ['a/**', 'b/**', 'c/**', 'd/**', 'e/**', 'f/**', 'g/**', 'h/**', 'i/**', 'j/**', 'k/**', 'l/**', 'm/**', 'n/**', 'o/**', 'p/**', 'q/**', 'r/**', 's/**', 't/**', 'u/**']
```

### Valid

```text
custom-rules:
  - id: no-sql-concat
    rule: Build SQL with parameters.
    file-patterns: ['src/**/*.ts']
```
