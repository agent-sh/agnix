---
id: omp-mdl-003
title: "OMP-MDL-003: Duplicate Model ID in OMP Provider"
sidebar_label: "OMP-MDL-003"
description: "agnix rule OMP-MDL-003 checks for duplicate model id in omp provider in oh my pi (omp) files. Severity: HIGH. See examples and fix guidance."
keywords: ["OMP-MDL-003", "duplicate model id in omp provider", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-MDL-003`
- **Severity**: `HIGH`
- **Category**: `Oh My Pi (OMP)`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2027-01-01`

## Applicability

- **Tool**: `omp`
- **Version Range**: `>=19.9.1`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/models-config-schema-bundle.ts
- https://omp.sh/docs/models

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```yaml
providers:
  acme:
    models:
      - id: claude-sonnet-4-5
      - id: claude-sonnet-4-5
```

### Valid

```yaml
providers:
  acme:
    models:
      - id: claude-sonnet-4-5
      - id: claude-haiku-4-5
```
