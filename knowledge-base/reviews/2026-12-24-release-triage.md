# Tool-release triage, 2026-12-24

Reviewed issue #2056. The version comes from the `1.6.4` tag of https://github.com/google-antigravity/antigravity-cli, whose `CHANGELOG.md` has the release notes. The watcher script was not run.

## Antigravity CLI 1.6.4 (#2056)

Baseline only. Sources fetched 2026-12-24 (SHA-256 of the file as served):

| Source | Hash | Compared with |
| --- | --- | --- |
| settings schema | `35c8bc18683aadbb227ddcc1678e5f1dcefd9e286982e8ca219074f8a4fe1eb3` | Same as `source_sha256` of the vendored copy |
| plugin schema | `0eea5e483af6f03fa099f32b065d2924a323f1a616ed0323cfa0b7a74ff9543c` | Same as `source_sha256` of the vendored copy |
| rules page | `be625cba264f6f86bcf14ea9fbc31dc33f8205b3a8ecbedf6db1f1169b0e0341` | Same as the spec baseline |
| discovery page | `8a17d3f985801e7b2659fcfd7117c7e32055f5e111443931abafd539ec34b3bf` | Same as the spec baseline |

Not added:

- `terminalTitle` and `showHeadlessSessions` are new in `settings.json`. The published schema does not list them. AGY-CFG-002 permits unknown settings, so neither is reported.
- `agy plugin validate` now checks a plugin's `auth.json` and `themes/*.json`. agnix does not read those files.
