---
id: cc-set-041
title: "CC-SET-041: allowedAdminConsoleOrgUUIDs Ignored Beside forceLoginOrgUUID"
sidebar_label: "CC-SET-041"
description: "agnix rule CC-SET-041 checks for allowedadminconsoleorguuids ignored beside forceloginorguuid in claude settings files. Severity: MEDIUM. See examples and fi..."
keywords: ["CC-SET-041", "allowedadminconsoleorguuids ignored beside forceloginorguuid", "claude settings", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-SET-041`
- **Severity**: `MEDIUM`
- **Category**: `Claude Settings`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/settings-reference

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
managed-settings.json:
{"forceLoginOrgUUID": "0189c4f2-7d3a-7b1e-9c5d-2f6a8b0e1d34", "allowedAdminConsoleOrgUUIDs": ["0189c4f2-7d3a-7b1e-9c5d-2f6a8b0e1d34"]}
```

### Valid

```text
managed-settings.json:
{"allowedAdminConsoleOrgUUIDs": ["0189c4f2-7d3a-7b1e-9c5d-2f6a8b0e1d34"]}
```
