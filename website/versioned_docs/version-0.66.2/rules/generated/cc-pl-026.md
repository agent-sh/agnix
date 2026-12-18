---
id: cc-pl-026
title: "CC-PL-026: Missing Recommended Plugin Field - Claude Plugins"
sidebar_label: "CC-PL-026"
description: "agnix rule CC-PL-026 checks for missing recommended plugin field in claude plugins files. Severity: LOW. See examples and fix guidance."
keywords: ["CC-PL-026", "missing recommended plugin field", "claude plugins", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-PL-026`
- **Severity**: `LOW`
- **Category**: `Claude Plugins`
- **Normative Level**: `BEST_PRACTICE`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-09`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/plugins/manifest-reference

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{
  "name": "my-plugin"
}
```

### Valid

```json
{
  "name": "my-plugin",
  "description": "A useful plugin",
  "version": "1.0.0"
}
```
