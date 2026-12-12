---
id: oc-cfg-004
title: "OC-CFG-004: Invalid Default Agent - OpenCode"
sidebar_label: "OC-CFG-004"
description: "agnix rule OC-CFG-004 checks for invalid default agent in opencode files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OC-CFG-004", "invalid default agent", "opencode", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OC-CFG-004`
- **Severity**: `MEDIUM`
- **Category**: `OpenCode`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-11-30`

## Applicability

- **Tool**: `opencode`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://opencode.ai/docs/config/
- https://opencode.ai/v2/docs/agents/
- https://github.com/anomalyco/opencode/blob/v2.4.3/packages/core/src/config/plugin/agent.ts
- https://github.com/anomalyco/opencode/blob/v1.19.6/packages/opencode/src/config/agent.ts

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{"default_agent": "ghost"}
```

### Valid

```json
{"default_agent": "plan"}
```
