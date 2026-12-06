---
id: cc-rv-004
title: "CC-RV-004: Too Many Repository Links in REVIEW.md"
sidebar_label: "CC-RV-004"
description: "agnix rule CC-RV-004 checks for too many repository links in review.md in claude code review files. Severity: MEDIUM. See examples and fix guidance."
keywords: ["CC-RV-004", "too many repository links in review.md", "claude code review", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-RV-004`
- **Severity**: `MEDIUM`
- **Category**: `Claude Code Review`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/code-review-customize

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```text
A REVIEW.md with 65 or more links such as [handler](src/handlers/a.ts)
```

### Valid

```text
See the [API guide](docs/api.md) and https://example.com/style for conventions.
```
