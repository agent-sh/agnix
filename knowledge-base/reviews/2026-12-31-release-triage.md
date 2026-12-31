# Tool releases reviewed on 2026-12-31

The release watcher confirmed all three version changes.

- [Antigravity CLI 1.6.7](https://github.com/google-antigravity/antigravity-cli/blob/main/CHANGELOG.md#167) (#2104). The published [settings](https://antigravity.google/schemas/v1/settings.json) and [plugin](https://antigravity.google/schemas/v1/plugin.json) schemas match the SHA-256 values in the [previous review](2026-12-30-release-triage.md). The CLI now accepts a UTF-8 BOM in keybindings and local project JSON. The shared JSON reader already accepts it. Native hooks require named objects, so path-manifest arrays already fail AGY-HK-001.
- [Cursor 3.37.9](https://api2.cursor.sh/updates/api/update/darwin/cursor/0.0.1/stable) (#2105). The stable endpoint supplies a version marker. No patch-specific configuration change was identified.
- [Kimi Code 2.12.0](https://github.com/MoonshotAI/kimi-code/releases/tag/%40moonshot-ai%2Fkimi-code%402.12.0) (#2106). Prompt prediction now defaults on, Read handles images and videos in new sessions, and ACP requires the skill prefix for undo and compact. These affect Kimi runtime behavior and settings. Agnix has no Kimi-specific validator. Shared skill names remain valid.
