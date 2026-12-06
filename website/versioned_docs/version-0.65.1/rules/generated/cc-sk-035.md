---
id: cc-sk-035
title: "CC-SK-035: Injection Example Runs at Skill Load"
sidebar_label: "CC-SK-035"
description: "agnix rule CC-SK-035 checks for injection example runs at skill load in claude skills files. Severity: HIGH. See examples and fix guidance."
keywords: ["CC-SK-035", "injection example runs at skill load", "claude skills", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CC-SK-035`
- **Severity**: `HIGH`
- **Category**: `Claude Skills`
- **Normative Level**: `SHOULD`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-06`

## Applicability

- **Tool**: `claude-code`
- **Version Range**: `unspecified`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://code.claude.com/docs/en/skills
- https://github.com/agent-sh/agnix/issues/1932

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

````markdown
---
name: status
description: Shows branch status. Use when asked for status.
---
Write the placeholder like this:

```markdown
Branch: !`git branch --show-current`
```
````

### Valid

````markdown
---
name: status
description: Shows branch status. Use when asked for status.
---
Branch: !`git branch --show-current`

See reference/injection-syntax.md for how the placeholder is written.
````
