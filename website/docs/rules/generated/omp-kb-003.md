---
id: omp-kb-003
title: "OMP-KB-003: Malformed OMP Keybinding Chord - omp"
sidebar_label: "OMP-KB-003"
description: "agnix rule OMP-KB-003 checks for malformed omp keybinding chord in omp files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OMP-KB-003", "malformed omp keybinding chord", "omp", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-KB-003`
- **Severity**: `MEDIUM`
- **Category**: `omp`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2027-01-01`

## Applicability

- **Tool**: `omp`
- **Version Range**: `>=19.0.0`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/keybindings/app-keybindings.ts
- https://omp.sh/docs/keybindings

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
Configuration omitted required fields for this rule.
```

### Valid

```text
Configuration includes required fields and follows the rule.
```
