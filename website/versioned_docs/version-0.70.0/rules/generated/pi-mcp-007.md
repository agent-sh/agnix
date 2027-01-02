---
id: pi-mcp-007
title: "PI-MCP-007: Unknown Pi MCP Field - pi"
sidebar_label: "PI-MCP-007"
description: "agnix rule PI-MCP-007 checks for unknown pi mcp field in pi files. Severity: LOW. See examples and fix guidance."
keywords: ["PI-MCP-007", "unknown pi mcp field", "pi", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `PI-MCP-007`
- **Severity**: `LOW`
- **Category**: `pi`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `pi`
- **Version Range**: `>=1.4.0`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/schemas/mcp.schema.json
- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/mcp.md
- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/src/core/mcp-config-schema.ts

## Test Coverage Metadata

- Unit tests: `false`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{"mcpServers": {"tools": {"command": "server", "timeoutMs": 30000}}}
```

### Valid

```json
{"mcpServers": {"tools": {"command": "server", "timeout": 30}}}
```
