---
id: kr-rv-007
title: "KR-RV-007: REVIEW_RULES.yaml Below The Repository Root"
sidebar_label: "KR-RV-007"
description: "agnix rule KR-RV-007 checks for review_rules.yaml below the repository root in kiro reviewer files. Severity: LOW. See examples and fix guidance."
keywords: ["KR-RV-007", "review_rules.yaml below the repository root", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-007`
- **Severity**: `LOW`
- **Category**: `Kiro Reviewer`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-06`

## Applicability

- **Tool**: `kiro`
- **Version Range**: `>=3.8.1`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/kirodotdev/kiro-reviewer-action/blob/38343df463d6795ee92c5dd62e5be6299b925e33/README.md
- https://github.com/kirodotdev/kiro-reviewer-action/blob/38343df463d6795ee92c5dd62e5be6299b925e33/src/collect/git.ts
- https://kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli/

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `true`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
packages/api/REVIEW_RULES.yaml:
custom-rules:
  - id: api-input-validation
    rule: Every API handler validates its request body.
```

### Valid

```text
REVIEW_RULES.yaml (repository root):
custom-rules:
  - id: api-input-validation
    rule: Every API handler validates its request body.
    file-patterns: ['packages/api/**/*.ts']
```
