---
id: oc-agm-003
title: "OC-AGM-003: CLAUDE.md Ignored by OpenCode 2 Before 2.3.1"
sidebar_label: "OC-AGM-003"
description: "agnix rule OC-AGM-003 checks for claude.md ignored by opencode 2 before 2.3.1 in opencode files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["OC-AGM-003", "claude.md ignored by opencode 2 before 2.3.1", "opencode", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `OC-AGM-003`
- **Severity**: `MEDIUM`
- **Category**: `OpenCode`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `opencode`
- **Version Range**: `>=2.0.0 <2.3.1`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://opencode.ai/v2/docs/instructions/
- https://opencode.ai/v2/docs/migrate-v1/
- https://opencode.ai/docs/rules/
- https://github.com/anomalyco/opencode/releases/tag/v2.3.1
- https://github.com/anomalyco/opencode/blob/v2.3.0/services/site/src/docs/content/instructions.mdx

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```json
CLAUDE.md only, in a project with .opencode/ and [tool_versions] opencode = "2.3.0"
```

### Valid

```json
AGENTS.md (CLAUDE.md may import it)
```
