---
id: omp-pl-001
title: "OMP-PL-001: OMP Plugin Manifest Missing Name - omp"
sidebar_label: "OMP-PL-001"
description: "agnix rule OMP-PL-001 checks for omp plugin manifest missing name in omp files. Severity: HIGH. See examples and fix guidance."
keywords: ["OMP-PL-001", "omp plugin manifest missing name", "omp", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-PL-001`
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

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/marketplace.md
- https://github.com/can1357/oh-my-pi/blob/v19.9.1/docs/plugins.md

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
