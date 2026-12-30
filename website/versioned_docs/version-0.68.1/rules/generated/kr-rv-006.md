---
id: kr-rv-006
title: "KR-RV-006: Kiro Review Confidence Threshold Out Of Range"
sidebar_label: "KR-RV-006"
description: "agnix rule KR-RV-006 checks for kiro review confidence threshold out of range in kiro reviewer files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["KR-RV-006", "kiro review confidence threshold out of range", "kiro reviewer", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `KR-RV-006`
- **Severity**: `MEDIUM`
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
default-rule:
  confidence-threshold: 0.8
```

### Valid

```text
default-rule:
  confidence-threshold: 7
```
