---
id: grk-wf-004
title: "GRK-WF-004: Repeated Grok Workflow Phase Title - grok"
sidebar_label: "GRK-WF-004"
description: "agnix rule GRK-WF-004 checks for repeated grok workflow phase title in grok files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["GRK-WF-004", "repeated grok workflow phase title", "grok", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `GRK-WF-004`
- **Severity**: `MEDIUM`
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

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
/**
 * ---
 * name: survey
 * description: Survey a topic
 * phase: Explore -- Read the code
 * phase: Explore -- Read the tests
 * ---
 */
export default async function survey() {}
```

### Valid

```text
/**
 * ---
 * name: survey
 * description: Survey a topic
 * phase: Explore -- Read the code
 * phase: Report -- Merge the notes
 * ---
 */
export default async function survey() {}
```
