---
id: pi-mcp-006
title: "PI-MCP-006: Pi MCP Command With Embedded Arguments - pi"
sidebar_label: "PI-MCP-006"
description: "agnix rule PI-MCP-006 checks for pi mcp command with embedded arguments in pi files. Severity: HIGH. See examples and fix guidance."
keywords: ["PI-MCP-006", "pi mcp command with embedded arguments", "pi", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `PI-MCP-006`
- **Severity**: `HIGH`
- **Category**: `pi`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-06`

## Applicability

- **Tool**: `pi`
- **Version Range**: `>=1.4.0`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/mcp.md
- https://github.com/earendil-works/pi/blob/v1.8.0/packages/mcp/src/transports/stdio.ts
- https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/src/extensions/mcp/runtime.ts
- https://github.com/earendil-works/pi/releases/tag/v1.8.0

## Test Coverage Metadata

- Unit tests: `false`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{"mcpServers": {"tools": {"command": "npx -y example-mcp"}}}
```

### Valid

```json
{"mcpServers": {"tools": {"command": "npx", "args": ["-y", "example-mcp"]}}}
```
