---
id: omp-kb-001
title: "OMP-KB-001: Unknown OMP Keybinding Action - Oh My Pi (OMP)"
sidebar_label: "OMP-KB-001"
description: "agnix rule OMP-KB-001 checks for unknown omp keybinding action in oh my pi (omp) files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OMP-KB-001", "unknown omp keybinding action", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-KB-001`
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

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/keybindings/app-keybindings.ts
- https://omp.sh/docs/keybindings

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```yaml
app.nope.action: ctrl+x
```

### Valid

```yaml
app.model.cycleForward: ctrl+p
```
