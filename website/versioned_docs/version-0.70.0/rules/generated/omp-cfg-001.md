---
id: omp-cfg-001
title: "OMP-CFG-001: Invalid OMP Configuration YAML - omp"
sidebar_label: "OMP-CFG-001"
description: "agnix rule OMP-CFG-001 checks for invalid omp configuration yaml in omp files. Severity: HIGH. See examples and fix guidance."
keywords: ["OMP-CFG-001", "invalid omp configuration yaml", "omp", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-CFG-001`
- **Severity**: `HIGH`
- **Category**: `omp`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2027-01-01`

## Applicability

- **Tool**: `omp`
- **Version Range**: `>=19.0.0`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/modes/settings.ts
- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/settings-defs.ts
- https://omp.sh/docs/settings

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
