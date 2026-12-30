---
id: oc-agm-004
title: "OC-AGM-004: Instruction File Over 512 KiB Skipped by OpenCode"
sidebar_label: "OC-AGM-004"
description: "agnix rule OC-AGM-004 checks for instruction file over 512 kib skipped by opencode in opencode files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OC-AGM-004", "instruction file over 512 kib skipped by opencode", "opencode", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OC-AGM-004`
- **Severity**: `MEDIUM`
- **Category**: `OpenCode`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `opencode`
- **Version Range**: `>=2.4.4`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/anomalyco/opencode/blob/v2.4.4/packages/core/src/session/instructions.ts
- https://github.com/anomalyco/opencode/blob/v2.4.4/packages/core/src/config/plugin/instruction.ts
- https://github.com/anomalyco/opencode/blob/v2.4.3/packages/core/src/config/plugin/instruction.ts

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `false`
- E2E tests: `true`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
AGENTS.md of 600 KiB in a project with .opencode/
```

### Valid

```json
AGENTS.md of 40 KiB, with long reference material in nested AGENTS.md files or separate instructions entries
```
