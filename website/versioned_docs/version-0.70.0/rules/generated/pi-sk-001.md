---
id: pi-sk-001
title: "PI-SK-001: Unrecognized Pi Tool Name - pi"
sidebar_label: "PI-SK-001"
description: "agnix rule PI-SK-001 checks for unrecognized pi tool name in pi files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["PI-SK-001", "unrecognized pi tool name", "pi", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `PI-SK-001`
- **Severity**: `MEDIUM`
- **Category**: `pi`
- **Normative Level**: `BEST_PRACTICE`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-31`

## Applicability

- **Tool**: `pi`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/earendil-works/pi/blob/v1.12.0/packages/coding-agent/src/core/tools/index.ts

## Test Coverage Metadata

- Unit tests: `false`
- Fixture tests: `true`
- E2E tests: `true`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
allowed-tools: Read Bash
```

### Valid

```text
allowed-tools: read bash
```
