---
id: omp-cfg-002
title: "OMP-CFG-002: Unknown OMP Setting - Oh My Pi (OMP)"
sidebar_label: "OMP-CFG-002"
description: "agnix rule OMP-CFG-002 checks for unknown omp setting in oh my pi (omp) files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OMP-CFG-002", "unknown omp setting", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-CFG-002`
- **Severity**: `MEDIUM`
- **Category**: `Oh My Pi (OMP)`
- **Normative Level**: `SHOULD`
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
notASetting: 1
```

### Valid

```yaml
symbolPreset: ascii
```
