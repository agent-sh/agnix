---
id: cc-pl-024
title: "CC-PL-024: Plugin Ships a Top-Level bin Folder"
sidebar_label: "CC-PL-024"
description: "agnix rule CC-PL-024 checks for plugin ships a top-level bin folder in claude plugins files. Severity: LOW. See examples and fix guidance."
keywords: ["CC-PL-024", "plugin ships a top-level bin folder", "claude plugins", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-PL-024`
- **Severity**: `LOW`
- **Category**: `Claude Plugins`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/plugins/manifest-reference
- https://code.claude.com/docs/en/plugins/components
- https://github.com/anthropics/claude-code/releases/tag/v2.1.336

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
my-plugin/
  .claude-plugin/plugin.json
  bin/lint
```

### Valid

```json
my-plugin/
  .claude-plugin/plugin.json
  scripts/lint.sh
```
