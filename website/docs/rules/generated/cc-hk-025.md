---
id: cc-hk-025
title: "CC-HK-025: Invalid Matcher Value - Claude Hooks"
sidebar_label: "CC-HK-025"
description: "agnix rule CC-HK-025 checks for invalid matcher value in claude hooks files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["CC-HK-025", "invalid matcher value", "claude hooks", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-HK-025`
- **Severity**: `MEDIUM`
- **Category**: `Claude Hooks`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/hooks
- https://code.claude.com/docs/en/hooks-guide
- https://github.com/anthropics/claude-code/blob/v2.1.337/mods/types/claude-code.d.ts

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `false`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{
  "hooks": {
    "Notification": [
      {
        "matcher": "unknown_notification",
        "hooks": [
          { "type": "command", "command": "echo agent finished", "timeout": 30 }
        ]
      }
    ]
  }
}
```

### Valid

```json
{
  "hooks": {
    "Notification": [
      {
        "matcher": "agent_completed",
        "hooks": [
          { "type": "command", "command": "echo agent finished", "timeout": 30 }
        ]
      }
    ]
  }
}
```
