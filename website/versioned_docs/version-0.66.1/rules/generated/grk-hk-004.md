---
id: grk-hk-004
title: "GRK-HK-004: Ignored Grok Hook failClosed - grok"
sidebar_label: "GRK-HK-004"
description: "agnix rule GRK-HK-004 checks for ignored grok hook failclosed in grok files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["GRK-HK-004", "ignored grok hook failclosed", "grok", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `GRK-HK-004`
- **Severity**: `MEDIUM`
- **Category**: `grok`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `grok-code`
- **Version Range**: `>=1.0.71`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://docs.grok.com/build/features/hooks
- https://grok.com/product/build/changelog
- https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-hooks/src/event.rs

## Test Coverage Metadata

- Unit tests: `false`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
{"hooks":{"PostToolUse":[{"hooks":[{"type":"command","command":"bin/lint.sh","failClosed":true}]}]}}
```

### Valid

```json
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"bin/safety-check.sh","failClosed":true}]}]}}
```
