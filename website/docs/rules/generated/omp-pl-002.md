---
id: omp-pl-002
title: "OMP-PL-002: Invalid OMP Marketplace Catalog - Oh My Pi (OMP)"
sidebar_label: "OMP-PL-002"
description: "agnix rule OMP-PL-002 checks for invalid omp marketplace catalog in oh my pi (omp) files. Severity: HIGH. See examples and fix guidance."
keywords: ["OMP-PL-002", "invalid omp marketplace catalog", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-PL-002`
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

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/marketplace.md
- https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/plugins.md

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{
  "owner": { "name": "Example" },
  "plugins": []
}
```

### Valid

```json
{
  "name": "example-marketplace",
  "owner": { "name": "Example" },
  "plugins": [
    { "name": "demo", "source": "./plugins/demo" }
  ]
}
```
