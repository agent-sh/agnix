---
id: cc-pl-025
title: "CC-PL-025: Plugin Hook Reaches Above the Plugin Root"
sidebar_label: "CC-PL-025"
description: "agnix rule CC-PL-025 checks for plugin hook reaches above the plugin root in claude plugins files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["CC-PL-025", "plugin hook reaches above the plugin root", "claude plugins", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-PL-025`
- **Severity**: `MEDIUM`
- **Category**: `Claude Plugins`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/plugins/loading
- https://code.claude.com/docs/en/plugins/troubleshooting
- https://code.claude.com/docs/en/plugins/host-marketplace
- https://github.com/anthropics/claude-code/releases/tag/v2.1.335

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{
  "hooks": {
    "PostToolUse": [
      { "matcher": "Edit", "hooks": [{ "type": "command", "command": "\"${CLAUDE_PLUGIN_ROOT}\"/../shared/format.sh" }] }
    ]
  }
}
```

### Valid

```json
{
  "hooks": {
    "PostToolUse": [
      { "matcher": "Edit", "hooks": [{ "type": "command", "command": "\"${CLAUDE_PLUGIN_ROOT}\"/scripts/format.sh" }] }
    ]
  }
}
```
