---
id: grk-wf-002
title: "GRK-WF-002: Grok Workflow Front-Matter Key Refused - grok"
sidebar_label: "GRK-WF-002"
description: "agnix rule GRK-WF-002 checks for grok workflow front-matter key refused in grok files. Severity: HIGH. See examples and fix guidance."
keywords: ["GRK-WF-002", "grok workflow front-matter key refused", "grok", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `GRK-WF-002`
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
 * name: survey
 * description: Survey a topic
 * model: grok-build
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
 * when_to_use: When a topic needs two readers
 * phase: Explore -- Read the code
 * phase: Report -- Merge the notes
 * ---
 */
export default async function survey() {}
```
