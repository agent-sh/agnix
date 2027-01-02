---
id: omp-mcp-001
title: "OMP-MCP-001: Invalid OMP MCP Configuration - Oh My Pi (OMP)"
sidebar_label: "OMP-MCP-001"
description: "agnix rule OMP-MCP-001 checks for invalid omp mcp configuration in oh my pi (omp) files. Severity: HIGH. See examples and fix guidance."
keywords: ["OMP-MCP-001", "invalid omp mcp configuration", "oh my pi (omp)", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OMP-MCP-001`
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

- https://github.com/can1357/oh-my-pi/blob/v19.9.1/packages/coding-agent/src/config/mcp-schema.json
- https://omp.sh/docs/mcp-config

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{
  "mcpServers": {
    "bad": {
      "type": "carrier-pigeon"
    }
  }
}
```

### Valid

```json
{
  "mcpServers": {
    "docs": {
      "type": "http",
      "url": "https://example.com/mcp"
    }
  }
}
```
