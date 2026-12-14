# 2026-12-14 release triage

Issue #2017. The installer manifest at
`https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests/linux_amd64.json`
reports 1.5.30. The installed `agy` is 1.5.30, and `agy changelog`
starts at that version.

## Settings schema

The published settings schema
(`https://antigravity.google/schemas/v1/settings.json`, SHA-256
`42542a4b84fd38bd21f90f68d2ba067c7c45c16912c4c9595d327849c09be568`)
is not the 2026-12-12 source. After dropping descriptions, titles,
examples and defaults, four properties are new and no existing
property constraint changed:

- `voice` and deprecated `live` both reference `$defs/voice`.
  `voiceMode` is `auto`, `live` or `dictation`. `volume` is an
  integer from 0 to 100. `playbackSpeed` is a number of at least 0.
  `additionalProperties` is false.
- `orchestrator` is an object of `planner` and `executor` strings.
  `additionalProperties` is false.
- `showThinking` is a boolean.

AGY-CFG-002 reports `voice` and legacy `live` violations from 1.5.30,
and when no pin is set. A pin below 1.5.30 ignores those two keys.
`showThinking` and `orchestrator` have been saved since 1.5.14, so
invalid values are reported from that release, not only from 1.5.30.
A pin below 1.5.14 ignores them. `live` keeps the published
`deprecated` marker.

The published plugin schema is unchanged
(`0eea5e483af6f03fa099f32b065d2924a323f1a616ed0323cfa0b7a74ff9543c`).

## Runtime notes, no new file fields

`agy changelog` for 1.5.30 also changes hook stdout defaults
(omitting `decision` now allows), tilde expansion in customization
JSON, and prefix allow-rule matching when a command sets a
hijacking environment variable. Agnix does not validate hook
stdout, path expansion or the runtime matcher. Those stay out of
the rules.
