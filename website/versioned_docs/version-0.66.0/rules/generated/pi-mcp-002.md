---
id: pi-mcp-002
title: "PI-MCP-002: Invalid Pi MCP Server - pi"
sidebar_label: "PI-MCP-002"
description: "agnix rule PI-MCP-002 checks for invalid pi mcp server in pi files. Severity: HIGH. See examples and fix guidance."
keywords: ["PI-MCP-002", "invalid pi mcp server", "pi", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `PI-MCP-002`
- **Severity**: `HIGH`
- **Category**: `pi`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `pi`
- **Version Range**: `>=1.4.0`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/mcp.md
- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/src/core/mcp-servers.ts
- https://github.com/earendil-works/pi/blob/v1.8.0/packages/mcp/src/config.ts
- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/schemas/mcp.schema.json

## Test Coverage Metadata

- Unit tests: `false`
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
