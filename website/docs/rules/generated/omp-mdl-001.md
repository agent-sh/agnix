---
id: omp-mdl-001
title: "OMP-MDL-001: Invalid OMP Models Definition - omp"
sidebar_label: "OMP-MDL-001"
description: "agnix rule OMP-MDL-001 checks for invalid omp models definition in omp files. Severity: HIGH. See examples and fix guidance."
keywords: ["OMP-MDL-001", "invalid omp models definition", "omp", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-MDL-001`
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

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/models-config-schema-bundle.ts
- https://omp.sh/docs/models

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
