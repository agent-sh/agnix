---
id: agy-cfg-002
title: "AGY-CFG-002: Invalid Antigravity Setting - antigravity"
sidebar_label: "AGY-CFG-002"
description: "agnix rule AGY-CFG-002 checks for invalid antigravity setting in antigravity files. Severity: HIGH. See examples and fix guidance."
keywords: ["AGY-CFG-002", "invalid antigravity setting", "antigravity", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `AGY-CFG-002`
- **Severity**: `HIGH`
- **Category**: `antigravity`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-23`

## Applicability

- **Tool**: `antigravity`
- **Version Range**: `>=1.4.9`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://antigravity.google/docs/settings?tab=cli
- https://antigravity.google/schemas/v1/settings.json
- https://antigravity.google/docs/remote-control
- https://github.com/google-antigravity/antigravity-cli/releases/tag/1.5.23
- https://github.com/google-antigravity/antigravity-cli/releases/tag/1.6.0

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
