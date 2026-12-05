---
id: grk-wf-001
title: "GRK-WF-001: Grok Workflow Front-Matter Comment Does Not Load"
sidebar_label: "GRK-WF-001"
description: "agnix rule GRK-WF-001 checks for grok workflow front-matter comment does not load in grok files. Severity: HIGH. See examples and fix guidance."
keywords: ["GRK-WF-001", "grok workflow front-matter comment does not load", "grok", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `GRK-WF-001`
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
import fs from 'node:fs';
/**
 * ---
 * name: survey
 * description: Survey a topic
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
```
