---
name: invalid-agent-skill
description: Use when testing invalid agent validation
context: fork
agent: -invalid-agent
---

This skill has an invalid agent type.
Agent must be a built-in (Explore, Plan, general-purpose) or the name of a custom subagent.
-invalid-agent is rejected because a subagent name cannot start with a hyphen.
