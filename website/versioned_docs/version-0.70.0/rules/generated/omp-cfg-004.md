---
id: omp-cfg-004
title: "OMP-CFG-004: Literal Credential in OMP Configuration"
sidebar_label: "OMP-CFG-004"
description: "agnix rule OMP-CFG-004 checks for literal credential in omp configuration in oh my pi (omp) files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OMP-CFG-004", "literal credential in omp configuration", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-CFG-004`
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
live:
  apiKey: sk-live-1234567890abcdef
```

### Valid

```yaml
live:
  apiKey: OPENAI_API_KEY
```
