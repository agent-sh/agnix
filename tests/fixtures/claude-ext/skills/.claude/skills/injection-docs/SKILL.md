---
name: injection-docs
description: Explains how a skill injects shell output. Use when writing a skill that needs live context.
---
Write the placeholder like this:

```markdown
Branch: !`git branch --show-current`
```

Inline it reads `` !`echo hi` ``, and the general form is !`command`.
