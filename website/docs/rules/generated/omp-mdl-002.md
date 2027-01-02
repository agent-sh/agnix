---
id: omp-mdl-002
title: "OMP-MDL-002: Literal API Key in OMP Models - Oh My Pi (OMP)"
sidebar_label: "OMP-MDL-002"
description: "agnix rule OMP-MDL-002 checks for literal api key in omp models in oh my pi (omp) files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OMP-MDL-002", "literal api key in omp models", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-MDL-002`
- **Severity**: `MEDIUM`
- **Category**: `Oh My Pi (OMP)`
- **Normative Level**: `BEST_PRACTICE`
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
  anthropic:
    api: anthropic-messages
    apiKey: sk-ant-1234567890abcdef
```

### Valid

```yaml
providers:
  anthropic:
    api: anthropic-messages
    apiKey: ANTHROPIC_API_KEY
```
