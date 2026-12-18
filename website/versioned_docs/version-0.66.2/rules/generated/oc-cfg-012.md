---
id: oc-cfg-012
title: "OC-CFG-012: Invalid MCP OAuth Config - OpenCode"
sidebar_label: "OC-CFG-012"
description: "agnix rule OC-CFG-012 checks for invalid mcp oauth config in opencode files. Severity: HIGH. See examples and fix guidance."
keywords: ["OC-CFG-012", "invalid mcp oauth config", "opencode", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OC-CFG-012`
- **Severity**: `HIGH`
- **Category**: `OpenCode`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-11-30`

## Applicability

- **Tool**: `opencode`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://opencode.ai/docs/mcp-servers/
- https://opencode.ai/v2/docs/mcp-servers/
- https://opencode.ai/config.json
- https://github.com/anomalyco/opencode/blob/v2.4.3/packages/core/src/config/normalize.ts

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{"mcp": {"sentry": {"type": "remote", "url": "https://mcp.sentry.dev/mcp", "oauth": {"authorization_url": "https://auth.example"}}}}
```

### Valid

```json
{"mcp": {"sentry": {"type": "remote", "url": "https://mcp.sentry.dev/mcp", "oauth": {}}}}
```
