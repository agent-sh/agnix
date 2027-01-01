---
id: omp-mcp-002
title: "OMP-MCP-002: Literal Secret in OMP MCP Configuration - omp"
sidebar_label: "OMP-MCP-002"
description: "agnix rule OMP-MCP-002 checks for literal secret in omp mcp configuration in omp files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OMP-MCP-002", "literal secret in omp mcp configuration", "omp", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-MCP-002`
- **Severity**: `MEDIUM`
- **Category**: `omp`
- **Normative Level**: `BEST_PRACTICE`
- **Auto-Fix**: `No`
- **Verified On**: `2027-01-01`

## Applicability

- **Tool**: `omp`
- **Version Range**: `>=19.0.0`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/mcp-schema.json
- https://omp.sh/docs/mcp-config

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
