---
id: grk-wf-003
title: "GRK-WF-003: Invalid Grok Workflow Name or Description - grok"
sidebar_label: "GRK-WF-003"
description: "agnix rule GRK-WF-003 checks for invalid grok workflow name or description in grok files. Severity: HIGH. See examples and fix guidance."
keywords: ["GRK-WF-003", "invalid grok workflow name or description", "grok", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `GRK-WF-003`
- **Severity**: `HIGH`
- **Category**: `grok`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `grok-code`
- **Version Range**: `>=2.0.5`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://docs.grok.com/build/features/workflows
- https://grok.com/product/build/changelog

## Test Coverage Metadata

- Unit tests: `false`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
/**
 * ---
 * name: Survey_Topic
 * ---
 */
export default async function survey() {}
(.grok/workflows/survey.js)
```

### Valid

```text
/**
 * ---
 * name: survey
 * description: Survey a topic
 * ---
 */
export default async function survey() {}
(.grok/workflows/survey.js)
```
