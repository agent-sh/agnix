---
id: kr-rv-002
title: "KR-RV-002: Invalid Kiro Review Rules YAML - Kiro Reviewer"
sidebar_label: "KR-RV-002"
description: "agnix rule KR-RV-002 checks for invalid kiro review rules yaml in kiro reviewer files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["KR-RV-002", "invalid kiro review rules yaml", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-002`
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
  - id: no-sql-concat
    rule: Build SQL with parameters.
    file-patterns: ['src/**/*.ts'
```

### Valid

```text
custom-rules:
  - id: no-sql-concat
    rule: Build SQL with parameters.
    file-patterns: ['src/**/*.ts']
```
