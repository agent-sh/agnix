---
id: omp-cfg-003
title: "OMP-CFG-003: Invalid OMP Setting Value - Oh My Pi (OMP)"
sidebar_label: "OMP-CFG-003"
description: "agnix rule OMP-CFG-003 checks for invalid omp setting value in oh my pi (omp) files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OMP-CFG-003", "invalid omp setting value", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-CFG-003`
- **Severity**: `MEDIUM`
- **Category**: `Oh My Pi (OMP)`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2027-01-01`

## Applicability

- **Tool**: `omp`
- **Version Range**: `>=19.9.1`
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

```yaml
symbolPreset: nonsense
```

### Valid

```yaml
symbolPreset: ascii
```
