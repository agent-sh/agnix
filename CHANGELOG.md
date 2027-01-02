# Changelog

All notable changes to agnix will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.70.0] - 2027-01-02

### Added
- Oh My Pi (OMP) native configuration validation (tier B, v19.9.1): YAML settings, models and keybindings under `~/.omp/agent/` and `.omp/` (OMP-CFG-001-004, OMP-MDL-001-003, OMP-KB-001-003), MCP (OMP-MCP-001-002) and plugin/marketplace manifests (OMP-PL-001-002), bringing the catalog to 808 rules across 69 validators. OMP skills use the shared skill rules. Thanks to [@elazar](https://github.com/elazar) (#2120).

### Changed
- Update `CUR-016`, `CUR-031` and `CUR-037` for Cursor's updated `.cursor/environment.json` schema (`platform`, `virtualization`, `baseInstall`, Windows `shell` and macOS `xcode`), and refresh the Cursor 3.37.16 and D-tier spec-drift baselines (#2110, #2121).

### Fixed
- Validate agent and MCP config files such as `.mcp.json` even when listed in the user's global Git ignore (`core.excludesFile`), while counting `core.excludesFile` across personal Claude files (`CC-MEM-020`) with Git's repository `.gitignore` precedence. Thanks to [@elazar](https://github.com/elazar) for the reports (#2118, #2119).
- Submit Zed updates to the upstream registry and reuse the open agnix PR across releases.

## [0.69.0] - 2026-12-31

### Added
- Warn about unclosed code fences in skills and their Markdown references (AS-028), unfamiliar Pi tool names (PI-SK-001) and stale inline suppressions (XP-011).
- Report Claude Code grants with no matching mention in the skill body (CC-SK-036) and missing final newlines in Markdown (XP-010). Both are informational. The newline has a safe fix.

### Fixed
- Remove unused Read, Glob and Grep grants from both copies of the agnix skill.
- Update js-yaml and ws in the website and glob in the VS Code test tooling.
- Check nested scripts and references for missing mentions (AS-023). Skip Claude Code checks in unrecognized client directories such as `.omp/skills/`. Thanks to [@elazar](https://github.com/elazar) for all seven reports.

### Changed
- Update the Antigravity CLI 1.6.7, Cursor 3.37.9 and Kimi Code 2.12.0 release baselines. None required validator changes.

## [0.68.1] - 2026-12-30

### Fixed
- REF-002 reports broken links in Markdown files directly under a skill's `references/` directory, including Kiro skills. Thanks to [@elazar](https://github.com/elazar) for the report.
- Replace the vulnerable HTML minifier used by the documentation build and update minimatch in the website and VS Code extension. Building the website now requires Node.js 22.13 or newer.

### Changed
- Refresh tool-release baselines for Antigravity CLI 1.6.6, Claude Code v2.1.358,
  Cursor 3.37.7, Grok Code 2.0.31, Kimi Code 2.11.1, Kiro CLI 3.14.0, OpenCode 2
  v2.7.0 and Pi v1.12.0, plus the `antigravity-rules` spec-drift baseline hash
  after verifying all eight releases and `AGY-RL-001` through `AGY-RL-004` need
  no validator changes.

## [0.68.0] - 2026-12-27

This release repairs commands that damaged or replaced your files, runs that looked clean when they were not, and findings that pointed at the wrong place.

Read this before you upgrade:

- `agnix init` keeps an existing config and exits 1. Use `agnix init --force`
  to replace it.
- npm `lint()` rejects when agnix printed no report. Catch the rejection where
  a path can be missing.
- `*` in `[files].exclude` stays within one directory. `*.md` hid every
  Markdown file in the project. Write `**/*.md` if that is what you want.
- Files passed by name follow top-level `exclude`, and an invalid `exclude`
  pattern stops such a run. This is how pre-commit calls agnix.
- `--fix` goes on past a symlink or a file it cannot write. A skipped symlink
  does not make the run fail. A file that could not be written does.
- `agnix-lsp` exits with 1 when its connection ends without a `shutdown`
  request.
- `agnix-mcp` reads the project's `.agnix.toml`, so its results can change. It
  answers `"arguments": null` and an unknown `tools/list` cursor with an error.
- A CLAUDE.md import that exists only when read from the project root is an
  error now (CC-MEM-001). Claude Code does not load it.

### Added
- `agnix-lsp` fixes a whole file with one edit. `source.agnix.fixAllSafe` holds
  the fixes of `agnix --fix-safe`, `source.agnix.fixAllUnsafe` those of
  `agnix --fix-unsafe`. `source.fixAll.agnix`, for use on save, holds only the
  safe fixes that delete nothing you wrote. Each edit names the version of
  the document it is for. The VS Code extension and the Neovim plugin check it,
  also for fix on save in VS Code, so an old edit never lands in newer text. An
  editor that does not support versioned edits does not get these actions.
- `agnix_core::select_fixes_for_content` and `select_text_keeping_fixes` return
  the fixes to apply to a text, and `Fix::keeps_text` says whether a fix deletes
  anything.
- `agnix_core::apply_fixes_with_report` returns every file that was fixed and
  every file that was left alone, with the reason.

### Changed
- Dependencies: jsonschema 0.67.0, rmcp 3.17.0, tokio 1.55.0, tracing 0.1.45,
  granit-parser 3.1.1.
- Action pins: taiki-e/install-action 2.91.6, action-gh-release 3.1.0,
  upload-pages-artifact 5.0.1.
- `agnix-mcp` follows the MCP schema more strictly, through rmcp 3.17.0. A
  `tools/call` with `"arguments": null` and a `tools/list` with a cursor the
  server did not issue now return error -32602. Leave out `arguments` for a
  tool that takes none.
- npm: `lint()` rejects when agnix printed no report, for example on a missing
  path, a broken config or a rejected `target`. It returned an empty report,
  which read as a clean lint. Migration: catch the rejection where a path can
  be missing. The error has the message of agnix, and its exit code in
  `exitCode`. Findings still resolve, as before.
- Text output says how many files were checked, also in watch mode. When there
  were none, it says "No files were checked" and not "No issues found". The
  exit code stays 0.
- The text summary says how many issues `--fix` fixes and how many more
  `--fix-unsafe` does. Before, it counted every fix as automatic, and `--fix`
  could answer "No fixes to apply". JSON and SARIF output do not change.

### Fixed
- `[files].exclude` hid more files than documented. In a directory run `*` also
  crossed directories, so `*.md` hid every Markdown file in the project and the
  run passed. It now stays within one directory, as when a file is passed by
  name. Skill and REVIEW.md checks that list files read it the same way.
  Top-level `exclude` still crosses directories, and the docs now say so.
- An exclude such as `**/_*` hid every folder. agnix now skips a folder only
  when the pattern matches the folder or everything in it.
- The name of the folder a project is cloned into no longer changes what is
  checked. A repository in a folder named `docs`, `examples` or `wiki` had its
  Markdown skipped, `agents` made every Markdown file an agent, and `.github`
  hid the files in its root. These names now count below the project root,
  which `.git` or `.agnix.toml` marks.
- Inline markers work for rules that look at the whole project: XP-004,
  XP-005, XP-006, AGM-008, AGM-009, AS-025, CDX-AG-010 and VER-001. A comment
  such as `<!-- agnix-disable XP-004 -->` was ignored there. When a rule
  compares two files, a marker in either one is enough.
- CC-MEM-001 accepts a CLAUDE.md import that leaves the project by `..` or
  through a symlink, such as `@../shared/team.md`, when the file exists.
  Claude Code loads it after a one-time approval. The same holds, also for
  absolute paths, in a `.claude/rules/` file that a CLAUDE.md imports.
  CC-MEM-001 and REF-001 only check that a file outside the project exists.
  REF-001 could read one before, on its second try from the project root.
- CC-MEM-001 reports a CLAUDE.md import that exists only when read from the
  project root. Claude Code resolves the path from the folder of the importing
  file and loads nothing, so `@docs/a.md` in `docs/sub/CLAUDE.md` was a missed
  error. REF-001 does the same for a `.claude/rules/` file that a CLAUDE.md
  imports.
- REF-002 reads a link with a leading `/` from the repository root, as GitHub
  does, and skips links with any URL scheme (`vscode:`, `slack://`). Both were
  reported as broken.
- A line that starts with inline code in three backticks (```` ```make test```
  runs the tests ````) no longer opens a code fence. Checks that skip code read
  the text below it as code and the next code block as text, up to the next
  fence. This covers imports, links, XML tags, the prompt rules, XP-002,
  XP-SK-004, CDX-AG-005, COP-038, CUR-029, CUR-036 and WS-008.
- An `@` after a quote, a bracket or other punctuation (`"@babel/plugin.js"`,
  `(@docs/a.md)`, `\@docs/a.md`) is no longer read as an import. Claude Code
  does not load it, and CC-MEM-001 reported a missing file.
- An import path may hold letters outside ASCII. `@docs/über.md` was read as
  `docs/`, so a missing file was not reported.
- A label with a colon and no file extension (`@claude:review`) is no longer
  reported as a missing import.
- `agnix-mcp` follows the project's `.agnix.toml`, as the CLI and the editors
  do. `validate_file` and `validate_project` used the defaults and reported
  rules and tools the project had turned off. The config is read on every
  call. `tools` and `target` override it only when given, and a config that
  does not load is an error with its line. `extend` may name a file outside
  the server's working directory; an error never quotes that file. A config
  above the working directory is not applied, and `note` in the result names
  it.
- The `validate_file` tool of `agnix-mcp` says when it did not validate a file:
  `files_checked` is 0 and `skipped` holds the reason. It answered
  `files_checked: 1, errors: 0` for a `notes.txt` or a file under
  `[files] exclude`, which read as clean. Files under top-level `exclude` are
  skipped too, as in the CLI.
- `agnix-lsp` ends on the `exit` notification. It kept running while the editor
  held the pipe open, so `:AgnixStop` and a restart in Neovim left a server
  behind, and one more message after `exit` or an editor crash during
  validation left it running for good. The exit code is 0 after a `shutdown`
  request and 1 otherwise.
- `agnix-lsp` drops a setting that the editor no longer sends. A rule you
  removed from `agnix.rules.disabledRules` stayed off until a restart; the
  value from `.agnix.toml` or the default now returns at once. `null` clears a
  version pin, a spec pin and the locale, as it already did for Pi,
  Antigravity and Grok Code.
- `agnix-lsp` applies a changed `.agnix.toml` without a restart, also one that
  you create or delete. It asks the editor to report changes of the file, and
  the Neovim plugin reports a save itself where Neovim does not watch files. A
  file that does not load leaves the last configuration in use, with a message.
- `agnix-lsp` applies new settings to project-level findings (XP-004, VER-001
  and others) also while no agent file is open. A finding you disabled stayed
  listed when VS Code sent its settings right after start.
- `agnix-lsp` shows project-level findings together with the findings of an
  open file also when the editor spells the path in another way: a folder such
  as `my(app)`, `@scope` or `[slug]` in VS Code, or a folder opened through a
  symbolic link. The two kinds replaced each other, or the project-level ones
  were listed under a second path.
- Closing a file keeps its project-level findings in the list. They were gone
  until the next project run. When the file was deleted or renamed, its findings
  go at once.
- `agnix-lsp` takes the last of several changes in one notification as the
  text of the document. It took the first.
- Findings of the MCP rules and CLN-014, and unknown frontmatter keys in
  Copilot, Cursor, Claude Code rule and output style files, start at their own
  column. They were one column early: an editor marked the character before
  the key, and the CLI printed column 0 for a key at the start of a line.
- Every rule counts columns in characters. Many rules counted bytes, so on a
  line with Hebrew, accents or an emoji before the finding the column was too
  high in the text, JSON, GitHub and SARIF output. Columns on plain ASCII
  lines are unchanged. A byte order mark at the start of a file does not
  count.
- SARIF output names its column unit (`columnKind: "unicodeCodePoints"`), as
  the format requires for a run with findings.
- `agnix-lsp` converts columns to the UTF-16 units of the protocol, so a
  finding after an emoji is underlined where it is.
- VS Code: "Ignore Rule in Project" adds the rule to the `[rules]` table
  whatever else `.agnix.toml` holds. A list over several lines, a comment
  after its last entry or `disabled_rules=[` without spaces ended in a file
  that no longer loads, and a list in an `[[overrides]]` table or in a comment
  was taken for the project's list. A file the command cannot edit is left as
  it is, with a message that says why.
- VS Code: "Ignore Rule in Project" and "Show Rule Documentation" ask which
  rule of the open file you mean when you run them from the command palette.
  The first wrote `disabled_rules = ["undefined"]`, the second failed.
- Neovim: `:AgnixIgnoreRule` adds the rule to the `[rules]` table. It wrote
  the rule at the end of the file, which put it in another table when one
  followed `[rules]`, joined it to a last line without a line end, and took a
  rule disabled in an `[[overrides]]` table for one the project disables.
- VS Code: a path in `agnix.lspPath` wins over the downloaded server. The
  extension used its own download whenever it had one, or when the version of
  your server differed. It now runs your server and tells you when the
  versions differ or the path is not a program.
- VS Code: "Validate Current File" validates the file. It announced a
  validation and sent the server nothing.
- `agnix-lsp` offers a quick fix only for the text it was computed for. A fix
  requested right after an edit could remove words from another line.
- VS Code: "Fix All Issues in File", "Fix All Safe Issues" and "Preview Fixes"
  apply fixes. They always said that none were available. Fix All does what
  `agnix --fix-unsafe` does and Fix All Safe what `agnix --fix-safe` does, in
  one step that one undo takes back. When you type before the answer arrives,
  nothing is applied, and a message says so.
- VS Code: `null` in the workspace settings clears a version pin, a spec pin or
  the locale of the user settings. The user's value was sent to the server.
- Neovim: `:AgnixFixAll` and `:AgnixFixSafe` fix the whole buffer. They applied
  nothing: the server refused the request, or Neovim 0.13 the call. They and
  `:AgnixValidateFile` use the server of the current buffer, also when several
  projects are open.
- The fix for an unclosed tag (XML-001) keeps the line end at the end of the
  file.
- VS Code: `Ctrl+Shift+P` (`Cmd+Shift+P`) opens the Command Palette again when
  an editor has the focus. Preview Fixes used it as the first key of its own
  shortcut, which is `Ctrl+K Ctrl+Shift+F` (`Cmd+K Cmd+Shift+F`) now.
- JetBrains: turning "Enable agnix validation" off stops the server and
  removes the findings from the open editors. The server kept running.
- JetBrains: the plugin starts an `agnix-lsp` in `~/.cargo/bin`,
  `/opt/homebrew/bin` and other common folders. It found the server, downloaded
  nothing, and then reported "binary not found".
- JetBrains: "Trace level" shows the LSP messages in the console of LSP4IJ.
  Nothing read the setting before.
- JetBrains: "Restart Language Server" starts the server again. It stopped the
  server and left it off until the next start of the IDE.
- JetBrains: a server at the configured path is no longer reported as "not
  found" when a project opens with auto-download off.
- Neovim: the project root is the nearest directory with a marker, as the
  README says. A `CLAUDE.md`, `AGENTS.md` or `.agnix.toml` anywhere above the
  repository won over the repository's own `.git`, so the server read the
  wrong configuration and worked on every project under that directory.
- CC-PL-015 no longer warns when a plugin manifest names a path inside the
  default folder (`"commands": ["./commands/deploy.md"]`,
  `"outputStyles": "./output-styles/"`), and its advice names a path that
  loads (`./output-styles`, not `./outputStyles`).
- CDX-CFG-010 no longer reports words that end in `sk-`, such as
  `prompts/task-instructions.md` or a `/srv/disk-usage-dashboard` path, and
  finds a key inside an array (`args = ["--api-key", "sk-..."]`).
- MCP-018 and MCP-028 report a literal secret that holds a `$` or `%`
  (`pa$sword9912`). They took `$sword9912` for a variable and skipped it.
- npm: the `agnix` command, `run()` and `runSync()` report 128 plus the signal
  number when the binary is killed, for example 137 when it runs out of memory.
  They reported 0, so a CI job passed.
- npm: `lint()` honours its documented `format` option, so `sarif` returns a
  SARIF report. It always returned the JSON one.
- npm: the installer's list of supported platforms names linux-arm64.
- GitHub Action: a finding without a file, such as VER-001, keeps its message.
  The annotation showed the line number as the file and no text.
- GitHub Action: annotations show colons and commas in a message as they are,
  not as `%3A` and `%2C`.
- GitHub Action: a run that ends without a report shows the reason, for example
  a broken config or a missing path. The log showed 0 errors and 0 warnings and
  no message. Such a run no longer sets the `sarif-file` output to an empty
  file.
- GitHub Action: `build-from-source` works in any repository, and with
  `CARGO_TARGET_DIR` set. It built the crate of the working directory, so it
  worked only in the agnix repository.
- GitHub Action: runs on Linux arm64, with the binary the release already
  ships. On Intel macOS, for which there is no binary, the error says to build
  from source instead of ending in a 404.
- GitHub Action: a line break in the `path` input no longer puts a workflow
  command of its own in the log, which mattered for a workflow that passes
  changed file names as the path.
- `agnix init` no longer replaces an existing config. It leaves the file as it
  is, says so and exits 1. `agnix init --force` replaces it.
- `agnix tools detect --write` updates a version in place, so comments stay
  where they were. Pins written as an inline table or as dotted keys are
  updated too; before, a second `[tool_versions]` table was added and the
  config no longer loaded. A config that does not load is not touched.
- `--fix` no longer stops at a symlink such as `CLAUDE.md -> AGENTS.md`, or at
  a file it cannot write, with some files already changed and none reported.
  It fixes the other files and lists what was fixed, skipped (symlinks) and
  failed. `--dry-run` lists the same files. A file that could not be written
  makes the exit code 1. The `apply_fixes*` functions still return the error,
  after the other files are fixed.
- Watch mode prints why a run failed, for example a config that does not parse.
  Before, it cleared the screen and showed nothing.
- Watch mode runs again when any file that agnix validates is saved. It missed
  `.claude/commands/`, `.claude/rules/`, `.cursor/mcp.json`, `hooks/hooks.json`,
  `opencode.json`, plain Markdown files and others.
- Watch mode prints config warnings, such as an unknown rule ID, like a normal
  run does.
- AS-016, CC-AG-007, CC-MEM-011 and CC-OS-006 no longer report a file whose
  one-line value is invalid YAML that Claude Code reads anyway, such as
  `description: Use when: asked`, `argument-hint: [file] [format]` or
  `paths: **/*.ts`. The other checks now run on these files. AS-016 gives a
  warning for such a skill, because other clients reject it. Forms that Claude
  Code drops (list items, nested values, wrapped lines) stay errors.
- Balanced tags named like a type (`<Context>...</Context>`, `<list>`) or next
  to a slash (`<path>/etc/hosts</path>`) are no longer reported as XML-003.
  With `--fix-unsafe` the closing tag was deleted or renamed.
- Config warnings, such as an unknown name in `tools`, show with every
  `--format`. JSON, SARIF and GitHub output left them out, so a misspelled tool
  switched its rules off without a word. The JSON report has them in
  `config_warnings`, a field it leaves out when there are none. SARIF and
  GitHub output print them on stderr, as text output does. The GitHub Action
  shows them as a warning annotation.
- Files passed by name now follow top-level `exclude` too, and a pattern that
  names a folder covers the files in it. `agnix --fix vendor/a.mdc`, the form
  pre-commit uses, edited files that `exclude = ["vendor/**"]` covers. The
  default excludes (`node_modules`, `.git`, `target`) apply as well. A run that
  names only excluded files prints "No files were checked". An invalid top-level
  `exclude` pattern stops a run on named files with an error, as it already did
  for a directory.
- Config patterns are relative to the folder that holds `.agnix.toml`, also for
  files in a nested repository or a submodule that has no config of its own.
  `agnix --fix vendor/lib/a.mdc` edited files that the outer config excludes.
  When files from several packages are named, each one follows the exclude lists
  of its own config, in any order, and a config that does not load stops the
  run. The exclude patterns of a config given with `--config` count from its own
  folder and from the project agnix runs in.
- `agnix CLAUDE.md` in a subfolder reads `[files]` and `[[overrides]]` patterns
  from the project root, as a run from the root does. Folder names count from
  there too: `agnix page.md` in a project's `docs/` skips the file, as a run on
  the project does. Where no `.git` or `.agnix.toml` marks a project, they count
  in the path as it was typed.
- SARIF and GitHub output name every file from the root of the repository agnix
  runs in, also for a file in a submodule or behind a link. Text and JSON output
  still name files as they were typed. A path inside a message can be absolute,
  as in a run on a directory.
- SARIF fix regions are right for files with CRLF line endings. They pointed at
  the wrong lines, so a tool that applied the fix would damage the file.

### Known limits
- MCP-019 prints the whole command it reports, and text output shows the source
  line of every finding. Do not share that output when the line holds a token.
- The top-level `severity` setting in `.agnix.toml` and `agnix.severity` in
  VS Code have no effect. The `[rules.severity]` table works.

## [0.67.1] - 2026-12-25

This release widens CC-SET-037, which reports Claude Code sandbox settings that let commands run outside the sandbox.

### Fixed
- CC-SET-037 covers more ways to write a broad sandbox setting. An
  `excludedCommands` entry is reported when its wildcard can be the code that
  runs: `bash -c *`, `python3 scripts/*`, `uv run *`, `docker run *`,
  `npx tsx *`, `./scripts/*`, also with the `:*` suffix, with the program's
  path or version (`/bin/bash *`, `python3.12 *`), and behind `env` or
  `timeout`. A fixed script with free arguments (`python3 tools/release.py *`)
  and a tool's bare name that runs nothing (`docker`) are not. An `allowWrite`
  entry is reported for `~/.ssh`, `~/.gitconfig`, `~/.npmrc`, login items and
  coding agents' directories, for a path inside a listed target, and for one
  that contains or covers a target (`~/.config`, `/home`, `~/.z*`). Thanks to
  [@StarPlatinu](https://github.com/StarPlatinu) for the report.

## [0.67.0] - 2026-12-24

This release adds CC-MEM-022, which reports Claude Code instruction files over the per-file character limit, and updates validation for Claude Code, Codex CLI, Kiro CLI, Pi and Antigravity CLI. The catalog now has 789 rules.

### Added
- CC-MEM-022 reports a CLAUDE.md, `.claude/rules/` file or `@path` import over
  Claude Code's per-file character limit, which a file with few long lines
  passed unnoticed: a warning over 150,000 characters (1M context window), an
  info over 40,000 (200K window). Nested imports are followed for four hops.
  Pins before 2.1.309 are not checked.

### Security
- The website lockfile moves parse5 7.3.0 to 8.1.1 (GHSA-wp8c-jm64-5g84),
  postcss-selector-parser 7.1.7 to 7.2.1 and domutils 2.8.0 and 3.2.2 to
  4.1.2. No fixed domutils 2.x or 3.x exists, so a one-line patch restores
  the node checks that css-select and cheerio-select still import from it.
  hast-util-raw moves 9.1.0 to 9.2.2, the release that supports parse5 8.
  The VS Code extension lockfile moves parse5 8.0.1 to 8.1.1.

### Changed
- Dependencies: tracing-subscriber 0.3.24, tokio 1.54.2, jsonschema 0.66.1
  (ahash 0.8.17, fancy-regex 0.21.0), similar 3.3.0, granit-parser 3.1.0.
- Action pins: codeql-action 4.39.7, taiki-e/install-action 2.91.2,
  claude-code-action 1.0.298, action-gh-release 3.0.6.
- Review Cursor 3.36.4, OpenCode 2 v2.6.7, Kimi Code 2.11.0, Cline
  v4.1.30 and Gemini CLI v0.74.1; no new validation constraints.
  Kimi-specific validation remains pending.
- Review Antigravity CLI 1.6.4; no new validation constraints. Its two new
  settings are not in the published schema yet and are not reported.
- Refresh 17 spec hashes: six Claude Code pages, seven MCP pages,
  pi-models and three Antigravity sources. The MCP change is page
  metadata only. Details are in
  `knowledge-base/reviews/2026-12-23-release-triage.md`.
- The CC-MEM-014 and CC-MEM-015 rule texts quote the current Claude Code
  memory page. Two sentences they quoted are no longer on it, and the
  CC-MEM-014 messages for rule files and imports no longer repeat one of
  them. CC-MEM-015 cites the changelog entry about the combined count.

### Fixed
- CC-MEM-014 and CC-MEM-015 count text that follows the `-->` of a multi-line
  HTML comment on the same line; Claude Code strips only the comment.
  They also count the text after an HTML comment that is never closed.
- CC-MEM-014 checks an imported file under `.claude/rules/` that is not a
  Markdown rule file; it was skipped as a file checked on its own.
  An import path with `..` that passes through `.claude/rules/` is resolved
  first, so its target is no longer taken for a rule file.
- AGY-CFG-002 accepts custom color scheme names from Antigravity CLI
  1.6.0. It checks `sharedServer` and `agentViewOnStart` from 1.6.0. An
  older pin keeps the built-in names. A pin of exactly `1.6.0` now counts
  as 1.6.0.
- PI-MDL-001 checks Pi 1.11.0 image and classifier models by their `type`,
  the two new override maps and two new `compat` fields. PI-MDL-002
  counts the override maps as a provider change. PI-CFG-002 checks
  `markdown.showLinkUrls`. Older pins ignore all of these.
- Codex 0.180: recognize `mcp_direct_call_mixed_output`,
  `rollout_image_blobs` and the `workload_grants` requirement. Report
  `incremental_tools_legacy_gcp`, which that schema removes.
- CC-AG-009, CC-AG-010, CC-SK-008 and CC-SET-035 know six more Claude Code
  tools: `CodeHost`, `ListConnectors`, `McpEvents`, `ReadNotifications`,
  `SearchMcpRegistry` and `SuggestConnectors`.
- KR-SET-005 knows 22 more Kiro CLI settings from 3.9.0 to 3.13.0,
  including the kmux, Appearance, MCP App and Approve for me keys.
  KR-SET-008, KR-SET-009 and KR-SET-011 check their types, documented
  values and scope.
- KR-SET-009 and KR-SET-011 check `chat.mouseCapture`: the values are `on`
  and `off`, and the key is global only.
- KR-HK-017 and KR-HK-006 accept the `session_type` matcher that Kiro CLI
  3.12.0 adds to `SessionStart` and `SessionEnd` hooks, and report a
  session type Kiro does not know.
- CC-SET-034 reports `allowMobileSimulatorToolsOutsideSandbox` outside
  managed settings and `showNotificationPreviews` in any settings file.
- The GitHub Action download extracts a Windows zip with Windows `tar.exe`
  when `unzip` is not installed. Git Bash `tar` is GNU tar and rejects zip.

## [0.66.2] - 2026-12-18

This patch fixes Neovim client deprecation warnings and updates validation for Claude Code, Codex CLI, OpenCode and Antigravity CLI. The catalog remains at 788 rules.

### Security
- The website lockfile moves nested `semver` 6.3.1 to 6.3.2 and 7.7.4 to 7.8.6. The VS Code extension lockfile moves `semver` 7.8.5 to 7.8.6. Both are past GHSA-rfgr-cjwv-66j6.

### Fixed
- Neovim uses `client:notify` for initialization and `:AgnixValidateFile`
  and `client:stop` for shutdown on 0.11 and newer. Neovim 0.9 and
  0.10 keep their original calling convention (#2019).
- Claude Code 2.1.352 accepts MCP parameter rules in `deny` and `ask`.
  CC-SET-035 still flags them in `allow` and on older pins. CC-SET-034
  reports `pluginRedirects` outside managed settings (#2022).
- Codex 0.176 through 0.179: recognize 17 feature flags, two TUI keys,
  `allowed_model_providers`, `workspace_announcements` and the `disabled`
  MCP OAuth store at their introduction versions. Reject `ephemeral` for
  MCP OAuth and check `includeWorkspaceRoots` on hook handlers (#2029).
- OC-004 accepts an `identities` object from OpenCode 2.5.1 (#2031).
- AGY-CFG-002 checks Antigravity settings that the published schema
  now constrains. `voice` and the legacy `live` alias are checked
  from 1.5.30. `showThinking` and `orchestrator` are checked from
  1.5.14, when the CLI started saving them. A pin below the floor
  ignores that key.
- CC-SET-034 reports `sandbox.allowNewRepositories` when a project or
  local Claude Code settings file sets it. The settings reference
  lists it as user or managed from v2.1.346. A managed file does not
  report it.
- CC-SET-034 reports `inferenceIdpOidc` and
  `allowNestedModelAccessUnderForceLogin` outside managed settings.
  The settings index lists both as managed. A managed settings file
  does not report them. The scope table is not version-gated.

### Changed
- Reviewed Antigravity CLI 1.6.0 and Cursor 3.35.11. The published
  Antigravity settings and plugin schemas match the prior review.
- Review Cursor 3.35.4, Kiro CLI 3.10.3, GitHub Copilot 1.151.0,
  Antigravity CLI 1.5.32 and Kimi Code 2.10.1; no new validation
  constraints. The Kiro inventory names nested steering files. Kimi-specific validation remains pending.
- Reviewed Claude Code v2.1.347 and v2.1.348 beyond the settings keys
  above. Hook `attachments` input, Pi main schema fields that are not
  in the v1.10.0 tag, and Antigravity `admin_settings.json` controls
  were not added. Refreshed the pi-models, pi-settings,
  antigravity-discovery, antigravity-rules and antigravity-settings
  spec hashes. Details are in
  `knowledge-base/reviews/2026-12-16-release-triage.md`.
- Review Cursor 3.34.14; no new validation constraints.
- Review Pi v1.10.0; no new validation constraints. Tagged settings,
  models, keybindings, MCP and theme schemas match the vendored
  sources.
- Reviewed Claude Code v2.1.346 beyond the settings key above, and
  refreshed the best-practices, hooks and memory spec hashes after
  review. Details are in
  `knowledge-base/reviews/2026-12-13-release-triage.md`.

## [0.66.1] - 2026-12-12

Codex CLI 0.175.0 settings now pass validation when the version pin allows them. Claude Code diagnostics flag settings placed in files the CLI ignores. Pi and Antigravity checks now cover their latest settings, with older version pins respected. The catalog remains at 788 rules.

### Security
- The website build now uses `css-what` 8.1.0 to address GHSA-4x64-245j-54h4,
  GHSA-2xp8-p559-r942 and GHSA-9j36-46c5-8qff. Building the site requires
  Node.js 20.19 or later in the 20.x line, or Node.js 22.12 or newer,
  so CommonJS dependencies can load the ESM package.

### Fixed
- CDX-CFG-006 and CDX-CFG-011 accept Codex rust-v0.175.0's
  `features.pets`, `features.pets_creation`,
  `features.mcp_refresh_reason_telemetry` and
  `tui.max_conversation_width`. A pin below 0.175.0 still reports them.
- CDX-REQ-001 accepts `allow_local` in `requirements.toml` from
  rust-v0.175.0. An older pin still reports it.
- CC-SET-034 reports `customHeadersHelper` and
  `sandbox.credentials.preset` when a project or local Claude Code
  settings file sets them. Both are user or managed settings in
  v2.1.341. It also reports `permissions.webFetchAllowRulesSkipAsk` and
  `sandbox.allowManagedExcludedCommandsOnly` outside managed settings
  (v2.1.345).
- PI-CFG-002 checks that `radiusIntroShown` is boolean from Pi v1.9.1.
- AGY-CFG-002 checks light and dark color choices from Antigravity CLI
  1.5.23 and distinct `usageIndicators` choices from 1.5.28.

### Changed
- Reviewed OpenCode 2 v2.5.0, Kiro CLI 3.10.1 and 3.10.2, Antigravity
  CLI through 1.5.29, Cursor 3.34.8, GitHub Copilot 1.150.0 and Kimi
  Code 2.10.0. Kimi-specific validation remains pending. Details are
  in `knowledge-base/reviews/2026-12-11-release-triage.md`.

## [0.66.0] - 2026-12-09

One new rule brings the catalog to 788: CC-PL-026 reports a Claude Code plugin manifest without the recommended `description` or `version` field at a low level, apart from CC-PL-004's error for a missing `name`, so those warnings can be turned off without hiding a missing name. The rest are fixes. AGENTS.md and GEMINI.md rules read a file saved with a UTF-8 BOM, skill rules report a frontmatter key on its top-level line, and a plugin shared by Claude Code and Cursor accepts Cursor's `readonly` and `is_background` agent fields. OpenCode 2.4.6 and Kiro CLI 3.10.0 settings are recognized, and the release baselines of eight tools were reviewed and advanced (details in `knowledge-base/reviews/2026-12-09-release-triage.md`).

### Fixed
- AGM-001, AGM-002 and AGM-004 for `AGENTS.md`, and GM-001 to GM-003 for
  `GEMINI.md`, now read a file saved with a UTF-8 BOM. Before, the BOM hid a
  code fence or heading on line 1: a closed fence there was reported as
  unclosed further down (AGM-001, GM-001), an unclosed one was missed, and a
  title such as `# Overview` on line 1 did not count as a heading or project
  context (AGM-002, AGM-004, GM-002, GM-003).
- Skill rules (AS-004 and others that point at a frontmatter key) now report
  the line of the top-level key. Before, the first indented line that starts
  with the key won, so a `name:` under `metadata:` or a `name:` line in a
  `description: |` block was reported instead of the skill's `name`.
- CC-AG-019 accepts Cursor's `readonly` and `is_background` agent fields when
  a shared plugin selects both Claude Code and Cursor, while CUR-014 checks
  their boolean values and other unknown fields are still reported (#1976).
- CC-PL-026 reports missing recommended plugin `description` and `version`
  fields separately from CC-PL-004's required `name` error, so optional-field
  warnings can be disabled without hiding a missing name (#1977).
- OC-POL-001 accepts OpenCode 2.4.6's `experimental.server.pair` policy
  action, requires its resource to be `*`, and still rejects the action on an
  older version pin (#1985).
- KR-SET-005 and KR-SET-008 recognize and type-check Kiro CLI 3.10.0's
  `chat.mouseCapture` string setting; older version pins still report it as
  unknown (#1984).

### Changed
- Reviewed and advanced the release baselines for Claude Code v2.1.340,
  OpenCode 2 v2.4.6, Kiro CLI 3.10.0, Antigravity CLI 1.5.26, Grok Code
  2.0.13, Kimi Code 2.9.1, Cursor 3.33.34 and Gemini CLI v0.73.0. Details are
  in `knowledge-base/reviews/2026-12-09-release-triage.md`.
- Reviewed Pi and Antigravity source drift and refreshed the four corresponding
  spec hashes without changing the validated constraints (#1988).

## [0.65.1] - 2026-12-06

A patch release with no new rules; the catalog stays at 787. It is about the automatic fixes. CDX-004 reported an unknown TOML table in `.codex/config.toml` on line 1, and `--fix-unsafe` then deleted line 1 of the file; the correction was contributed in #1970. An audit of every fix (97 sites) then changed the fixes of more than forty rules; 29 of them had the same two failure modes, a wrong target or a partial removal. Among them were a safe fix that could delete the opening `---` of a Cursor rule's frontmatter and hook fixes that left JSON that no longer parsed. Each fix now edits the reported entry in full, located from the parsed file, or is not offered. Apart from the line CDX-004 reports and the suggestion of KR-HK-005 when two keys lead to the same trigger, the findings, their messages and their levels are the same as in 0.65.0. `rules.json` described the fix of 16 rules wrongly (safe where the code creates an unsafe fix, or a fix that does not exist) and now matches the code, so the number of rules with an automatic fix is 117, not 125.

### Fixed
- CDX-004 now reports an unknown `[table]` or `[[table]]` in
  `.codex/config.toml` (such as a mistyped `[mcp_server]`) on its header
  line, and a dotted `key.sub = value` key on its line, instead of on line 1.
  The "Remove unknown config key" fix is only offered for a single
  `key = value` line: before, `--fix-unsafe` deleted line 1 of the file,
  which could be a valid setting, and left the unknown table in place.
- CC-MEM-012: the "Remove unknown frontmatter key" fix now removes the
  whole entry of a `.claude/rules/*.md` file. Before, `--fix-unsafe` deleted
  only the key line, so a block scalar (`notes: |`), a nested map or a list
  left its value lines behind and the frontmatter no longer parsed. The fix
  is offered only when re-parsing shows that nothing but that key is gone.
- CUR-007: the "Remove redundant globs field" fix now removes the `globs`
  entry that the parser sees. Before, `--fix` took the first line that starts
  with `globs:`, which can be text inside a `description: |` block; with a
  quoted `"globs":` key it found no line and deleted the opening `---`
  of the frontmatter; and for a list written at the key's own indentation it
  deleted `globs:` and left the `- "*.ts"` items. The fix is offered only
  when re-parsing shows that nothing but `globs` is gone.
- CC-HK-013, CC-HK-015 and CC-HK-018: the fixes that remove `async`,
  `model` or `matcher` now remove that member of the reported hook, with
  one separating comma. Before, `--fix` deleted the only line in the file
  that holds such a member: when it was the last member of its object the
  comma before it stayed and the JSON no longer parsed, and when the
  reported hook was written on one line the deleted line belonged to
  something else (a valid `"async": true` of a command hook, or the
  top-level `"model"` setting of `settings.json`). Two hooks with the same
  field now each get their own fix; before, neither got one. A removed
  member no longer takes the blank line below it or the indentation of a
  line it shares; the same holds for the AMP-004 fix, which uses the same
  removal.
- REF-003: the "Remove duplicate import" fix is now offered only when the
  line holds nothing but that import (alone, or behind a list, task or block
  quote marker). A list item is removed only when nothing after it can
  belong to it: no indented or quoted line, and no paragraph line right
  below it. Before, `--fix-unsafe` deleted the whole line, so in
  `See @docs/setup.md and @docs/api.md for details.` the sentence and the
  import of `docs/api.md` went too.
- AMP-001: the "Remove unknown key" fix of an Amp check now removes a list
  written at the key's own indentation with its key. Before, `--fix-unsafe`
  deleted `owners:` and left the `- alice` items, and the frontmatter no
  longer parsed. The fix is offered only when re-parsing shows that nothing
  but that key is gone.
- KR-AG-015: removing the empty `allowedTools` or `toolsSettings` keys of a
  Kiro agent whose object holds nothing else now also removes the comma
  after the last one. Before, `{ "allowedTools": [], }` became `{ , }`.
- The fixes that replace one frontmatter value (AS-004, AS-005, AS-006,
  AS-009, CC-SK-001, CC-SK-002, CC-SK-005, CC-AG-003, CC-AG-004, CC-AG-008,
  CC-AG-014, CC-AG-015, COP-005, COP-009, CUR-008) now edit the top-level
  value the parser sees, and are offered only when re-parsing the edited
  frontmatter shows that exactly that value changed. Before, the value was
  taken from the first line that reads `key: ...`, so with a line such as
  `model: ...` inside a `description: |` block, or a nested key of the
  same name above the real one, the fix rewrote that line and left the
  reported value as it was; for `excludeAgent: Agent` it rewrote letters of
  the key. For AS-009 a folded or continued description (`description: >`)
  got the stripped text written over its first line and kept the old lines,
  so the text was there twice. A fixed name that YAML would read as a number
  (`name: 1.2.3`, fixed to `123`) is now written in quotes; before, the
  skill had an integer for a name after the fix.
- CC-SK-004: the "Add 'context: fork'" fix is no longer offered next to an
  empty `context:` key. Before, `--fix-unsafe` inserted a second `context`
  key and the frontmatter no longer parsed.
- CC-SK-007: the "Bash(git:*)" fix now edits the bare `Bash` entry of the
  `allowed-tools` value. Before, with a quoted `"allowed-tools":` key the
  search started at the top of the frontmatter and `--fix-unsafe` rewrote
  the word "Bash" in the description; and for
  `allowed-tools: Bash(echo Bash), Bash` it rewrote the word inside
  `echo Bash`. The fix is offered when the value is written on the key's
  line; for `allowed-tools` written as a YAML list it is not offered any
  more.
- CUR-011: the fix that renames an unknown Cursor hook event now renames the
  key under `hooks`. Before, it renamed the first key of that name in the
  file, which can be a key outside `hooks`.
- CC-HK-001, CUR-011 and KR-HK-005: the fixes that rename a hook event or
  trigger key are no longer offered when the corrected name is already a key
  of the same object (KR-HK-005 already checked that), or when two unknown
  keys lead to the same name. Before,
  with `"pretooluse"` next to `"PreToolUse"` (or `"beforeShellExec"` next to
  `"beforeShellExecution"`), the fix left the object with that key twice,
  and a JSON reader keeps only one of the two hook lists.
- CC-PL-007: the "Prepend './'" fix now edits the reported path where the
  parsed manifest has it, also when the field is a list. Before, for
  `"commands": ["cmds/run.md"]` the entry of the list got no fix, and when
  another object held a `"commands": "..."` string, `--fix` wrote
  `./cmds/run.md` over that string.
- The fixes that remove an unknown frontmatter key (COP-004, COP-008,
  COP-014, CUR-005, CUR-007, CLN-003, CC-MEM-012, AMP-001) leave an indented
  comment line that follows the removed value in place; before, the comment
  was deleted with the key. Where the rule reports them, the fix is now also
  offered for an unquoted key that YAML reads as a number or a boolean
  (`123:`, `true:`) and in a frontmatter whose keys are all indented alike.
- AS-002, AS-003, CC-SK-006, CC-AG-001 and CC-AG-002: the fixes that add a
  missing `name`, `description` or `disable-model-invocation` line to the
  frontmatter now give the line the indentation of the keys already there,
  and are offered only when re-parsing shows the frontmatter with that key
  added. Before, in a frontmatter whose keys are all indented
  (`  description: ...`), `--fix-unsafe` put the new line at column 0 and
  the frontmatter no longer parsed; and next to a key that is there with no
  value (`name:`, `description:`, `name: ""`) or a
  `disable-model-invocation: false` it added a second key of the same name,
  which is a YAML error. In a Gemini skill whose opening line has spaces
  after the dashes (`--- `), the new key was written on that line
  (`---description: ...`); it now goes below it.
- Fix metadata of 16 rules now matches the fixes agnix creates. `rules.json`
  and the rule pages listed the fixes of AS-001, AS-002, AS-003, AS-009,
  CC-AG-002, CDX-004, CUR-011 and CUR-013 as safe; they are applied only with
  `--fix-unsafe`. CC-HK-005, CC-HK-022, CC-HK-024, CC-SK-018 and CDX-CFG-024
  to CDX-CFG-027 were listed with an automatic fix and have none. The count
  of rules with an automatic fix goes from 125 to 117.
- CDX-PL-003 and CC-PL-005: the "Set plugin name" fix now edits the
  top-level `name` where the parsed manifest has it, and is offered only
  when that `name` is an empty or blank string. Before, in a Codex plugin
  manifest with no `name` and an `"author": { "name": "Jane Doe" }`,
  `--fix-unsafe` replaced the author's name with `my-codex-plugin`; and a
  manifest with a blank `name` and an `author.name` got no fix from either
  rule.
- CDX-CFG-035: the fix for an unknown built-in `default_permissions` now
  edits the top-level value. Before, with the top-level value in single
  quotes and a table holding the same key and value in double quotes,
  `--fix-unsafe` rewrote the value of that key in the table.

## [0.65.0] - 2026-12-06

One new rule brings the catalog to 787: KR-RV-007 notes a `REVIEW_RULES.yaml` below the repository root, which Kiro reviewer does not read. The rest of the release closes gaps the December 5 and December 6 reviews had listed as left open; what stays as it is, by decision, is in the December 6 review. The Claude Code hook rules run on inline hooks in a plugin manifest, CUR-039 reports a project `.cursor/cli.json` whose `permissions` lacks `allow` or `deny`, GRK-WF-001 keeps checking after a shape warning, PI-MCP-006 resolves a command path with a space, and the root review files of a Kiro monorepo are checked. The Neovim integration sends the files the language server detects from their path, and the JetBrains plugin the Markdown, JSON and TOML ones and those with an agent file name. Several existing rules check more than before (CC-HK-025 reports the StopFailure matcher `overloaded`, CC-AG-019 reports `mode` in subagent frontmatter, CC-SK-005 warns about a miscased built-in agent name), so a configuration that was clean on 0.64.1 can get a new finding.

### Added
- KR-RV-007 (LOW) notes a `REVIEW_RULES.yaml` below the root of a repository
  that uses Kiro. Kiro reviewer reads the file only at the repository root, so
  the copy is never applied; a rule is limited to one project with
  `file-patterns` in the root file. Not reported in a directory of test
  data, examples, scaffolding (`templates/`), build output (`dist/`) or other
  people's code, in a directory that the `exclude` patterns match or a
  `.gitignore` of the repository ignores, or in a folder that is another
  repository (it has a `.git` entry). The content rules KR-RV-002 to KR-RV-006 do not run on
  such a copy, as before.

### Fixed
- CUR-039 now reports a project `.cursor/cli.json` whose `permissions`
  object has no `allow` or no `deny` list, one error per missing list. The
  Cursor CLI checks the project file against a schema that requires both and
  stops with "Invalid project config" without them. `cli-config.json` is not
  reported: there the CLI fills a missing list from its defaults. A project
  file that was clean before can get this error.
- GRK-WF-001 no longer stops at a warning about the shape of a Grok workflow's
  front-matter comment. After a `#!` line below line 1, an opening that is
  not exactly `/**`, a line without the ` *` prefix or a close that is not a
  bare ` */`, the keys are still checked where the two `---` lines can be
  read, so an unknown key, a missing `name` or the other GRK-WF-002 to
  GRK-WF-004 findings show in the same run. Each shape problem is reported
  once per file, and a comment with no close is reported on the line where it
  breaks off.
- KR-RV-001 to KR-RV-006 now check the root `REVIEW.md` and
  `REVIEW_RULES.yaml` of a monorepo whose only `.kiro/` directory sits in a
  project below the root, such as `packages/api/.kiro/`. Kiro reviewer reads
  both files from the repository root, wherever Kiro is set up. Before, the
  root files were checked only when `kiro` was in `tools`, the root had a
  `.kiro/` directory or a workflow ran `kirodotdev/kiro-reviewer-action`.
  The search goes four levels below the root and reads at most 2,000
  directories. It does not enter hidden directories, symbolic links, another
  repository (a submodule or a nested clone), directories of test data,
  examples, scaffolding, build output and other people's code (by name, such
  as `templates/`, `test-fixtures/`, `e2e/` and `dist/`; `build-tools/` or
  `demo-app/` is a project like any other), or what the `exclude` patterns
  or the `.gitignore` files of the repository leave out. A `.kiro/` below the
  root that is itself ignored or excluded does not count, since a CI
  checkout does not have it; one in the repository root counts as before. It
  runs only when its answer is used and once per repository in a validation
  run.
  In such a monorepo the root `REVIEW.md` is now typed as review
  instructions, so KR-RV-001 runs on it beside the generic Markdown rules. In
  editors, it shows only the CC-RV and KR-RV rules.
- PI-MCP-006 no longer reports a relative `command` whose folder name has a
  space, such as `"my tools/server"`, where agnix cannot look the path up. Pi
  runs a command with a path separator as a path in the server's working
  directory. For a project `.pi/mcp.json` agnix now looks in that directory
  (the folder that holds `.pi`, or the server's `cwd` inside the project)
  and reports the command when no such folder exists there. Before, it looked
  in the lint root and did not look at all when the server set `cwd`. Where
  the directory is not known (the user-level file, a `cwd` outside the
  project or under `~`, a `cwd` or command with `..`, a file that is not
  directly in `.pi/`, no project root), a command of the shape
  `name word/...` is reported when its first word is a launcher or a later
  word can only be an argument: an option, or a path that starts at a root,
  at `~`, at `./` or `../`, or at a Windows drive. The launchers are `node`,
  `npx`, `npm`, `pnpm`, `yarn`, `bun`, `bunx`, `deno`, `tsx`, `ts-node`,
  `python` (also `python3`, `python3.12`), `uv`, `uvx`, `pipx`, `poetry`,
  `pdm`, `go`, `cargo`, `java`, `dotnet`, `php`, `ruby`, `perl`, `docker`,
  `sh`, `bash`, `zsh`, `pwsh`, `powershell` and `cmd`. `node dist/index.js`,
  `npx @scope/pkg`, `bun run src/index.ts` and `bash scripts/start.sh` are
  therefore still reported there, as in 0.64.1; `my tools/server` is not.
- CC-HK-025 now reports a StopFailure matcher `overloaded`. The hooks
  reference says an HTTP 529 gives `server_error`, and in the three Claude
  Code builds traced for this (2.1.78, 2.1.250 and 2.1.337) nothing writes
  `overloaded` into the StopFailure `error`. The message names
  `server_error`, and another unknown value in the same matcher gets a
  finding of its own. The value `verification_required`, which Claude Code
  2.1.337 produces and the hooks reference does not list, is accepted.
- The CC-HK rules now run on inline hooks in a Claude Code plugin manifest
  (`hooks` written as an object, or objects inside a `hooks` array, in
  `.claude-plugin/plugin.json`), as they do on the plugin's
  `hooks/hooks.json`. Such hooks were not checked before. A fix is offered
  only inside the manifest's `hooks` value; an object inside a `hooks` array
  is reported at the array element and gets no fix. An inline object that wraps
  the events in another `hooks` key, the shape of a hooks file, is reported
  as that.
- The CC-HK-001 fix renames the event key under `hooks`. It renamed the
  first key of that name in the file, which could be a key of `env` or of
  another map written before `hooks`.
- CC-SK-005 now warns about a skill `agent` that differs from a built-in
  agent name only by letter case or separator, such as `EXPLORE` or
  `general_purpose`. Claude Code matches the name exactly and otherwise runs
  the skill on `general-purpose`. The warning offers the built-in name as an
  unsafe fix, and a subagent with exactly that name turns it off. The
  warning is given only when absence
  of such a subagent was established: a project skill, with every
  `.claude/agents/` directory up to the repository root inside the lint
  root read in full. It is not given for a workspace opened below the
  repository root, without a `.git` entry, for a skill in a plugin or in
  the user-level `.claude` directory, or when part of the search could
  not be read (a symlink out of the lint root, an unreadable or oversized
  file, a search bound).
- CC-AG-019 now reports `mode` in subagent frontmatter. Claude Code does not
  read the key; agnix had accepted it.
- The JetBrains plugin and the Neovim plugin now open files agnix-lsp
  detects from their path (the next entry says which each one opens), not a
  short list (skills, memory files,
  `.claude/settings.json`, MCP files, Copilot instructions, Cursor `.mdc`
  rules and the Pi, Antigravity and Grok directories), so rules for the rest
  show in those editors. That includes `REVIEW.md` (CC-RV-001 to CC-RV-004,
  KR-RV-001) and `REVIEW_RULES.yaml` (KR-RV-002 to KR-RV-006), added in agnix
  0.64.0, and the Codex CLI, OpenCode, Kiro, Copilot, Cursor, Cline, Gemini
  CLI, Amp and Windsurf files the VS Code extension already opened. Both
  plugins use the VS Code extension's pattern list, and common names such as
  `settings.json`, `hooks.json` or `config.toml` are still opened only in
  the directory that makes them agent files.
- Neovim opens every such file, including Grok Build workflow files
  `.grok/workflows/<name>.js` (GRK-WF-001 to GRK-WF-004). The JetBrains
  plugin opens the Markdown, JSON and TOML ones and the files whose name
  alone says agent file (`REVIEW_RULES.yaml`, the ignore files,
  `opencode.jsonc`, `copilot-setup-steps.yml`, `*.kiro.hook`).
  It still does not open Grok Build workflows, OpenCode tools and plugins,
  `.codex/rules/*.rules`, a Codex skill's `agents/openai.yaml`, YAML and
  JSONC files with common names, or Cline `.txt` rules and hook scripts:
  LSP4IJ maps a server by file name, and a mapping for every `.js`, `.ts`,
  `.yaml` or `.txt` file changes how LSP4IJ treats ordinary files of those
  types. Neither plugin opens files the server types from a sibling marker,
  the file's content or configuration instead of the path, such as the
  `commands/` and `policies/` files of a Gemini CLI extension outside
  `.gemini/extensions/`, the `package.json` of a Pi package, the rules of a
  standalone Antigravity plugin or Markdown typed by `[files]` globs.
- Both plugins match directory names, and the file names and extensions
  inside them, without regard to case, as the server does
  (`.KIRO/HOOKS/audit.JSON`); a name that counts in any directory, such as
  `SKILL.md`, needs its exact case. As before, agnix-lsp validates only
  files inside the root the editor gives it (the project in JetBrains, the
  nearest root marker or the working directory in Neovim, the first
  workspace folder in VS Code), so a user-level or system file such as
  `~/.codex/hooks.json` is linted when that root contains it.
- The VS Code extension starts for, and watches, Antigravity project folders
  named `_agents/` or `_agent/`, and its patterns for Grok Build personas,
  roles and workflows include `/etc/grok/`. A unit test of the extension now
  fails when the pattern lists of the three editors drift apart.

### Changed
- CUR-039 and GRK-WF-001 rule texts say what the new checks rest on, and
  their evidence was read again on 2026-12-06 (Cursor CLI 2026.12.04-3564be9,
  Grok Build 2.0.13, the Grok workflows guide and changelog).
- The rule texts of PI-MCP-006 and of the KR-RV gate in
  `knowledge-base/VALIDATION-RULES.md` say which commands are reported and
  which are not, where Kiro reviewer reads its files from, and how a Kiro
  project below the root is found.
- The WS-008 message and text follow the Devin Local customizations page,
  which replaced the Cascade memories and AGENTS.md pages. PE-005, REF-001,
  XP-004, XP-006, AS-004, AS-008, CC-SK-030 and CC-SK-031 quote the current
  wording of the VS Code, Gemini CLI and Claude API pages.
- The hook event table in `knowledge-base/agent-config-optional-fields.md`
  follows the live hooks reference. See the follow-up section of the
  [December 6 review](knowledge-base/reviews/2026-12-06-release-triage.md).

## [0.64.1] - 2026-12-06

A patch release with no new rules; the catalog stays at 786. It follows the review of spec drift #1963: five Claude Code documentation pages changed and the best-practices page was rewritten. It removes false positives on a skill's `agent` name and on a Notification hook matcher, and the emphasis note no longer gives advice that Claude Code's best practices retired. CC-HK-002 now also checks hooks in skill and subagent frontmatter and an `mcp_tool` hook on `Setup`, and Notification matcher values follow a pinned Claude Code version, so a configuration that was clean on 0.64.0 can get a new finding.

### Fixed
- CC-HK-025 no longer reports the Notification matcher `auth_storage_failure`,
  which the hooks reference documents for Claude Code v2.1.288 and later. A
  `claude_code` pin older than that still gets the finding, and a pin older
  than v2.1.234 now gets it for the three `quota_auto_resume_*` values,
  which that release does not know either.
- CC-HK-002 now reports a `type: "mcp_tool"` hook on `Setup`. Claude Code runs
  only command hooks on that event and always skips an MCP tool hook there.
  SessionStart is not reported: its MCP tool hooks run after `/clear` or a
  compaction.
- CC-HK-002 now also checks `hooks` in skill and subagent frontmatter, where a
  prompt, agent, http or mcp_tool hook on an event that does not support it
  went unreported. The rule covers settings files, a plugin's
  `hooks/hooks.json` and frontmatter; an inline `hooks` object in
  `plugin.json` is not checked.
- CC-SK-005 no longer reports a skill `agent` that names a custom subagent
  outside kebab-case or longer than 64 characters, such as `CodeReviewer` or
  `my-plugin:code-reviewer`. Claude Code allows subagent names of up to 256
  characters that do not start with `-`. The rule now reports an empty value,
  a leading `-` and a part longer than 256 characters.

### Changed
- CC-MEM-017 (emphasis overuse) no longer advises keeping emphasis for the one
  line Claude keeps skipping. Claude Code's best practices now list "Add
  IMPORTANT or ALL CAPS to instructions Claude keeps missing" as advice to
  stop following. The message and suggestion say to write plainly, to turn a
  rule that cannot bend into a hook or a deny rule, and to shorten the file.
  Detection is unchanged.
- The PE-002 suggestion points at the effort level instead of recommending a
  "think thoroughly" instruction, the CC-SK-005 message describes the names it
  accepts now, and the CC-AG-023 and CC-MEM-021 messages no longer repeat
  sentences the Claude Code pages dropped (the "filesystem read order" clause
  and the best-practices list of content to leave out).
- CC-HK-002 is renamed "Hook Type on Unsupported Event", since it covers
  prompt, agent, http and mcp_tool hooks.
- Rule texts for 25 rules quote the current pages: CC-HK-002, CC-HK-025,
  CC-HK-029, CC-MEM-010, CC-MEM-014, CC-MEM-015, CC-MEM-016, CC-MEM-017,
  CC-MEM-021, CC-PL-002, CC-PL-004, CC-PL-010, CC-PL-015, CC-PL-017,
  CC-PL-019, CC-MP-002, CC-MP-004, CC-AG-004, CC-AG-019, CC-AG-023, CC-SK-005,
  CC-SK-007, AS-003, PE-002 and PE-005.
- The spec sentinel now tracks the Claude Code best-practices page, and its
  rule lists for the hooks, memory, plugins reference, skills and sub-agents
  pages name every rule that cites them (66 more rules). 133 rules were
  re-verified against the live pages (spec drift #1963). See the
  [December 6 review](knowledge-base/reviews/2026-12-06-release-triage.md).

## [0.64.0] - 2026-12-06

22 new rules bring the catalog to 786. They come from the December 5 release review: Claude Code Review instructions (`REVIEW.md`), the Kiro Reviewer preview (`REVIEW.md` and `REVIEW_RULES.yaml`), Grok Build workflows and a Grok hook rule, plugin and settings checks for Claude Code, single rules for Codex and OpenCode, and two for Pi. The Cursor CLI rules follow the CLI that cursor.com/install distributed on 2026-12-05.

### Added
- Claude Code Review instructions: `REVIEW.md` at the repository root and in
  subdirectories is checked against what the managed Code Review service does,
  in repositories that use Claude Code (a `.claude/` directory, a `CLAUDE.md`,
  or `claude-code` in `tools`). The local `/code-review` command does not read
  `REVIEW.md`. CC-RV-001 (LOW) notes a `REVIEW.md` in or below a test code
  directory (`test`, `tests`, `__tests__`), which the Code Review service
  skips; a file under another skipped directory, such as `vendor/` or
  `fixtures/`, gets no finding. CC-RV-002 (MEDIUM) reports a subdirectory file
  over the shared 150,000 byte budget, an include that brings the root file
  and its includes to 150,000 bytes, and a skill include over 30,000 bytes.
  CC-RV-003 (MEDIUM) reports include lines that stay as plain text or are
  skipped: a path into a subdirectory, a name that differs from the file by
  case, a missing file, a missing or symlinked skill file, a ninth include,
  and an include in a subdirectory `REVIEW.md`. CC-RV-004 (MEDIUM) reports
  more than 64 inline Markdown links to repository files, past which the Code
  Review service skips the whole root file. A `REVIEW.md` that was not linted
  before (under `docs/`, `.github/`, `examples/` and similar) stays unlinted.
  A `REVIEW.md` in a repository that shows neither Claude Code nor Kiro, and a
  subdirectory `REVIEW.md` in a repository that shows only Kiro, is linted as
  before. In editors, a `REVIEW.md` shows only the CC-RV and KR-RV rules.
- Kiro Reviewer (preview, Kiro CLI 3.8.1; the format follows the
  kiro-reviewer-action README): KR-RV-001 (MEDIUM) reports a root `REVIEW.md`
  over 131,072 bytes, which makes Kiro Reviewer skip the pull request.
  `REVIEW_RULES.yaml` at the repository root of a Kiro project is checked too.
  All six rules decide the same way: Kiro is in `tools`, or the repository has
  a `.kiro/` directory or a workflow that runs
  `kirodotdev/kiro-reviewer-action`; the file is at the project root; a Kiro
  CLI pin below 3.8.1 turns them off. KR-RV-002 (MEDIUM) reports invalid YAML,
  which fails the review. KR-RV-003 (MEDIUM) reports a custom rule without an
  `id` or a `rule`, and an `id` that has other characters than letters,
  digits, `-` and `_`, is longer than 64 characters or is repeated. KR-RV-004
  (MEDIUM) reports a rule text over 4,000 characters, more than 20
  `file-patterns` and a file over 128 KB. KR-RV-005 (LOW) reports a custom
  rule field other than `id`, `rule`, `blocking` and `file-patterns`.
  KR-RV-006 (MEDIUM) reports a `confidence-threshold` outside 1-10.
- Claude Code plugins: CC-PL-024 (LOW) notes a plugin with files in its
  top-level `bin/` folder, which claude.ai and Cowork do not install.
  CC-PL-025 (MEDIUM) warns when a hook in a plugin's `hooks/hooks.json`
  reaches above the plugin root, as in
  `${CLAUDE_PLUGIN_ROOT}/../shared/run.sh`; such files are not copied when the
  plugin is installed and the hook fails in cloud sessions.
- Claude Code settings: CC-SET-041 (MEDIUM) warns when a managed settings file
  sets `allowedAdminConsoleOrgUUIDs` together with `forceLoginOrgUUID`, where
  Claude Code ignores the first.
- CDX-CFG-036 (HIGH): a non-empty
  `mcp_servers.<name>.http_headers_helper_env_vars` list that Codex 0.174.0
  refuses to load. Codex checks the list in every config layer before merging:
  it must be in user or administrator config, in an entry that also sets `url`
  and an absolute `http_headers_helper` path, and every name must be a
  non-empty string without `=` or NUL. A failure in a user or administrator
  layer stops the configuration from loading. Reported as errors: a missing
  `url`; a missing or non-absolute helper (`./helper`, `~/bin/helper`, a bare
  command name); and each invalid name. A list in a config file outside the
  Codex home also gets a warning that Codex refuses the grant if it loads the
  file as a project layer. An empty list is never reported, Unix, Windows
  drive and UNC absolute paths are all accepted, and a `codex` pin that names
  only releases before 0.174.0 (`0.173.0`, or the release line `0.173`) skips
  the rule.
- OC-AGM-004 (MEDIUM): an instruction file over 512 KiB that OpenCode skips.
  OpenCode 2.4.4 and later read AGENTS.md, the fallback CLAUDE.md and local
  `instructions` targets through one bounded read and drop a file over 524,288
  bytes whole, with no warning, so the agent gets none of it. agnix reports an
  oversized AGENTS.md (in an OpenCode project or the global config directory),
  a CLAUDE.md with no AGENTS.md beside it, and an `instructions` entry that is
  a literal relative path to an oversized file. Not reported when
  `[tool_versions] opencode` pins 1.x or names only releases before 2.4.4,
  which read the whole file.
- PI-MCP-006 (HIGH) reports a Pi stdio `command` that holds arguments, such as
  `"npx -y foo"`. Pi runs `command` as one executable, so the server fails to
  start (on Linux and macOS always, on Windows since Pi 1.8.0). With
  `[tool_versions] pi` pinned below 1.8.0 it is a warning. A path with spaces,
  such as `C:\Program Files\nodejs\node.exe`, is not reported. A command given
  as a path outside the project, such as `/usr/local/bin/node /srv/server.js`,
  is not checked for arguments, because agnix does not look for files outside
  the project.
- PI-MCP-007 (LOW) reports a field in a Pi `mcp.json` that Pi's published
  schema does not list: at the top level, in a server entry and in `oauth` and
  `auth`. Pi keeps unknown fields at load time, so a mistyped name such as
  `timeoutMs` changes behavior silently.
- Grok Build workflows: a workflow is a `.js` file in `.grok/workflows/` or
  `$GROK_HOME/workflows/`; when its front-matter comment is broken, Grok
  leaves the file out and only `/workflow list` says why. agnix reads that
  comment and never the module. GRK-WF-001 (HIGH): code above the front-matter
  comment, or no such comment, is an error; a malformed comment (first line
  not exactly `/**`, a line without ` *`, a close that is not a bare ` */`, a
  missing `---` pair), a UTF-8 BOM and a `#!` line below line 1 are warnings.
  GRK-WF-002 (HIGH): an unknown key or a repeated `name`, `description` or
  `when_to_use` is an error; a line that is not `key: value` is a warning.
  GRK-WF-003 (HIGH): a missing `name` or `description`, a name that is not
  lowercase letters and digits joined by single hyphens or that differs from
  the file name is an error; a value over its size limit is a warning.
  GRK-WF-004 (MEDIUM): a repeated phase title or more than 64 phases, both
  warnings. The warnings rest on the guide and loader messages inside Grok
  Build 2.0.13, which no public page states yet. All four apply to Grok Build
  2.0.5 or later.
- GRK-HK-004 (MEDIUM): `"failClosed": true` on a Grok hook whose event is not
  `PreToolUse` or `UserPromptSubmit`. Grok ignores it there, so a failing hook
  does not block anything. Applies from CLI 1.0.71.

### Fixed
- CUR-002 no longer reports "missing frontmatter" on a Cursor `.mdc` rule
  saved with a UTF-8 BOM, and its fix no longer inserts a second frontmatter
  block into such a file. Cursor reads the frontmatter after a BOM; agnix now
  does the same. For a BOM-prefixed rule that really has no frontmatter, the
  inserted block goes after the BOM.
- CUR-026 follows the Cursor CLI loader: every top-level key other than
  `permissions` in a project `.cursor/cli.json` is an error, `version`
  included. Cursor CLI 2026.12.04-3564be9 checks the project file against a
  strict schema and exits with "Invalid project config at <path>: schema
  validation failed"; it does not ignore the key. The rule is renamed
  "Disallowed Key in a Project cli.json" and moves from MEDIUM to HIGH, so
  configs that produced a warning, or nothing for `version` and unlisted keys,
  now fail the lint.
- CUR-027 no longer reports `autoReview` and `approvalMode` in
  `permissions.json` as unknown keys: the Cursor CLI and editor read
  `autoReview ?? autoRun`, and the editor reads `approvalMode`. A key that
  matches `mcpAllowlist`, `terminalAllowlist`, `autoRun` or `autoReview` only
  when letter case is ignored still gets a warning, now one that says what is
  wrong: the Cursor CLI accepts the key in its config directory, while the
  editor's settings loader needs the exact spelling.

### Changed
- CUR-025, CUR-026 and CUR-039 no longer describe the Cursor CLI as legacy, as
  the 0.63.1 notes did. Their documentation pages moved (archived captures
  remain the citation), and the CLI that cursor.com/install distributes still
  reads `.cursor/cli.json` and `cli-config.json`. Rule text and messages name
  the config directory as the CLI resolves it: `CURSOR_CONFIG_DIR`, else
  `$XDG_CONFIG_HOME/cursor`, else `~/.cursor`.
- `knowledge-base/rules.json` evidence can carry an optional `binary_probes`
  block (build, artifact, sha256, quoted lines); the four Cursor CLI rules and
  the four Grok workflow rules use it.
- Release watcher: GitHub Copilot is tracked through stable `microsoft/vscode`
  releases, by the first tag of each release (`X.Y.0`, or the bare `X.Y` that
  1.110 used), so recovery builds do not open a second issue. The earlier
  source, `microsoft/vscode-copilot-chat`, is archived and published its last
  release (v0.43.0) on 2026-04-07, so the entry could not report again. The
  baseline starts at VS Code 1.149.0. Releases between v0.43.0 and 1.149.0
  were not reviewed one by one; the Copilot customization docs stay covered by
  the monthly spec-drift check. A release whose body is only a link, as every
  VS Code release is, now opens its issue with that link. It used to go to the
  LLM triage, which finds nothing in a bare URL and suppresses the issue.
- The vendored Pi license file carries both upstream copyright notices:
  Earendil Inc. (upstream's notice since 2026-11-26) and Mario Zechner (the
  notice under which four of the five vendored schemas were first published).
- A partial version pin is read by release line for Codex, Grok, Pi and the
  Kiro Reviewer gate, as it already was for OpenCode: `codex = "0.173"` names
  only releases before 0.174.0 and skips the 0.174.0 checks, `grok_code =
  "1.0"` skips the 2.0.5 workflow rules, and `kiro = "3.x"` keeps the Kiro
  Reviewer rules on. For Codex and Grok such pins used to count as unpinned.

## [0.63.1] - 2026-12-05

A patch release with no new rules; the catalog stays at 764. It follows the December 5 review of new releases of ten tools and removes false positives on Claude Code, Codex, OpenCode, Antigravity, Grok, Copilot and Cursor configuration. Existing rules also check a few new surfaces (the Pi MCP `protocol` option, the Antigravity `title` setting, the Codex MCP hook context limit, more Claude Code settings scopes), so a configuration that was clean on 0.63.0 can get a new finding.

### Fixed
- GitHub Copilot instruction, agent and prompt files saved with a UTF-8 BOM
  keep their frontmatter. VS Code drops the BOM, but agnix did not find the
  frontmatter after it, so a valid `*.instructions.md` got a false COP-002
  "missing frontmatter" warning whose fix inserted a second frontmatter block.
- A YAML comment in the frontmatter of a Cursor rule or a Copilot instruction
  file is no longer read as a key. A comment with a colon, such as
  `# Note: applies to Rust files`, got a false CUR-005 or COP-004 "unknown
  frontmatter key '# Note'" warning.
- `agnix-mcp` answers a request line over 16 MiB with a JSON-RPC
  `Invalid request` error that carries the request ID. It used to drop the
  line without a reply, which left the client waiting (rmcp 3.12.1).
- Claude Code hooks: the `Interrupt` event added in v2.1.335 was reported as
  an invalid hook event (CC-HK-001) in settings, plugin hook files, and skill
  and agent frontmatter. It is accepted now. A matcher other than `user`,
  `session` or `system` is reported (CC-HK-025), and a pinned Claude Code
  version below 2.1.335 keeps the error, with a message that says the hook
  never runs there (#1930).
- Claude Code tools: `REPL`, `ListPlugins`, `ListSkills`, `SearchPlugins`,
  `SearchSkills`, `SuggestPluginInstall`, `SuggestSkills` and
  `propose_skills` from the tools reference were reported as unknown tool
  names in subagent `tools` and `disallowedTools` (CC-AG-009, CC-AG-010) and
  skill `allowed-tools` and `disallowed-tools` (CC-SK-008, which also missed
  `SendFeedback`). The first seven were also reported in `permissions.deny`
  and `permissions.ask` rules (CC-SET-035). They are known now.
- Codex 0.174.0 (#1934): CDX-CFG-006 and CDX-CFG-011 reported the seven new
  feature flags (`code_mode_all_tools_schema`, `code_mode_mcp_result_dedup`,
  `compact_filesystem_context`, `defer_image_generation`,
  `guardian_native_action_framing`, `statsig_gates`,
  `web_search_indexed_default`), `tui.default_cloud_environments` and
  `mcp_servers.<name>.http_headers_helper_env_vars` as unknown, and
  CDX-REQ-001 reported the `[gateway]` table of `requirements.toml`. They
  are accepted now. A `codex` pin below 0.174.0 still reports them.
- Codex managed `requirements.toml`: CDX-REQ-001 reported sixteen valid
  top-level keys as unknown, because its list was pinned to Codex 0.146.0
  (`config_server`, `model_provider`, `model_providers`, `network_proxy`,
  `otel`, `auto_review`, `application`, `in_app_browser`,
  `allowed_login_methods`, `allowed_chatgpt_workspaces`,
  `cli_auth_credentials_store`, `chatgpt_base_url`,
  `allow_browser_and_computer_use`, `additional_developer_instructions`,
  `guardian_extra_policy`, `unsafe_enforce_sqlite_journal_mode`). They are
  accepted now. CDX-REQ-004 only read `[experimental_network]`; it now
  checks `[network_proxy]`, the name Codex documents, and the alias, and
  each message names the table it found.
- Codex config: the root `[code_mode]`, `[responses]` and `[rollout_trace]`
  tables (in the tagged schema since 0.171.0) were reported as unknown keys
  by CDX-004 and CDX-CFG-006, `transparent_tcp` in a permission profile's
  network table by CDX-CFG-026, and `windows.sandbox = "mxc"` by
  CDX-CFG-027. All are accepted now.
- OpenCode policy actions (OC-POL-001): `websearch.use` (OpenCode 2.2.6) and
  `experimental.tool.auto` and `experimental.permission.save` (OpenCode
  2.4.4) were reported as invalid statements that OpenCode drops. They are
  accepted when `[tool_versions] opencode` is not pinned or can name a
  release that has them (a full version at or above that release, the minor
  line the action arrived on, or a bare major); a pin that names only older
  releases, such as `2.3` for the 2.4.4 actions, still reports them. The two
  experimental actions get the `tool.use` resource-form warning
  (`<action>:<value>`), and the error lists the accepted actions in
  OpenCode's schema order (#1931).
- OpenCode CLAUDE.md fallback (OC-AGM-003): a CLAUDE.md with no AGENTS.md
  beside it was reported as ignored by OpenCode 2 (warning for OpenCode 2
  projects, info for unpinned ones). OpenCode 2.3.1 reads it again, so the
  rule now fires only when `[tool_versions] opencode` names only 2.x releases
  below 2.3.1 (a full version such as `2.3.0`, or `2.0`, `2.1` or `2.2`),
  and the message names the pin. Unpinned projects, a bare `2` or `2.3` pin,
  2.3.1 and later, and 1.x get no diagnostic, and neither does a CLAUDE.md in
  the global or a system config directory, which OpenCode does not read as a
  global instruction file on any release.
- Antigravity CLI 1.5.23 to 1.5.25 (#1933): AGY-CFG-002 reported
  `colorScheme: "adaptive"` as an invalid setting. The value is accepted
  when no Antigravity version is pinned or the pin is 1.5.23 or later; an
  older pin and a misspelled value still report it. A pin that does not name
  one release is read as the current release when its line reaches the gate
  (`1.5`, `1`, `latest`), here and for the 1.5.21 skill discovery; a line
  that ended earlier (`1.4`) is an older pin.
- Antigravity settings: AGY-CFG-002 did not check the `title` setting, so
  `"title": {"type": "script"}` passed while the same mistake under
  `statusLine` was reported. `title` is checked again as a command object or
  the deprecated boolean. The bundled settings constraints had lost it on
  2026-11-22.
- Antigravity plugins: AGY-HK-001 and AGY-HK-002 reported a plugin
  `hooks.json` in the Agent Plugins format (`$schema`, a `hooks` object,
  `UserPromptSubmit`) as broken native hooks. A plugin whose `plugin.json`
  declares an `agent-plugins.org` schema is no longer checked as native
  hooks. A `plugin.json` that does not declare it keeps the checks; the
  `hooks.json` schema counts only when no manifest can be read. A workspace
  or global `hooks.json` is unchanged.
- Pi `mcp.json`: a per-server `protocol` other than `auto` or `2026-07-28` is
  reported (PI-MCP-002). Pi 1.8.0 rejects such a server, but agnix accepted
  any value, so a typo such as `"protocol": "2025-11-25"` passed. Pi 1.7 and
  earlier ignore the field (#1936).
- A file tagged with Pi's new `mcp.json` schema ID
  (`"$schema": "https://pi.dev/schemas/mcp.schema.json"`) is validated as Pi
  MCP configuration wherever it lives. Before, a renamed copy was skipped and
  an `mcp.json` outside `.pi/` got only the generic MCP checks, so the PI-MCP
  rules never ran on it. Files another client reads from their location
  (`.mcp.json`, `mcp-config.json`, MCP files under `.cursor/`, `.vscode/`,
  `.github/`, `.claude/`, `.codex/`, `.copilot/` or `.kiro/`) keep that
  client's rules even with the ID.
- GRK-CFG-003 no longer reports the `~/.grok/config.toml` that the Grok Build
  2.0 installer writes. `[cli] channel = "unified"` (or `"unified-alpha"`, or
  any custom channel) produced "Grok field violates the documented enum
  constraint", because only `stable`, `alpha` and `enterprise` were accepted.
  `cli.channel` is a string now: the public names are compared trimmed and
  lowercased, and any other name is accepted when the same file defines the
  table `[cli.channels.<name>]`. A name with no such table still gets a
  GRK-CFG-003 warning that names the channel and the missing table.
- The release watcher reads Grok Build releases again. The changelog feed
  moved to `grok.com/product/build/changelog/rss.xml` and its items link
  `#v<version>` without a date, so the `grok-build-rss` extractor found no
  release while Grok Build went from 1.0.92 to 2.0.x. The extractor accepts
  the grok.com host, path and anchor, and still accepts the older x.ai form.

### Changed
- The npm package is now `@avifen/agnix`, starting with 0.63.0: `npx @avifen/agnix .` or `npm install -g @avifen/agnix`. The installed command is still `agnix`. The unscoped `agnix` package stays at 0.62.0 and gets no further releases for now.
- Codex 0.174.0 hooks: `additionalContextLimit` on an `mcp_tool` handler is
  checked. A value of the wrong type is CDX-HK-000, a limit on an event that
  cannot emit additional context is CDX-HK-004, and `0` or a value above
  10000 is CDX-HK-004 because Codex clamps it to 10000 with a warning. A pin
  below 0.174.0 skips these checks, since older loaders ignore the field.
- CC-SET-034 follows the Claude Code settings reference as read on
  2026-12-05. Keys that had no finding outside the files Claude Code reads
  them from are reported: managed-only `allowedAdminConsoleOrgUUIDs`
  (v2.1.336), `disableWindowsBashCommandSplit`, `attributionProjectPolicy`,
  `disableDirectMcpSkills`, `disableRemotePreviewScripts` and
  `enforceAnthropicSignIn`; user or managed `axScreenReader`,
  `permissions.denyInsteadOfPrompting` and `sshHostCommands`; and
  `sandbox.allowNestedUserNamespaces: true` in project and local settings
  (`false` still applies).
- CC-SET-034 `env` checks: reported in every settings file are
  `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR` (v2.1.337),
  `CLAUDE_CODE_ATTRIBUTION_PROJECT`,
  `CLAUDE_CODE_STRICT_INLINE_SHELL_RM_PROMPT`,
  `CLAUDE_CODE_DISABLE_MOUNTED_DRIVE_RM_PROMPT`,
  `CLAUDE_CODE_DISABLE_ULTRAREVIEW_TRUST_CHECK`,
  `CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS`,
  `CLAUDE_CODE_WARN_DISK_FREE_GIB` and `CLAUDE_CODE_WARN_MEMORY_FREE_GIB`;
  reported in project and local settings are `OTEL_RESOURCE_INCLUDE_HOST`,
  `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_OAUTH_REFRESH_TOKEN`,
  `CLAUDE_CODE_OAUTH_SCOPES` and every `CLAUDE_AX_*` variable.
- OC-AGM-003 is renamed "CLAUDE.md Ignored by OpenCode 2 Before 2.3.1" and
  applies to OpenCode `>=2.0.0 <2.3.1`.
- CUR-025, CUR-026 and CUR-039 cite archived copies of the Cursor CLI
  configuration and permissions references (Wayback captures of 2026-10-08
  and 2026-10-20). The live URLs now redirect to Grok Build pages that do not
  describe `.cursor/cli.json` or `~/.cursor/cli-config.json`. The rules are
  unchanged and describe the legacy Cursor CLI.
- Advance the reviewed baselines: Claude Code v2.1.337 (covering v2.1.335 and
  v2.1.336), Codex CLI 0.174.0, OpenCode 2 v2.4.5 (covering v2.4.4), Kiro CLI
  3.8.1, Pi v1.8.0, Antigravity CLI 1.5.25 (covering 1.5.23 and 1.5.24),
  Grok Build 2.0.9 (was 1.0.92), Kimi Code 2.9.0, Cursor 3.33.23 and Gemini
  CLI v0.72.0. Kiro, Kimi Code, Cursor and Gemini CLI are baseline-only. The
  spec sentinel now also tracks Pi's published `mcp.json` schema, and the
  `grok-build-reference` baseline is refreshed. See the
  [December 5 review](knowledge-base/reviews/2026-12-05-release-triage.md).

## [0.63.0] - 2026-12-04

One new rule brings the catalog to 764: CC-SK-035 reports Claude Code injection examples that run when the skill loads.

### Added
- CC-SK-035 (HIGH) reports a Claude Code `!` injection example that runs when
  the skill loads. Claude Code substitutes placeholders without reading
  Markdown (observed on v2.1.336), so a skill that documents the syntax runs
  its own example, and a failing example stops the skill from loading. Reported:
  a recognized inline placeholder inside an inline code span or a
  `markdown`/`md`/`mdx` fenced block, the ```` ```! ```` form inside another
  fence, and a placeholder whose command is a stand-in word such as `command`
  or `<cmd>`. A real command in a plain or non-Markdown fence is not reported
  (#1932).

### Changed
- Advance Antigravity CLI from 1.5.20 to 1.5.22, including the skill
  version and stable-channel selection added in 1.5.21. Generic checks
  still cover every authored `SKILL.md`.
- Codex 0.173.0 hook validation checks the `onFailure` policy and reports
  handlers Codex skips when blocking is unavailable. The feature checks
  recognize `daemon_updates` and respect older pins for `hosted_search_policy`.
- Advance Kiro CLI from 3.6.2 to 3.8.0, covering 3.7.0 and 3.7.1. The
  release watcher recognizes version badges on named CLI releases. Skill
  and Power diagnostics follow shared skill discovery, YAML recovery,
  symlink boundaries and per-server HTTP header checks from 3.7.1.
- CC-PL-017 accepts the `network` object in `plugin.json`, which the manifest
  reference lists from Claude Code v2.1.328 ("The hosts your plugin reaches");
  CC-MP-005 accepts it on marketplace entries (the 2.1.333 binary's
  `claude plugin validate` does), and a manifest outside `.claude-plugin/`
  whose only Claude Code field is `network` is classified as Claude Code's.
  The `session.load`, `session.state` and `ui.key` events in v2.1.333 are
  plugin-mod events, not settings hook events, so the hook event list is
  unchanged.
- Advance the Claude Code baseline to v2.1.334 (covering v2.1.333) and the
  Cursor baseline to 3.32.25 (covering 3.32.24), the live markers at review
  time; both are baseline-only apart from the CC-PL-017 field. See the
  [December 2 review](knowledge-base/reviews/2026-12-02-release-triage.md).
- Refresh the reviewed spec baselines for seven sources reported by the drift
  sentinel: the Cursor rules, hooks, subagents, cloud environment and MCP
  pages, the Antigravity settings schema (annotation-only drift; the vendored
  constraints are unchanged) and the Grok CLI reference. Every affected Cursor
  rule was re-verified against the live text.

### Security
- Patch glob 14.0.7 (GHSA-qxr8-q827-836c) in the VS Code extension lockfile, cross-spawn 7.1.2 (GHSA-ghv9-86vm-4v8m) in the VS Code extension and website lockfiles, webpack-dev-middleware 7.4.6 (GHSA-g84c-rxfj-3j2c) in the website lockfile, and minimatch 11.0.10 (GHSA-cf2h-pxjq-68xw, GHSA-hqmv-qgp3-jx75) in the website lockfile. glob 14.0.7 declares minimatch ^11.0.5, so the extension lock also moves minimatch to 11.0.10. Lock-only: all of them stay development and build tooling.
- Patch http-proxy-middleware 2.0.12 (GHSA-vp89-2qrg-8fwc, GHSA-hvp5-3mrg-q5hg), terser 5.51.4 (GHSA-6jpm-p5cq-9q44), ws 7.5.14 and 8.23.1 (GHSA-37g9-w4hg-h9qr) and websocket-driver 0.8.3 (GHSA-c4gv-fww2-jp3r, GHSA-v36f-rjg3-3v46, GHSA-9g4r-f5gq-qjrr, GHSA-7487-9gcw-9w8w, GHSA-v674-7268-hvqh) in the website lockfile. sockjs 0.3.24 declares websocket-driver ^0.7.4 and has no newer release, so a scoped `overrides` entry moves it to 0.8.3 (websocket-extensions follows to 0.3.0); the other three are in-range updates. All four are development and build tooling for the static site.

### Fixed
- Antigravity skill manifests recognize absolute collections through system aliases of the project parent on macOS and Windows. Symlinks inside the workspace or from unrelated directories keep their own resource names.

## [0.62.1] - 2026-11-30

### Changed
- Bundle the Pi v1.7.0 tagged settings and models schemas. `enableInstallTelemetry`
  is no longer a settings field, and `compat.supportsReasoningReplay` and
  `cost.imageOutput` are type-checked (PI-CFG-002, PI-MDL-001). The keybindings
  and theme schemas are unchanged.
- Advance the Antigravity CLI baseline to 1.5.20 (baseline-only; the published
  settings and plugin schemas are byte-identical).
- Refresh the reviewed spec baselines for twelve sources (five Claude Code
  documentation pages, six MCP 2026-07-28 pages and the Pi models schema, which
  `main` now serves at v1.7.0) after re-verifying the affected rules against
  the live text. See the
  [November 29 review](knowledge-base/reviews/2026-11-29-release-triage.md).

### Fixed
- AS-013 recognizes direct links from `SKILL.md` to a section of a bundled Markdown reference.
- OpenCode Markdown agent diagnostics and `default_agent` lookup honor the frontmatter `name` in OpenCode 1 and OpenCode 2.4.3 or later. Flat MCP entries accept the four OAuth field aliases introduced in 2.4.3.
- Build the Intel macOS language server and both checksum files for editor downloads. VS Code now selects the Intel binary on x64 Macs.

## [0.62.0] - 2026-11-26

Five new rules bring the catalog to 763: four check Kiro hooks and settings, and one checks OpenCode MCP connection pooling.

### Added
- KR-HK-012 and KR-HK-005 accept `SubagentStop` in standalone Kiro hooks and
  V3 profile arrays. An explicit pin below CLI 3.6.0 reports that the hook is skipped.
- CDX-CFG-024 validates `approvals_reviewer` under
  `apps.<app_id>.tools.<tool_id>` (Codex rust-v0.172.0 tagged schema).
- CUR-016 validates `clone` in `.cursor/environment.json`. Unknown fields, invalid values,
  and duplicate or conflicting options across fields and `extraArgs` are errors.
- KR-HK-032 (Info): the Kiro `PermissionRequest` trigger (Kiro CLI 3.4.0,
  "Hooks That Rewrite Tool Inputs and Answer Permission Prompts") needs
  Kiro CLI 3.4.0 in a V3 session; an older CLI (3.3.x and earlier) skips
  the hook, and the camelCase alias `permissionRequest` is accepted on
  3.4.0+. Reported when the Kiro version is unpinned or pinned below
  3.4.0; the matcher is checked with Pre Tool Use semantics, and
  agent-embedded hooks get the info instead of the KR-HK-005
  unknown-trigger warning (#1850).
- KR-HK-033 (Info): a PreToolUse command action whose STDOUT decision
  carries `updatedInput` rewrites the tool call's inputs only on Kiro CLI
  3.4.0+ ("Before 3.4.0, the exit code was the only decision a CLI Hook
  could make"); on older CLI the JSON is plain output and the rewrite
  never happens (#1850).
- KR-SET-013 (Warning): Kiro CLI 3.3.0's
  `compaction.autoCompactionThreshold` must be a number from 0 to 100 with
  at most two decimal places ("`kiro-cli settings` accepts 0 to 100 with
  at most two decimal places", settings reference; a workspace `cli.json`
  can override the key). The 3.1.0 `chat.enableSessionRecap` boolean also
  joins the known-settings list (#1830).
- KR-HK-031 (Info): `PreCompact`/`PostCompact` compaction hooks need Kiro
  CLI 3.1.0; an older CLI skips the hook (the V3 engine table mirrors
  kiro-cli 2.32.1). A matcher on a compaction trigger has no documented
  behavior, so KR-HK-020 stays silent for them.
- OC-CFG-023 (Error): a `pool` value in an OpenCode 2 `mcp.servers` entry
  must be a boolean. v2.2.6's `packages/schema/src/mcp.ts` declares
  `pool: Schema.Boolean` on local and remote servers (opt-in connection
  sharing; only 2026-07-28-protocol connections are shared).

### Changed
- PI-CFG-002 checks Pi v1.6.1 `notices` and its four boolean fields. The legacy
  `showCacheMissNotices` boolean remains accepted (#1895).
- Review Antigravity CLI 1.5.18, Cline v4.1.28, Cursor 3.32.10, Kimi Code
  2.8.1, Kiro CLI 3.6.2 and OpenCode v2.4.2. No additional static validation
  constraints were identified in these releases. See the
  [release and spec review](knowledge-base/reviews/2026-11-26-release-triage.md).
- Review the 2026-11-25 tool releases against their live sources (baselines:
  Antigravity CLI 1.5.17, Claude Code v2.1.332, Codex rust-v0.172.0, Cursor
  3.32.4, Gemini CLI v0.71.1, Grok CLI 1.0.92, Kimi Code 2.7.3, Kiro CLI
  3.6.0, OpenCode v2.4.1) and refresh the reviewed spec sentinels
  (`knowledge-base/reviews/2026-11-25-release-triage.md`).
- OC-004 accepts the OpenCode `automations` boolean from 2.4.0. It warns on older pins or a non-boolean value.
- KR-SET-005 accepts `chat.notificationSound` from Kiro CLI 3.6.0 (global only) and reports it as unknown on older pins.
- GRK-SBX-002 types `workspace_write` as a boolean and accepts `minimal` as
  an `extends` value (Grok CLI 1.0.82).
- Review Antigravity CLI 1.5.15 against its live sources (auto-updater
  manifest, `agy changelog` release notes and the published
  settings/plugin schemas) and advance the release baseline. No new
  validation constraints: the notes list no settings.json,
  mcp_config.json, hooks.json, plugin.json or rules change - the
  `AGY_CLI_AUTO_COMPACT_OVERRIDE` syntax extension is an environment
  variable rather than a validated file, the Orchestrator thinking
  `Effort` default change leaves saved `orchestrator` choices
  untouched, and both published schemas are byte-identical to the
  vendored bundles (sources.json verified_on refreshed) (#1881).
- Review Claude Code v2.1.330, Cursor 3.31.15, Kimi Code 2.7.2, Pi
  v1.6.0, Antigravity CLI 1.5.14, Cline v4.1.27 and OpenCode 2 v2.3.2
  against their live sources (npm dist-tags, `agy changelog`, tagged
  schema compares, api2.cursor.sh and GitHub releases); advance all
  seven release baselines. No new validation constraints: the Claude
  Code 2.1.330 npm tarball changes only SDK types (`cli.js` is
  byte-identical), Kimi Code 2.7.2's bundled CLI key set is unchanged,
  Pi v1.6.0 changes model lists and two schema descriptions, and
  OpenCode 2 v2.3.2's new `compaction.background` boolean (default
  true) replaces the removed `background_compaction` experimental flag
  without touching a key agnix constrains.
- Re-derive the vendored Antigravity settings constraints (the
  published schema drops the `title` setting and marks `enableTelemetry`,
  `hooks`, the boolean `statusLine` form and `customModelsConfig.modelId`
  deprecated) and Pi settings constraints at the v1.6.0 tag (recovering
  four `deprecated` markers the previous bundle missed); root
  `additionalProperties: true` keeps unknown keys tolerated, and
  `deprecated` is annotation-only, so no diagnostic changes.
- Refresh the twelve spec baseline hashes from the 2026-11-22 drift
  sentinel (#1878); the MCP spec revision stays 2026-07-28, MCP-021's
  wildcard-bind guidance is still verbatim on the streamable-http page,
  and the mcp-spec-security entry now points at the canonical
  `/docs/2026-07-28/tutorials/security/` URL. CC-PL-004's requirement
  text records that flagging missing description/version is an agnix
  heuristic (the manifest reference no longer marks them recommended).
- Address the three P2 findings of PR #1862's round-2 review, verified
  against live vendor sources on 2026-11-20:
  - The `minimal` sandbox builtin (GRK-SBX-001) is reserved only when the
    pinned grok-code version is 1.0.82 or later; a 1.0.81-pinned config
    with a custom `profiles.minimal` no longer errors (unpinned files
    keep the latest-release behavior). Boundary tests on both sides.
  - The MCP `headers_helper` string type (GRK-MCP-001) is required only
    from grok-code 1.0.88; a pin below 1.0.88 does not read the field,
    so any value keeps the unknown-field treatment. Boundary tests on
    both sides. `keys.vim = "all"` (GRK-CFG-003) needs no gate: adding an
    enum member only widens the accepted set, so no pinned-older config
    can newly fail (unknown-enum semantics are version-independent).
  - The `oauth.mode` typed check (KR-MCP-007) is skipped for a Kiro
    version pinned below 3.5.0 (the pre-3.5.0 V3 contract strips the
    unknown field); unpinned files and >= 3.5.0 pins keep the check.
    New pinned-older test (3.4.x/3.2.x/2.x pass, 3.5.0 still reports).
  - OpenCode 1 v1.19.5...v1.19.6: complete tagged tree comparison of
    `packages/schema/src` (64 files, byte-identical; the rest of the
    delta is release infra, updater/i18n and version bumps) confirms the
    v1.19.6 advance is baseline-only; no rule change.
- Address PR #1862 review findings against the 2026-11-20 baseline sweep,
  all verified against live vendor sources on 2026-11-20:
  - Grok Code: the derived contract and NATIVE-TOOL-CONTRACTS pins advance
    from CLI 1.0.77 to 1.0.89 after an item-by-item triage of every x.ai
    changelog entry from 1.0.78 through 1.0.89. Three items touch a
    validated surface: `keys.vim = "all"` joins the enum ("`/vim-mode all`
    enables full Vim editing inside the agent prompt", 1.0.79, GRK-CFG-003),
    the `minimal` sandbox builtin joins GRK-SBX-001's reserved names
    ("New `minimal` sandbox profile", 1.0.82), and the MCP `headers_helper`
    string command joins the typed server fields ("MCP servers can now
    specify a `headers_helper` command", 1.0.88, GRK-MCP-001). Every other
    item in range is TUI/dashboard/runtime or installer work with no static
    config surface; `workspace_write` (1.0.82 custom sandbox profiles)
    stays open-typed because no vendor source documents its type yet.
  - Codex CLI: the closed allow-lists behind CDX-CFG-011 and CDX-CFG-006
    are reconciled against the tagged rust-v0.170.0 and rust-v0.171.0
    config.schema.json (diffed against the 0.169.0 set pinned on
    2026-11-15; none of the additions are named in release notes). Nine
    `[features]` flags are accepted (`multi_environment_mcp` in 0.170.0;
    `catalog_apps_instructions`, `file_backed_tool_audio`,
    `guardian_nested_approval_context`, `mcp_shared_repl_cwd`,
    `per_environment_context`, `restored_history_prewarm`,
    `safe_image_decoder` and `utc_environment_date` in 0.171.0) plus the
    `tui.status_line_provider` preference, with a TOML/JSON/YAML
    regression and evidence repinned to the tagged schemas.
  - Kiro CLI 3.5.0: `auth.portalUrl` joins the known-settings list as a
    string ("Set `auth.portalUrl` and `kiro-cli login` opens that portal in
    your browser instead of the default one", CLI changelog; the settings
    reference table has not caught up yet), and MCP `oauth.mode` joins
    KR-MCP-007's typed `oauth.*` fields as a string (`browser`/`enterprise`
    /`auto`; "Kiro CLI V2 sessions ignore it", so the finding is V3-only).
    The `AuthPortalUrl` policy, `auth_portal_url` in managed-settings.json
    and the top-level `identityProvider` block are documented no-rule-change
    surfaces: KR-PM validates only `rules`/`policies`, Kiro ignores extra
    managed `settings` keys by design, and the settings mcp.json variant
    has no unknown-top-level-key rule.
  - Claude Code v2.1.328: CC-HK-029 accepts `onFailure` on `mcp_tool`
    hooks ("Added `onFailure: "block"` for `mcp_tool` hooks, as for command
    and HTTP hooks", tagged release notes published 2026-11-19; the hooks
    reference "MCP tool hook fields" table has not caught up yet). A pinned
    version below 2.1.328 keeps the no-effect note, now naming the
    mcp_tool minimum.
- Advance the 2026-11-20 baselines to the live markers (#1852, #1853,
  #1855, #1856, #1857, #1858, #1859, #1860, #1861): Claude Code v2.1.329
  (covers v2.1.328), Codex CLI rust-v0.171.0 (covers rust-v0.170.0),
  Cursor 3.31.11 (covers 3.31.10), Gemini CLI v0.70.0 (covers v0.69.0),
  Kiro CLI 3.5.0, Antigravity CLI 1.5.13 (covers 1.5.12), Grok Code
  1.0.89 (covers 1.0.78-1.0.88), Kimi Code @moonshot-ai/kimi-code
  2.7.1 (covers 2.6.3; baseline-only, validator still pending) and
  OpenCode 1 v1.19.6. Every
  marker was re-verified against its live source before writing; no
  rule change was needed.
- Claude Code v2.1.326/v2.1.327 (#1849): CC-PL-010 drops from
  HIGH/error to MEDIUM/warning and CC-PL-009's detection note records
  that v2.1.326 ignores a malformed `plugin.json` display field such as
  `author` or `homepage` with a note instead of refusing the plugin
  ("they now load, with their hooks and MCP servers"); the manifest
  reference table still carries the older "fails to load" sentence.
  v2.1.327 changes no validated surface (baseline-only). The
  `--allowedTools` startup warning, the settings depth cap and the HTTP
  hook `Content-Length`/`Transfer-Encoding` change touch nothing agnix
  validates.
- Spec drift (#1851): all four drifted sources re-fetched under the
  sentinel recipe (live hashes reproduce the issue values byte for
  byte) and none changes a rule: opencode-rules is prose-level (the
  CLAUDE.md fallback, precedence list and "doesn't automatically parse
  file references" claims behind OC-AGM-003 and XP-001..006 are
  intact), pi-models changed one `supportsMessageThreads` description
  word (constraint-identical to the vendored v1.5.2 skeleton), and the
  two Antigravity schemas are annotation-only against the vendored
  copies (no key, type or constraint change). All four baseline hashes
  and `last_checked` refresh.
- Advance the 2026-11-18 baselines to the live markers (#1848, #1849,
  #1850): Claude Code v2.1.327 (covers v2.1.326), Kiro CLI 3.4.0 and
  Antigravity CLI 1.5.11 (covers 1.5.10; the changelog source remains
  a version marker only).
- Supply-chain CI repair: ignore RUSTSEC-2026-0543 (`chrono` unmaintained)
  in `cargo audit` and `cargo-deny`, tracked in
  docs/RUSTSEC-ADVISORIES.md like the two existing unmaintained-crate
  ignores. The advisory entered the RustSec database the week of
  2026-11-16 and breaks the Security Audit job on main and every open
  PR; it is unmaintained-only (no vulnerability, `patched = []`), and
  chrono reaches the tree non-optionally through rmcp (still true in
  rmcp 3.11.0, 2026-11-17) and schemars, so no dependency change can
  remove it today.
- Claude Code v2.1.323/v2.1.325 (#1827, #1845): CC-PL-021 no longer
  treats `subagentStatusLine` as a key that takes effect (the setting is
  removed; only the deprecated `agent` still applies), CC-PL-017 accepts
  the new `plugin.json` `engines` field, and CC-MP-002 no longer reports
  `npm`/`pip`/`uv`/`cargo`/`github`/`gh` as reserved marketplace names
  (v2.1.323 un-reserved them). The five drifted Claude doc baselines
  (hooks, memory, plugins-reference, skills, sub-agents) refresh to the
  live sentinel hashes; every affected rule's claims were re-verified
  against the live text (33 hook events unchanged, memory limits
  unchanged, skill frontmatter fields unchanged, agent model values
  unchanged).
- Codex CLI rust-v0.168.0/rust-v0.169.0 (#1846): accept the twelve new
  `[features]` flags (`agent_message_board_mcp`,
  `async_compaction_root_only`, `cli_resume_account_check`,
  `command_sessions_world_state`, `daybreak_program_propagation`,
  `gateway_setup_wizard`, `guardian_denial_reconsideration`,
  `guardian_include_additional_context`, `hosted_search_policy`,
  `image_generation_animation`, `mcp_lazy_stdio_startup`, `tui_workspace`)
  and the three new `tui` keys (`collapse_turn_details`, `default_hosts`,
  `sidebar_width_percent`) behind CDX-CFG-011 and CDX-CFG-006, evidence
  repinned to the tagged rust-v0.169.0 schema.
- Advance the 2026-11-15 baselines to the live markers (#1827-#1830,
  #1842, #1844, #1846): Kiro CLI 3.3.0, OpenCode 2 v2.3.0 (provider
  `settings.tls` validates without a rule; the provider settings object
  is open), Antigravity CLI 1.5.9 (settings/plugin schema drift is
  annotation-only), Kimi Code 2.6.2 and Cursor 3.30.14 (baseline-only).
- Batch the 10 open dependabot PRs (#1832-#1841): crate bumps uuid
  1.29.2, jsonschema 0.61.1 (manifest + lockfile), notify 8.2.2,
  toml 1.2.0+spec-1.1.0 and arc-swap 1.9.5, plus pinned-action bumps
  github/codeql-action v4.39.3 (3 uses), softprops/action-gh-release
  v3.0.4, anthropics/claude-code-action v1.0.271, actions/setup-java
  v6.2.0 and taiki-e/install-action v2.90.3, with the
  `.github/workflows/README.md` pin rows refreshed to match. Also
  bump the transitive quinn-proto 0.11.19 and quinn-udp 0.5.16
  (lockfile only) to clear RUSTSEC-2026-0523, RUSTSEC-2026-0524
  and RUSTSEC-2026-0538, which the refreshed advisory database
  raised against reqwest's quinn 0.11.9.
- Accept the nine Codex CLI `[features]` flags added by the tagged
  rust-v0.167.0 through rust-v0.167.2 configuration schemas (CDX-CFG-011,
  #1826): `incremental_tools_legacy_gcp` (the rust-v0.167.2 flat-bool
  opt-out from incremental tool updates on Google Cloud Vertex AI, the
  release's only config change) plus `apps_early_resource_discovery`,
  `code_mode_host_output_truncation`, `gcp_setup_wizard`,
  `incremental_exec_tools`, `incremental_tools_legacy`,
  `interrupt_on_cancel`, `suppress_model_change_announcements` and
  `tui_extensions_statusline`, schema additions the 0.167.0/0.167.1
  release notes never name. Rule evidence repinned to the rust-v0.167.2
  tagged schema; regression covers TOML, JSON and YAML. rust-v0.168.0
  (published 2026-11-13) is left for its own issue and triage.
- Advance the 2026-11-13 baselines (#1825, #1826): Codex CLI
  rust-v0.167.2 and Antigravity CLI 1.5.8 (issue #1825 reported 1.5.6;
  the live installer manifest moved on, and all four published
  Antigravity schemas/docs are byte-identical to the 2026-11-11
  baselines, so it is baseline-only with `last_checked` refreshed).
- Re-vendor the Pi settings and models constraint schemas from v1.5.2
  (#1817, #1818). `models.schema.json` adds the `compat` booleans
  `requiresNonNullAssistantContent` and `requiresToolsWithToolHistory`,
  the `promptCacheKeyMode` enum (`auto`/`enabled`/`disabled`) and
  `supportsMessageThreads`; `settings.schema.json` changes only the
  `cacheWarming` default to `idle`, a global-only setting already flagged
  in project configuration by PI-CFG-003. Pi rule evidence repinned to
  the v1.5.2 tag; no rule semantics change.
- Accept the Kiro CLI 3.2.0 `chat.keybindings.viewDiagram` string setting
  (KR-SET-005/008; opens the newest wide Mermaid diagram on its own
  screen, 2026-11-10 changelog) in the settings table and the
  not-loaded list, with the table and list count tests advanced to 144.
- Advance the 2026-11-11 baselines: Antigravity CLI 1.5.5 (issue #1815
  reported 1.5.4; the live marker moved on; the settings-schema drift is
  annotation-only and the discovery doc still matches AGY-RL-004), Grok
  Code 1.0.77 (hooks stay open-world, so the 1.0.71 `failClosed` flag
  validates; the contract comment is reconciled through 1.0.77), Claude
  Code v2.1.322, Codex CLI rust-v0.167.1, Gemini CLI v0.68.0, Kimi Code
  2.5.3, Kiro CLI 3.2.0 and OpenCode 2 v2.2.7 (all baseline-only).
- Repoint the opencode-rules spec source (#1818): the doc moved
  byte-identical to
  `services/site/src/docs/v1/content/rules.mdx` in anomalyco/opencode;
  the old `packages/web` URL returns 404. Refresh the pi-models,
  pi-settings, antigravity-discovery and antigravity-settings baseline
  hashes after review (#1818).
- Advance the Cursor baseline to 3.29.15. Voice chat with agents
  (2026-11-06) is the only changelog entry published after 2026-11-05 Build
  Live Apps; the Agent SDK (2026-10-20), cloud-agent canvases and
  environments (2026-10-16) and Origin app marketplace (2026-10-13) entries
  predate it, were untriaged on 2026-11-06 and are covered by the 2026-11-09
  triage. None changes a validated config surface.
- Advance the Cursor baseline to 3.29.9 (the 2026-11-05 Build Live Apps
  release changes no validated config surface) and the Kimi Code baseline to
  `@moonshot-ai/kimi-code@2.5.2` (runtime, web and server changes; no
  tool-specific validation exists yet).
- Advance the Claude Code baseline to v2.1.319, Codex CLI to
  rust-v0.167.0, Kiro CLI to 3.1.0, OpenCode 2 to v2.2.6, Antigravity CLI
  to 1.5.3 and Gemini CLI to v0.67.0. Of these, only Kiro 3.1.0
  (compaction hooks) and OpenCode v2.2.6 (`pool`) change a validated
  surface; the rest are baseline-only (see
  knowledge-base/reviews/2026-11-08-release-triage.md).
- Refresh the claude-code-hooks and claude-code-skills spec baseline
  hashes: the 2026-11-08 drift is prose-level; the schemas already cover
  all documented events, matcher lists, handler types and frontmatter
  fields.

### Fixed
- CC-HK-001, CC-HK-003 and CC-HK-021 accept `PreSkillShellCommand` (Claude
  Code v2.1.332). Older pins reject it in settings, hook files, agent and skill
  frontmatter, and exclude it from suggestions and fixes.
- CC-PL-017 and CC-MP-005 accept `optionalDependencies` in plugin manifests
  and marketplace entries (Claude Code v2.1.331); CC-PL-019 checks its
  versions too.
- GRK-SBX-002 reports unknown keys in `sandbox.toml` (root and profiles) as
  errors when grok-code is pinned to 1.0.90 or later or left unpinned: the
  CLI reports them as errors and ignores the whole file ("unknown keys in
  sandbox.toml are reported as errors", CLI 1.0.90).
- CC-AG-019 no longer reports `autoCompactWindow` values above 1,000,000
  as ignored: the sub-agents reference documents "a token count of
  `100000` or more" with no upper bound, so any integer of at least
  100000 is accepted (the plain-integer and string checks are unchanged).
- Rule docs pages for empty-file rules (WS-001, KIRO-004, CDX-AG-001, CLN-001, COP-001) show the empty or whitespace-only file that triggers them instead of a generic "Configuration omitted required fields" placeholder.

## [0.61.0] - 2026-11-04

### Added
- KR-SET-012 (Info): settings marked "classic only" in the Kiro settings reference, and the values that selected Classic (`chat.agentEngine: "v1"`, `chat.ui: "classic"`, `chat.uiMode: "structured"`), have no effect from Kiro CLI 3.0. Not reported when Kiro is pinned to 2.x.

### Fixed
- Accept Pi v1.5.0's default `oauth.clientRegistration: "auto"` (PI-MCP-005 rejected it), report `selfUpdateCommand` in project settings (PI-CFG-003), check the new `extensionChangelogVersions` and `selfUpdateCommand` settings shapes, keep directory auto-discovery for a `pi` object with only metadata, report a non-string `pi.changelogPath` (PI-PKG-001) and cover the legacy host-provided package names (PI-PKG-002).
- Accept Kiro's `evaluate` permission effect in user, workspace and agent scope (KR-PM-003 warned that it was unsupported) and the global `acp.agentEngine` setting (KR-SET-005); treat `app.warnOnElevatedPrivileges` as global, and stop `chat.enableAutoAgentUpgrade` from hiding KR-SET-011 for a whole workspace file.
- Antigravity `rules.json` registries resolve paths the documented way: from the folder that contains `.agents/`, then the repository root, without `~` expansion; a folder entry registers its direct children only; `include_only`/`exclude` match names with or without `.md`. The `_agents/` and `_agent/` folders are recognized. AGY-RL-001..003 previously ran on files Antigravity does not load and skipped some it does.
- CC-PL-020 also reports unbraced `$CLAUDE_PROJECT_DIR` in plugin skill and agent bodies.
- The MCP server's project validation uses the workspace as the project root, as file validation already did; naming a subfolder no longer reports false REF-001 errors for imports written relative to the project root.
- The Spec Drift Sentinel fetches Cursor sources again: cursor.com answers 404 to `.md` URLs requested as `text/markdown`, so sources can now set their own `Accept` header.

### Changed
- Review Claude Code v2.1.316-v2.1.318, Kiro CLI 3.0.0, Pi v1.5.0, Antigravity CLI 1.5.0, Cursor 3.28.7 and the spec drift notice; re-vendor the Pi v1.5.0 settings and models constraints and refresh the changed spec baselines. KR-AG-015's message notes that Kiro 2.37+ rewrites unconverted profiles at the next V3 launch.

## [0.60.3] - 2026-11-02

### Fixed
- Accept Kiro CLI 2.35+/2.36.0 additions: the documented `app.warnOnElevatedPrivileges` boolean setting joins the KR-SET-005 known-key list, and the Kiro-written `approve-for-me` policy preset joins KR-PM-006's valid presets.
- Accept OpenCode 2 v2.2.5's percentage form of `compaction.buffer` (a string such as "20%", from 1% up to but not including 100%) when the file targets OpenCode 2; OpenCode 1 keeps the integer-only contract.

### Changed
- Review Antigravity CLI 1.4.12 (via `agy changelog` and the published schemas, both byte-identical), Kiro 2.35.2 superseded by 2.36.0, OpenCode 2 v2.2.5 and the five changed spec sources from the drift sentinel; refresh all five spec baseline hashes and CC-SK-028's reworded vendor quote. No Claude Code or MCP rule-bearing change was needed.

### Fixed
- Correct the package and editor READMEs: the agnix-core `validate_project_rules` example now compiles, the Zed `.agnix.toml` example uses valid keys, npm and Homebrew are no longer listed as `agnix-lsp` installs, the Zed rule count and the npm and CLI command lists match the binary, and the Neovim link points at `editors/neovim`.

### Changed
- Show the sponsor note as a centered badge in the README.
- Update similar to 3.2.1, rmcp to 3.8.0, tokio to 1.54.1, notify to 8.2.1 and ignore to 0.4.34.
- Refresh CodeQL, Python, Java, Claude Code and installer actions, keeping the workflow pin reference in sync.

### Security
- Clear new npm advisories in the website and VS Code extension dependencies: follow-redirects 1.16.2 (GHSA-mrwp-f3q8-3g9p), joi 17.13.9 (GHSA-4528-x5fx-h6hg), minimatch 11.0.3 (GHSA-g3hv-75wg-m249) and glob 14.0.3 (GHSA-3g3m-2fjr-6pw4).

## [0.60.2] - 2026-10-30

### Fixed
- Accept eight new Codex 0.166 feature keys and seven earlier keys missing from the allowlist, in root and profile configuration across TOML, JSON and YAML.
- Accept OpenCode 2.2.3 managed-policy actions and integration/account resources. Preserve older pinned contracts and normalize legacy policy prefixes for shadow checks.

### Changed
- Review all nine pending tool-release notices and refresh Claude Code, Codex, Antigravity, OpenCode 2 and Kimi Code tracking. Keep already reviewed baselines and retired Amp tracking unchanged.

## [0.60.1] - 2026-10-29

### Fixed
- Recognize OpenCode 2.2.1's `timezone` setting without weakening unknown-key or OpenCode 1 checks. Review Antigravity CLI 1.4.10 and advance both release baselines; replace Antigravity's unavailable release-notes link with its official CLI changelog documentation.

## [0.60.0] - 2026-10-29

### Added
- Add 55 native configuration rules for Pi, Antigravity CLI and Grok Code. Validate settings, MCP, hooks, plugins, agents, rules and tool-specific resources from pinned primary contracts. The catalog now contains 757 rules across 66 validators.
- Discover Pi packages and declared prompts/themes/skills, custom user directories, Antigravity rule registries and bundled schema IDs. Editor buffers use their current metadata. Add CLI targets, config schema fields, editor settings and playground selectors.
- Track Antigravity installer manifests and Grok Build release feeds. Monitor Pi schemas and Antigravity/Grok specifications under their assigned A/B tiers.

### Fixed
- Translate every new Pi, Antigravity and Grok diagnostic and suggestion into Spanish and Chinese. Keep explicit foreign plugin ownership when filtering validation to Antigravity or Grok.
- Accept Codex 0.165 feature flags, Kiro's documented `chat.workflowLaunch` setting, and Gemini CLI 0.66 skill delimiter whitespace. Resolve Gemini-owned skills without applying Claude-only checks.
- Detect Kiro patch releases and Devin Desktop stable versions from their canonical changelog structures. Release-watch source failures now fail the poll and prevent partial baseline suggestions.
- **Skill validation** ignores gitignored payloads and nested dependency directories when checking the upload size (AS-015), explains exact version pins (AS-024), names nested legacy commands correctly during migration (CC-SK-027), and limits injected-command control-character findings to the commands themselves (CC-SK-028). Thanks to @izkreny for the reproductions in #1738.

### Changed
- Rust API migration: exhaustive `FileType` matches must handle eight new native variants, and `TargetTool` matches must handle Pi, Antigravity and GrokCode. Struct literals for `RuleConfig` and `ToolVersions` need the new optional tool fields or `..Default::default()`. Serialized configuration remains backward compatible.
- Set the support roster to S: Claude Code and Codex CLI; A: Kiro, OpenCode and Pi; B: Antigravity and Grok Code; C: Muse Code and Kimi Code; D maintenance: Copilot, Cline, Cursor and legacy Gemini CLI. Drop Continue, Aider, Amazon Q, Tabnine, Codeium, Devin/Windsurf and Amp from active support. Start Pi and current Kimi Code release tracking; label new tool validators as pending. Preserve shipped Amp/Windsurf checks as legacy compatibility and move D-tier specification monitoring to monthly maintenance.
- Review all twelve release markers: Claude Code 2.1.312, Codex 0.165.0, OpenCode 1.19.5 and 2.2.0, Kiro 2.34.2, Copilot 0.43.0, Cline 4.1.26, Cursor 3.27.22, Amp personal self-hosted orbs, Gemini CLI 0.66.0, Devin Desktop 3.11.228 and the unchanged Agent Skills spec commit. Baseline-only advances add no new validation constraints for Claude Code, OpenCode 1, Cline, Amp and Devin Desktop. Roo Code remains retired.
- Review Claude Code v2.1.310-v2.1.311, OpenCode 2 v2.2.0, Cursor 3.27.22 and the 18 changed specification sources from #1733. Refresh reviewed baselines; existing validators accept the new OpenCode model types, prompt-cache TTL settings and experimental media storage.
- Remove the unused GitHub project-board automation and its action pin reference.
- The OpenCode reference in `knowledge-base/agent-docs/` no longer lists the retired agentsys `/ship` command.

### Security
- Reject excessively nested strict JSON and JSONC before recursive span construction. Keep native schema validation offline and leave command references unevaluated.
- Remove the docs site's unused SVGR/deepmerge dependency chain (GHSA-gcqx-w48m-w2h4). Register the existing docs, pages, sitemap, debug and classic theme plugins directly instead of installing the full preset.
- Patch the VS Code publishing/test dependency graph with MSAL Node 7.1.1 and serialize-javascript 7.1.4. Scope the MSAL override to Azure Identity and require serializer 7.1.3 or newer in both npm projects. The extension runtime bundle is unchanged.
- Audit both website and VS Code lockfiles in CI, including development dependencies and low-severity advisories.

## [0.59.3] - 2026-10-24

### Fixed
- **MCP** updates rmcp to 3.6.0: accept integral floating-point request IDs, reject conflicting JSON-RPC request/response fields, and recover after incoming lines exceed the SDK's 16 MiB framing limit. Real stdio integration checks cover handshake, tools, exact frame boundaries, recovery and EOF shutdown.

### Security
- Update the website's development/build dependencies to body-parser 1.20.9, fast-uri 3.1.9 and launch-editor 2.14.2 for their current advisories. The published documentation remains a static site.

### Changed
- Update uuid to 1.29.0, arc-swap to 1.9.3 and the proptest test dependency to 1.12.0.
- Upgrade Docusaurus to 3.10.2 and remove the legacy gray-matter/argparse/sprintf-js dependency chain. The original sprintf-js advisory was withdrawn; this part is dependency maintenance.
- Refresh five GitHub Actions dependencies and synchronize the workflow pin reference. Local preflight and CI now check every SHA-pinned action against the table, while retaining the shared-SHA requirement for CodeQL.

## [0.59.2] - 2026-10-24

### Fixed
- **JetBrains** keeps `SKILL.md` on the native Markdown file type so the Markdown editor and preview remain available. The agnix icon and filename-based LSP support are preserved. (#1700)
- **CC-HK-025** accepts the documented `plugin_notification` Notification matcher, including exact alternatives, without suppressing unknown matcher warnings.
- Codex `[tui]` configuration accepts `presets`, the rust-v0.164.0 `/presets` input slots, instead of warning about an unknown key.
- **CDX-HK-005** accepts the rust-v0.164.0 `PreModelRequest` and `PostModelRequest` hook events. They are observation-only: matchers are not compiled and `additionalContext` is not interpreted, so they stay out of the matcher and context event sets.
- OpenCode project detection stops at the Git worktree root, including linked worktrees, so enclosing configuration does not add unrelated instruction or skill diagnostics. Root-local configuration still applies to nested files. (#1724)

### Changed
- Review Codex CLI rust-v0.164.0 against the rust-v0.163.0 tagged `config.schema.json`. Beyond the two fixes above, the new MCP OAuth fields, plugin provisioning metadata and `permissions.network` mitm v2 options live one level below the surfaces agnix key-checks; no other validation change. Baseline rust-v0.164.0.
- Review Gemini CLI v0.65.0 (#1702): fixes plus custom OTLP telemetry headers nested under the already-known `telemetry` object; no top-level `.gemini/settings.json` additions. Baseline-only advance.
- Baseline-only advances after release-notes review: Claude Code v2.1.309 (fixes only), Cline v4.1.25 (cloud sessions and model catalog), Cursor 3.27.12 (version marker only), Kiro CLI 2.33.1 (workspace trust stores per-workspace state under `~/.kiro/workspace-roots`; the permissions files are unchanged), OpenCode v1.19.4 (Bun runtime security bump), OpenCode 2 v2.1.4 (`experimental.background_compaction` and `experimental.location_idle_timeout`, accepted by the open experimental object) and Amp `self-hosted-orbs` (new `amp orb provider` command).
- Review Claude Code v2.1.304 against v2.1.299 release notes; no new validation constraints. Session-wide skill-hook budgets and mod API changes are runtime behavior, not new per-file schema rules.
- Review OpenCode 2 v2.1.0 against the v2.0.32 tagged config schemas; no new validation constraints. The new `experimental.todo` option is already accepted.
- Review Kiro CLI 2.32.0; no new validation constraints. Official workflow authoring docs assign Powers/MCP access to agents, not new step fields.
- Review Cursor 3.26.13 alert against live stable marker 3.27.6 and current official references; no new validation constraints. No per-patch schema diff is published.
- Refresh the five reviewed Claude spec baselines with current source hashes; see [the source-backed review](knowledge-base/reviews/2026-10-22-tool-spec-triage.md) for scope and remaining gaps.

## [0.59.1] - 2026-10-23

### Security
- Update Tokio to 1.53.3 for the AsyncFd I/O-safety advisory (RUSTSEC-2026-0386).
- Update rustls-webpki to 0.103.16 and webpki-root-certs to 1.0.10 to reject distrusted emSign certificate chains (RUSTSEC-2026-0382, RUSTSEC-2026-0383).
- Update the website's follow-redirects lockfile to 1.16.1 (GHSA-q3jh-wrc6-jgq8, GHSA-8r9p-f939-6h3c).

### Fixed
- **PE-006** checks native AGENTS.md when Claude Code is explicitly selected, including mixed-tool runs. Unscoped shared files retain their existing checks. The warning identifies Claude prompting guidance. (#1705)
- Windows rooted paths in OpenCode instructions and Gemini extension commands follow Node path semantics. Path-sensitive tests use native locations and separator-independent comparisons.
- **CC-AG-003** follows the current sub-agents reference. A subagent `model` is `sonnet`, `opus`, `haiku`, `fable`, a `claude-*` model ID, or `inherit`. `default`, `best`, `opusplan`, `sonnet[1m]`, and `opus[1m]` stay valid on skills and are rejected on subagents.

### Changed
- Update serde_json, schemars and toml, and refresh the Claude Code, setup-node and download-artifact action pins with their documentation.
- Cursor release baseline is 3.25.9. The stable endpoint returned a version marker only. The public changelog since 3.24.18 does not change rules, hooks, or MCP schema.

## [0.59.0] - 2026-10-17

### Migration
- **Roo Code support is removed** (Roo Code shut down on 2026-05-15): ROO-001 to ROO-006 and RC-SK-001 are retired, `.roo/` files get only the generic checks, `rules.roo_code` is a deprecated no-op, and `tools = ["roo-code"]` only warns. Remove those IDs and settings from your config.
- Remove the rule IDs retired in this release from `disabled_rules`, severity overrides and explicit rule lists: AGM-003, AGM-005, CC-AG-013, CC-HK-017, CC-MEM-007, CC-MEM-009, CC-OS-005, CC-SET-014, CC-SET-015, CC-SET-021, CC-SET-024, CC-SET-032, CDX-001, CDX-002, CDX-003, CDX-AG-004, CDX-AG-007, CDX-CFG-013, CL-SK-002, CL-SK-003, COP-022, COP-023, COP-024, COP-026, GM-007, KIRO-012, KIRO-013, KIRO-014, KR-AG-007, KR-HK-007, KR-HK-008, KR-PW-005, MCP-025, MCP-026, OC-AGM-001, OC-CFG-003, OC-PM-001, PE-001, PE-003, RC-SK-001, ROO-001, ROO-002, ROO-003, ROO-004, ROO-005, ROO-006, XP-007, XP-009. agnix warns about each one and names its replacement where there is one (see the Removed section and `knowledge-base/removed-rules.json`).
- Kiro: CLI settings are validated in `.kiro/settings/cli.json` and `~/.kiro/settings/cli.json`, where Kiro reads them; `.kiro/settings.json` is not a Kiro CLI file (KIRO-026 reports Kiro keys left there). KR-SET-001 to KR-SET-003 are now warnings, and their fixes require `--fix-unsafe`.
- Kiro: `[tool_versions] kiro = "2.x"` or `"3.x"` pins the agent engine the Kiro rules check against. Unpinned, each file is checked against the engines its own fields target, so some findings move between errors and warnings.
- Kiro: the `kiro_steering` toggle now covers every Kiro rule except agent profiles (`kiro_agents`: KR-AG-*, KR-HK-005, KR-HK-006) and skills (`skills`), including KR-SET-*, KR-HK-007 to KR-HK-030, KR-WF-* and KR-IGN-*, which previously ignored both toggles.
- Kiro: in permission files, an unknown capability now skips only that rule, as Kiro does, so other problems in the same rule are reported as warnings instead of errors.
- `--target <tool>` and a specific `target` in `.agnix.toml` now select only that tool's rules plus the generic ones, exactly like `tools = ["<tool>"]`. Before, they only disabled CC-* rules, so `--target cursor` still ran Codex, Copilot and Kiro rules. Without `--target`, the CLI keeps the config file's `target` instead of resetting it to `generic`.
- The CLI now finds `.agnix.toml` in the target's parent directories, up to the repository root, so a project's config applies wherever agnix runs from. Previously it looked only in the target directory and the working directory.

### Added
- **Kiro CLI V2 and V3 engines**. `[tool_versions] kiro` pins an engine (2.x selects V2, 3.x or later V3); unpinned, each Kiro file is checked against the engines its own fields target. A condition that makes every targeted engine skip the file is an error, one that affects only one engine is a warning that names it, and findings point at the offending key or value.
- **Kiro file detection**. Kiro files are detected where each engine loads them: agents (V2 top-level JSON, V3 recursive JSON and Markdown, the `.amazonq/cli-agents` fallback), standalone hooks, steering, `.kiro/settings/cli.json`, permissions in YAML or JSON plus `managed-settings.json`, and powers, including published POWER.md trees, Agent Plugins `plugin.json`, power `mcp.json` and power steering. KIRO-026 reports files in Kiro locations that Kiro never loads, such as `agent.JSON`, `permissions.yml`, `.kiro/mcp.json` or nested hook files.
- **Kiro agents** (KR-AG-016 to KR-AG-030): invalid JSON or JSONC, bad Markdown frontmatter, wrong field types and duplicate fields, a missing `name` for CLI 2.x, non-agent JSON in `.kiro/agents`, unloadable `file://` prompts, reserved or duplicate agent ids, invalid inline MCP servers, tool names that select or trust nothing, CLI 2.x and V3 hook matcher, timeout and field mistakes, agents CLI 2.x does not load, overly broad resource globs and sub-agent descriptions.
- **Kiro hooks** (KR-HK-015 to KR-HK-030): legacy hooks saved as `.json`, v1 documents saved as `.kiro.hook`, invalid `description`, `matcher`, `enabled` and `timeout` values, malformed `confirm` blocks, matchers that are not valid regular expressions or that name CLI 2.x or Claude Code tools, matchers on triggers that ignore them, misplaced fields Kiro drops, placeholders Kiro does not provide, SessionEnd agent actions and Manual hooks, invalid legacy hook JSON, tool and file hooks that match everything, unanchored regex matchers and file names that are not kebab-case. Agent-embedded hooks get the matcher checks too.
- **Kiro steering, skills and powers**: KIRO-015 (frontmatter Kiro cannot read), KIRO-016 and KIRO-017 (AGENTS.md over the V3 50,000-character truncation, and steering frontmatter in AGENTS.md), KIRO-018 and KR-SK-002 (vague activation descriptions), KR-PW-009 to KR-PW-018 (Agent Plugins `plugin.json` powers, including skipped plugin skills and a POWER.md Kiro ignores next to plugin.json) and KR-PW-019 (POWER.md is the legacy power format).
- **Kiro MCP, CLI settings and permissions**: KR-MCP-007 to KR-MCP-015 (field types per engine, plain http to remote hosts, variables Kiro does not expand, unknown fields, command plus url, the Agent Plugins power `mcp.json` including its `$schema` version, `autoApprove: ["*"]`), KR-SET-004 to KR-SET-011 (`cli.json` parse failures, unknown, misplaced and nested keys, value types and documented values for all 140 settings, duplicate keys and global-only keys) and KR-PM-005 to KR-PM-012 (Kiro's strict policy parser: unknown rule keys, presets, patterns with no effect, empty match lists, unrestricted write allows, unsupported glob syntax, shadowed sandbox_network denies and files Kiro does not read).
- **Kiro workflows and ignore files**: KR-WF-001 to KR-WF-009 validate workflow recipes (schema, step-count, depth and unique-id limits, repeat caps, suffix conflicts, interactive steps in parallel, stop conditions, template references, watch handlers and loop stop files), and KR-IGN-001 reports `.kiroignore` negations that cannot re-include a file under an excluded directory.
- **Kiro rule reachability test**. Every Kiro rule must fire through the full pipeline (detection, registry, validator) on a fixture, with one minimal fixture project for each rule no fixture triggered before.
- **Copilot** (COP-028 to COP-039, CP-SK-002): MCP secrets in custom agents without the `COPILOT_MCP_` prefix, ignored `copilot-setup-steps` job keys and timeouts over 59 minutes, `@` references the Copilot CLI does not load, hook constraints (https URLs, prompt hooks only on `sessionStart`, command combinations, matcher regexes), legacy `.chatmode.md` files, invalid agent file names, agent MCP servers without a `tools` list, unsupported MCP features, PowerShell-only or missing hook scripts, literal secrets in hooks, external links in code review instructions, plugin manifest constraints, and skills that pre-approve shell access. Hooks are detected in any `.github/hooks/*.json` and in Copilot settings files, agents in plain `.md` files and subfolders of `.github/agents/`, and plugin manifests are validated.
- **Cursor** (CUR-021 to CUR-040): Cursor CLI config (`.cursor/cli.json`, `~/.cursor/cli-config.json`), `permissions.json`, plugin and marketplace manifests, `.cursorignore`, skills and `mcp.json` are validated: rules over 500 lines, hook paths relative to the wrong base, legacy `globs` in skills, MCP fields the transport does not support, wildcard allow entries, global settings in a project `cli.json`, ignored permission entries, subagents without a description or over 2,000 words, invalid plugin manifests, literal secrets in `environment.json`, `beforeMCPExecution` hooks without `failClosed`, hooks cloud agents do not run, ineffective `.cursorignore` negations, 50 or more subagents, long code blocks in rules, long-running `install` processes, invalid CLI config and the plugin submission checklist.
- **Cline** (CLN-010 to CLN-016, CL-SK-004): frontmatter Cline cannot parse (with a hint to quote globs that start with `*`), `paths` entries that make Cline drop the condition, hook files the VS Code extension cannot run, `.clineignore` removal notes, literal secrets in rules and workflows, `paths` patterns that never match, remote MCP servers without `type` (which default to legacy SSE), and skills without instructions. Workflows and hooks in `.cline/` are validated, as are `.clineignore` and `cline_mcp_settings.json`.
- **Claude Code memory** (CC-MEM-015 to CC-MEM-021): always-loaded instructions over 400 lines in total (an agnix heuristic), MEMORY.md content past the 200-line or 25 KB load limit, emphasis overuse, a CLAUDE.md that tells Claude to read AGENTS.md instead of importing it, quoted or space-split @imports, CLAUDE.local.md and `.claude/settings.local.json` not gitignored, and long directory trees or file listings in CLAUDE.md.
- **Claude Code settings** (CC-SET-034 to CC-SET-040, CC-OS-007): keys ignored at the file's scope (from the settings reference's Scope column), permission rules that never take effect, broad code-execution allow rules, sandbox-weakening keys in shared project settings, `.claudeignore` (Claude Code does not read it), secret files no deny rule protects, relative `claudeMdExcludes` patterns and non-absolute `autoMemoryDirectory` values, and `outputStyle` values with the wrong case.
- **Claude Code hooks** (CC-HK-029 to CC-HK-035): invalid or ineffective `onFailure`, unquoted path placeholders in shell-form commands, exec-form commands with embedded arguments, PowerShell placeholders that are not expanded, MCP matchers without a wildcard, plugin hooks that name their own MCP server by its bare key, and broad PermissionRequest matchers. Hooks in agent and skill frontmatter get the handler checks too.
- **Claude Code subagents** (CC-AG-021 to CC-AG-024): descriptions over the startup budget, subagents that inherit every tool (info), duplicate names, and `disallowedTools` specifiers that remove the whole tool.
- **Claude Code skills** (CC-SK-024, CC-SK-025, CC-SK-027, CC-SK-028, CC-SK-030 to CC-SK-034): skills without a description, the skill listing budget, legacy `.claude/commands` files (a migrate note), injected `!` commands that do not run, reserved words or XML tags that block upload, descriptions not in the third person, vague names, and long reference files without a table of contents.
- **Claude Code plugins and marketplaces** (CC-PL-018 to CC-PL-023, CC-MP-001 to CC-MP-005): reserved plugin names, dependency semver ranges, unbraced plugin variables, ignored plugin settings keys, monitor `user_config`, strict manifest objects, and `.claude-plugin/marketplace.json` validation.
- **Claude Code MCP** (CC-MCP-001 to CC-MCP-005): credential variables Claude Code reads as empty, `${CLAUDE_PROJECT_DIR}` without a default, truncated tool descriptions, and the former MCP-025 (`alwaysLoad`) and MCP-026 (reserved server names), which now run only on Claude Code MCP files.
- **Codex**: hooks in `.codex/hooks.json`, inline `[hooks]` and plugin `hooks/hooks.json` (CDX-HK-000 to CDX-HK-005), custom agents in `.codex/agents/*.toml` (CDX-SUB-001 to CDX-SUB-003), `.codex/rules/*.rules` files (CDX-RL-001, CDX-RL-002), deprecated custom prompts (CDX-DEP-001), new config, requirements and plugin checks (CDX-CFG-031 to CDX-CFG-035, CDX-REQ-002 to CDX-REQ-004, CDX-PL-017 to CDX-PL-019), AGENTS.md checks with Codex-specific fixes (CDX-AG-008 to CDX-AG-010), and skill checks (CX-SK-004, CX-SK-006, CX-SK-007).
- **OpenCode 1 and 2**: each file is checked against the OpenCode release lines it targets. `[tool_versions] opencode` pins one; unpinned, OpenCode 2 fields select OpenCode 2 and other files are checked against both, so documented OpenCode 1 config gets no errors. Markdown agents, commands, custom tools and plugins have their own file types (Claude subagent rules no longer run on OpenCode agents). New rules: OC-CFG-015, OC-CFG-017 to OC-CFG-022, OC-AG-010, OC-AG-011, OC-PM-003 to OC-PM-007, OC-POL-001, OC-CMD-001 to OC-CMD-003, OC-DEP-008, OC-DEP-009, OC-AGM-003, OC-SK-002 and OC-TOOL-001.
- **Per-rule tool gating**. A rule whose evidence names one tool runs only when that tool is in scope (`tools` or `--target`), so AGM-003 (Windsurf), AS-009 (Codex), AS-015, PE-002 and PE-006 (Claude Code) no longer run for other tools.
- **Gemini CLI** (GM-011, GM-013 to GM-028, GM-CMD-001 to GM-CMD-003, GM-AG-002 to GM-AG-006): custom commands and policy files have their own file types; MCP settings and agent frontmatter are validated. Extension `hooks/hooks.json` and `agents/*.md` (under `.gemini/extensions/` or next to a `gemini-extension.json`) are linted as Gemini files, not as Claude hooks or subagents.
- **Amp** (AMP-005 to AMP-008, AMP-010, AMP-SK-002, AMP-SK-003): settings are validated against Amp's schema and detected in `settings.jsonc`, user and managed settings; skill `mcp.json` files have their own file type; skills masked by an `.agents/skills` copy and skills too deep to be discovered are reported.
- **Windsurf / Devin Desktop** (WS-005 to WS-011, WS-HK-001 to WS-HK-005): `.devin/rules` and `.devin/workflows`, global workflows, `global_rules.md` and Cascade `hooks.json` at workspace, user and system paths are validated, next to the legacy `.windsurf/` layout.
- **AGENTS.md** (AGM-007 to AGM-009): a root AGENTS.md next to a build manifest that names no build or test command, a legacy `AGENT.md`, and nested AGENTS.md files without a root file.
- **Agent Skills** (AS-020 to AS-027, XP-SK-003, XP-SK-004): descriptions without a trigger, bodies over 5,000 tokens, interactive scripts, bundled files the skill never mentions, unpinned runners, duplicate skill names, generic pointers, TODO placeholders, literal secrets and backslash paths.
- **MCP** (MCP-027 to MCP-033): server and tool hygiene checks, and MCP server checks on the configs of OpenCode, Gemini CLI, Amp, Codex and Copilot, including VS Code `servers` maps and JSONC.
- CC-SK-023 warns when a Claude Code skill without `argument-hint` or `arguments` has an unescaped `$N` inside code. Claude Code substitutes `$N` in code blocks too, so `awk '{print $1}'` receives the second skill argument whenever the skill is invoked with two or more arguments. Escape it as `\$1`.
- XP-SK-002 reports hardcoded user-home paths in skills owned by clients other than Claude Code, using the same scan as CC-SK-021. The Agent Skills spec asks for paths relative to the skill root.

### Removed
- Retire KIRO-012 (never emitted), KIRO-013 (replaced by KIRO-015), KIRO-014 (no documented heading requirement), KR-PW-005 (POWER.md step sections are not documented), KR-HK-007 (replaced by KR-HK-017 and KR-HK-026), KR-HK-008 (never implemented) and KR-AG-007 (Kiro has no @agent mention syntax; replaced by KR-AG-006).
- Retire CDX-AG-004: its 100,000-byte AGENTS.md limit had no source. XP-007 checks AGENTS.md against Codex's documented 32 KiB `project_doc_max_bytes` default, and XP-009 checks the combined chain.
- Retire COP-022 and COP-023 (duplicates of AS-002 to AS-005), COP-024 (CP-SK-001 owns the Copilot skill field list), COP-026 (duplicate of MCP-012) and CL-SK-002 and CL-SK-003 (unreachable; AS-002 and AS-003 report missing skill names and descriptions).
- Retire CC-MEM-007 and PE-003 (they pushed for stronger wording, which Anthropic now advises against; CC-MEM-017 reports emphasis overuse), CC-MEM-009 (unsourced 1,500-token budget; CC-MEM-014 covers size), PE-001 (no vendor documents the lost-in-the-middle heuristic), CC-OS-005 (no documented name length limit) and CC-SET-014, CC-SET-015, CC-SET-021, CC-SET-024 and CC-SET-032 (folded into CC-SET-034).
- Retire CC-HK-017 (`$ARGUMENTS` is optional; Claude Code appends the hook input when it is absent), CC-AG-013 (no documented naming format; CC-AG-005 still reports unresolved skills) and MCP-025 and MCP-026 (moved to CC-MCP-004 and CC-MCP-005).
- Retire CDX-001 and CDX-002 (keys of the retired TypeScript Codex CLI; CDX-004 reports them), CDX-003 (committing nested AGENTS.override.md files is the documented team pattern), CDX-AG-007 (never ran), CDX-CFG-013 (no such Codex field), OC-CFG-003 (duplicate of OC-004), OC-PM-001 (duplicate of OC-008) and OC-AGM-001 (no OpenCode source).
- Retire AGM-005 (XP-001 reports the same features), XP-007 and XP-009 (replaced by the Codex rules CDX-AG-009 and CDX-AG-010, which reported the same files a second time) and RC-SK-001 (Roo Code shut down on 2026-05-15).
- Retire GM-007 (Gemini imports are `@path`, not `@import`; REF-001 checks them).
- Retire AGM-003: WS-011 reports Windsurf's 12,000-character AGENTS.md limit, only in projects that use Devin Desktop.

### Fixed
- **Kiro agents**. KR-AG-003 understands Kiro tool selectors (`*`, `@builtin`, `@server`, globs and aliases) and was wrong on 264 of 266 real findings before; KR-AG-004 flags only Claude Code model aliases and wrong types instead of a stale model list; KR-AG-009 accepts `"prompt": null`; KR-AG-012 checks the original tool name; KR-AG-005 reports only referenced MCP servers CLI 2.x will not load; KR-AG-001 knows the per-engine field lists; KR-AG-014 and KR-AG-015 follow V3 load behavior, and KR-AG-015 offers an unsafe removal of empty trust fields; KR-AG-006 checks documented sub-agent access. On real configs, agnix no longer errors on any agent file kiro-cli 2.x accepts, and with 2.x pinned it errors on every file kiro-cli rejects.
- **Kiro hooks**. Type errors in V3 hook files are reported at the offending value instead of as one "not valid JSON" that hid every other check; KR-HK-011 is an error because Kiro skips the file; KR-HK-012 and KR-HK-014 follow the engine's trigger aliases and reject `AgentSpawn`; KR-HK-013 drops its 3,600-second ceiling; KR-HK-010 no longer flags words containing `sk-` or environment references, and now also checks `action.command` and `confirm.confirmCommand` in `.kiro/hooks/*.json` (it covered only legacy `.kiro.hook` files); KR-HK-001 lists the documented IDE events; KR-HK-004 asks for `when.patterns`; KR-HK-005 and KR-HK-006 cover object and array agent hooks; KR-HK-009 is an info note.
- **Kiro steering, skills and powers**. The KR-SK-001 autofix no longer corrupts skill YAML: it moves single-line fields under `metadata` (safe for plain data), deletes other values whole only in unsafe mode, and is offered only when the result re-parses. Kiro skills no longer get a duplicate XP-SK-001, and KR-SK-001 reports `allowed-tools`. KIRO-003 accepts the documented `fileMatchPattern` array and brace forms; KIRO-002 no longer requires `name` for `auto` steering; KIRO-001's fix edits only the top-level value and is unsafe; KIRO-006 and KR-PW-008 no longer treat identifiers in code samples as secrets; KIRO-010 and KIRO-011 follow the documented defaults and count characters; POWER.md checks follow what Kiro reads, and no message prints a raw placeholder.
- **Kiro MCP, settings and permissions**. KR-MCP-002 no longer flags paths, variable references or placeholders and also checks headers and args; KR-MCP-003 reports a command that includes its arguments; KR-MCP-004 follows Kiro's https-or-localhost rule; KR-MCP-005 reports a duplicate server name; KR-MCP-006 checks clientMetadataUrl; MCP type errors no longer hide other checks; MCP-009 no longer flags url-only servers in Kiro power `mcp.json`; the KR-SET fixes edit only the exact top-level value and never leave unparseable JSON; the shared secret check ignores `$VAR`, `%VAR%`, placeholders and file paths.
- **Claude Code rules on Kiro files**. No @-import (REF-001) findings on Kiro agents, hooks, steering or power steering, no XP-003 on POWER.md and no Claude hook rules on `.kiro` settings files; Kiro files get Kiro-specific editor completions; the Kiro skill client is detected case-insensitively and includes skills bundled in powers.
- **Copilot**. COP-006 uses Copilot's guidance of about 1,000 lines instead of an unsourced 4,000-character limit; COP-002 treats a missing `applyTo` as a warning (info when a description exists), since VS Code documents it as optional; COP-004 accepts `name`; COP-007 skips `target: vscode` agents; COP-012 no longer reports `model`; COP-015 knows the built-in `ask`, `agent` and `plan` agents; COP-017 follows the 14 documented hook events with an optional `type`; COP-018 requires the `copilot-setup-steps` job and accepts Windows, larger and self-hosted runners; COP-005 still accepts `coding-agent`; autofixes remove exactly the offending key.
- **Cursor**. CUR-005 removes whole entries and re-parses the result; CUR-006 is a low-severity migrate note that says Cline still reads `.cursorrules`; CUR-009 is renamed "Rule Applied Only When Mentioned"; every CUR rule cites the current Cursor docs.
- **Cline**. Files under `.clinerules/skills/` are no longer linted as rules (CLN-001 and CLN-003 false positives); CLN-009 follows Cline's hook event table, accepts `TaskError` and `SessionShutdown`, warns on `PreCompact` and skips helper files; CLN-003 accepts `name`, `disabled` and `enabled`; CLN-006 reports only unknown or wrongly typed workflow keys; a wrongly typed frontmatter value no longer hides the other checks.
- **Claude Code rules on other tools' files**. Claude memory rules no longer run on Cursor rules, and prompt rules no longer run on GEMINI.md (Gemini advises negative constraints, the opposite of PE-006). PE rules run per file type, where the vendor documents the advice: all of them on Claude files, PE-004 and PE-005 on AGENTS.md, PE-004 on Cursor rules.
- **Claude Code memory and prompts**. CC-MEM-014 counts every line and also checks `.claude/rules/` files and @-imports over 200 lines; CC-MEM-011 accepts comma-separated `paths` and escaped brackets; PE-005 matches "write clean code", no longer flags vendor-endorsed advice such as "be concise", and its fix is unsafe; PE-004 reports only instruction lines; PE-006 accepts rules that give a reason or an alternative; XML-001 to XML-003 are warnings.
- **Claude Code settings**. Type checks on keys ignored at the file's scope report CC-SET-034 instead of a type error; CC-SET-016 ("File Path Rule Never Consulted") covers MultiEdit and is an error in `deny` and `ask`.
- **Claude Code hooks, subagents, skills and plugins**. CC-HK-009 is a MEDIUM warning and no longer flags `|| true` or `2>/dev/null`; CC-HK-010 covers only the SessionEnd timeout budget (no more "no timeout" warnings); CC-HK-021 errors on `if` for non-tool events; CC-HK-025 reports tool names that match a built-in only when case is ignored; `.vscode/settings.json` gets no hook rules; Gemini extension and Codex plugin `hooks/hooks.json` files get no CC-HK rules; CC-AG-005 resolves a plugin agent's skills in the plugin and knows the 32-skill preload limit; a README in an agents directory is an info note, not an error; CC-AG-019 checks the `autoCompactWindow` range; CC-SK-006 is MEDIUM and matches whole name segments; CC-PL-007 checks entry types and paths; CC-PL-010 errors on a homepage that does not parse as a URL; CC-PL-014 checks plugin agent files; the CC-AG-001 autofix is unsafe.
- **Codex**. CDX-CFG-007 warns on any full-access posture, including `default_permissions = ":danger-full-access"`; CDX-APP-001 accepts `writes` and also checks MCP servers; CDX-APP-003 warns on the removed `profile` selector and `[profiles]` table; CDX-PL-014 checks every package field and the 4,000-character description cap (missing fields are info, since Codex enforces them only on upload); CDX-CFG-026 checks `permissions.<name>.network`; CDX-AG-003 uses its own list of vague Codex instructions instead of the Claude list.
- **OpenCode**. OC-003 accepts JSONC with trailing commas and points at the key or value; OC-004 knows the OpenCode 2 schema; OC-002 accepts `~/` and absolute paths and resolves relative paths from the project root; OC-007 skips built-in agents; OC-CFG-001 accepts `#variant` and the object form; OC-CFG-005 is a warning and covers MCP headers, environment and OAuth secrets; OC-CFG-012 checks the documented OAuth member sets; OC-AGM-002 runs only in OpenCode projects and matches the real `AIza` key prefix; rename fixes are unsafe.
- **AGENTS.md and cross-platform rules**. AGM-001 is a warning and follows CommonMark fences; AGM-002 asks for headings only above 50 non-blank lines; AGM-003 counts characters and runs only for Windsurf; AGM-004 checks root files only; XP-001 skips `@path` when every selected tool expands it; XP-002 checks only skipped heading levels; XP-003 reports only hard-coded home directories (1,080 findings on tool directories in a 17-tree corpus are gone); XP-006 no longer counts `.opencode/` or non-Markdown Copilot files; XP-008 reports only `@`-imports Cursor does not inline.
- **Skills**. Per-client field lists follow each vendor (Cursor `paths`, `icon`, `color`, `globs`; Cline `disabled`, `enabled`; Copilot `argument-hint`, `user-invocable`, `disable-model-invocation`, `context`; OpenCode `disable-model-invocation`; Amp `mcpServers`, `builtin-tools`); fixes move a field under `metadata` or delete it only as an unsafe fix and re-parse the result; `.agents/skills` follows the configured tools; AS-013 follows reference chains instead of directory depth; AS-016 accepts list-form `argument-hint` and non-string metadata for Claude Code and Kiro; with `[tool_versions] opencode = "2.x"`, AS-004 to AS-006, AS-008 and AS-017 are warnings for OpenCode skills.
- **MCP**. MCP-006 reports only unknown annotation keys; MCP-009 explains a missing `type` and treats url-only entries in Codex plugins as remote; MCP-011 knows each client's transport types; MCP-012, MCP-013 and MCP-017 are MEDIUM; MCP-018 covers more reference syntaxes, headers and URLs; REF-001 accepts Gemini's absolute and `@../` imports; REF-003 is info.
- **Plugin manifests**. CC-PL-001 no longer reports GitHub Copilot or Agent Plugins manifests at the plugin root (including Copilot's legacy format without `$schema`); it is still an error for a Claude Code manifest outside `.claude-plugin/` and a warning when the reader is unclear. MCP server checks (and CC-MCP-001 and CC-MCP-004 for Claude Code) now run on servers declared inline in a plugin manifest's `mcpServers`, for Claude Code, legacy Copilot and Cursor manifests.
- **Copilot plugin manifests**. COP-019, COP-020 and COP-039 also check a root `plugin.json` that GitHub Copilot reads (when `tools` includes Copilot, or the manifest is an Agent Plugins or Copilot manifest; skipped when `.plugin/plugin.json` exists, which Copilot reads first) and `.claude-plugin/plugin.json` when `tools` includes Copilot and no earlier Copilot location exists, so unscoped runs add no Copilot findings to Claude Code plugins. COP-019 warns when a plugin uses the Agent Plugins layout (`com.github.copilot/` or an Agent Plugins `mcp.json`) without an Agent Plugins `$schema` in `plugin.json`, because Copilot then loads it as a legacy plugin and ignores those components.
- **Each problem is reported once**. XP-SK-001 leaves fields to the per-client skill rules and CC-SK-017; CC-SK-024 leaves missing descriptions to AS-003; OC-AGM-002 leaves secrets to CDX-AG-002 on the same line; OC-CFG-005, CDX-CFG-010 and CDX-PL-019 leave MCP secrets to MCP-018 and MCP-028; COP-035's SSE check leaves `type: "sse"` to MCP-012; MCP-009 leaves empty entries to MCP-024; CDX-AG-010 leaves a single oversized file to CDX-AG-009; crossed XML tags get XML-002 only; CC-PL-004 leaves a blank plugin name to CC-PL-005. The deferring rule still reports when the owner rule is disabled. On a 17-tree corpus this removed 180 duplicate findings.
- **MCP server checks** (MCP-018, MCP-019, MCP-027, MCP-028, MCP-029) also cover Gemini agents, SKILL.md `mcpServers` and a skill's `mcp.json`, with positions at the key in YAML and TOML; MCP-024 reports only entries whose fields are all blank; WS-SK-001 accepts the Devin CLI skill fields in `.windsurf/skills/`.
- **CC-SK-017 runs only where Claude Code reads the skill**: in a Claude Code location (`.claude/skills/`, a Claude plugin's `skills/`) or, for a skill outside every client directory, when the run selects Claude Code. Unscoped, such a skill may belong to any tool (KiroCrew reads `triggers`, pi skills carry `version`), so its non-universal fields get the XP-SK-001 info note instead of a Claude Code warning.
- **Language server**. Diagnostics that belong to another file (for example AMP-003 on a file AGENTS.md mentions) are no longer shown on the open document at a wrong position.
- **VS Code**. The extension activates on and watches every file type agnix lints.
- **Gemini CLI**. GM-004 checks the real `hooks.<Event>` groups and `hooksConfig`; GM-009 accepts every documented settings key, including `hooks` and `mcpServers`, and its fix keeps the JSON valid; GM-005 errors only on name, version and invalid name characters (advice moved to GM-028); GM-008 accepts arrays and subpaths and errors on absolute paths, `..` and missing files; GM-010 says `memoryManager` is no longer a setting; GM-001 is MEDIUM and GM-002 and GM-003 are LOW heuristics.
- **Amp**. AMP-004 no longer errors on documented `amp.*` keys (wrong types and non-`amp.` keys are warnings); AMP-003 checks `globs` on the files AGENTS.md mentions, not on AGENTS.md; AMP-002 no longer requires `severity-default`; AMP-001 reports a check with an empty body.
- **Windsurf**. WS-002 and WS-003 count characters, not bytes (no more false positives on CJK text); an oversized workflow is an error; WS-004 points to `.devin/rules/` or AGENTS.md.
- `--target` no longer prints a warning that the `target` config field is deprecated: the flag sets the tools list for the run.
- Tool filtering treats every CC-* rule as Claude Code's, including CC-MEM-* rules, whose family the prefix table left out.
- REF-002 reports broken links whose text contains inline code again, such as ``[`docs/RECIPES.md`](docs/RECIPES.md)``. The link scanner split text at code spans, so these links were never checked. REF-002 also checks link reference definitions (`[guide]: docs/guide.md`), drops link titles and `?query` suffixes, unwraps `<...>` destinations, and decodes `%XX` escapes before the existence check.
- REF-002 expands `${CLAUDE_SKILL_DIR}` and `${CLAUDE_PLUGIN_ROOT}` before checking a link, and skips links built on other variables. Targets such as `${CLAUDE_SKILL_DIR}/jobs/scan.md` were reported missing although they exist.
- REF-002 no longer treats prose such as `[name](redis.io link)` as a link: CommonMark allows only a quoted title after the destination.
- XML-001 no longer reports prose placeholders such as `ssh <host> 'df -h'`, `run_key=<date>)`, `Result<Outcome>` and `<brief description of bug>`. An unclosed tag still counts when it starts its line, runs straight into content (`<thinking>Think`), has attributes, or is closed elsewhere in the file. On a 17-tree corpus this removed 208 of 216 XML-001 findings.
- REF-001 and CC-MEM-001 no longer read prose such as `@mcp.tool-decorated` as an import: a bare name needs an alphanumeric file extension.
- CDX-AG-005 checks only inline-code spans shaped like a relative file path, skips fenced code, resolves from the project root as well as the AGENTS.md directory, and reports once per file as intended. Method names, globs, placeholders, versions and bare file names produced about 95% of its findings, up to 113 in one file.
- CC-SK-016 ignores `$N` inside code, which is usually shell or awk syntax where an `argument-hint` does not help, and honors the documented `\$1` escape.
- AS-013 ignores reference-directory names inside URLs (`.../static-assets/...`) and strips backticks and `*` from paths, so `` `scripts/vendor/` `` no longer counts as two levels deep.
- CC-SK-021 treats elided names such as `C:\Users\...` as placeholders.
- Skills under `~/.codex/skills` resolve to Codex and skills under `~/.config/opencode/skills`, OpenCode's global skills directory, to OpenCode, instead of falling back to the Claude Code rules. Hardcoded home paths in those skills are reported by XP-SK-002.
- Gemini CLI extension hooks (`.gemini/hooks/hooks.json`) and Cursor plugin manifests (`.cursor-plugin/plugin.json`) are no longer validated as Claude Code files.
- KR-AG-009 reports a `prompt` that is set but empty or not a string, and no longer requires the field. The Kiro configuration reference lists `prompt` among the sections an agent file "can include", and Markdown agents take the prompt from the body. Renamed to "Agent Prompt Empty Or Invalid".
- XP-004 reports the same file and line on every run. Package managers were grouped in a hash map, so the reported side of a conflict changed between runs.
- The CLI applies a `.agnix.toml` from the working directory only to targets inside that directory. Linting another tree from a project directory applied that project's `exclude` patterns to it, which could skip every file.
- `removed-rules.json` now redirects AS-018, AS-019 (removed in 0.28.0), CC-SK-003 and CC-HK-019 (removed in 0.44.0).
- XP-009 no longer repeats XP-007 for a single AGENTS.md over the cap, and starts a chain at a nested Git repository, where Codex starts, instead of adding the instruction files above it.
- pi subagent definitions are no longer validated as Claude Code agents: files in `~/.pi/agent/agents/` and `.pi/agents/`, and any `agents/` directory whose parent has a pi package manifest (`pi` or `pi-subagents` in `package.json`), pi settings (`defaultProvider`, `packages` and other pi-only keys in `settings.json`), or an extension importing `@earendil-works/pi-coding-agent`. This also covers a repo that is symlinked into `~/.pi/agent`. A `.claude` root or a `.claude-plugin/` folder still marks Claude agents. Before, CC-AG-009 and CC-AG-019 fired on pi tool names and fields, and the unsafe CC-AG-003 fix rewrote pi models to `sonnet`.
- XP-003 checks tool directories such as `.claude/` in every file but reports machine paths (`~/.<dir>/`, `/Users/<name>/`, `~/Library/`) only in files agents load. In generic Markdown, such as design docs, those paths mostly document where a tool keeps its data.

## [0.58.0] - 2026-10-16

### Migration
- Remove retired IDs REF-004, OC-DEP-004, CC-MEM-005, CC-MEM-006, CC-MEM-008, AGM-006, and MCP-005 from `disabled_rules`, severity overrides, and explicit rule lists. Generic-instruction advice remains under PE-005; unrelated retirements have no replacement.
- Quoted-boolean repairs now require `--fix-unsafe`. Review the proposed values first: enabling previously ignored settings can change behavior or security policy. Plain `--fix` leaves these strings unchanged.

### Removed
- Retire REF-004: Claude Code supports non-Markdown imports, including `@package.json`.
- Retire OC-DEP-004: a file named `CONTEXT.md` is not invalid in an explicit OpenCode instructions list.
- Retire duplicate memory advice CC-MEM-005, CC-MEM-006, and CC-MEM-008 in favor of the PE rules. Retire AGM-006: nested AGENTS.md files are supported instruction hierarchies.
- Retire MCP-005: client consent recommendations do not require invented `requiresApproval` or `confirmation` fields in MCP tool definitions.
- Remove prose-rewriting autofixes from CC-MEM-007 and PE-003, the permission-mode rewrite from CC-AG-012, and the invalid `tools`-to-`permission` key-only migration from OC-DEP-002.

### Added
- Kiro capability permissions YAML validation (KR-PM-001 through KR-PM-004), including optional `match` / `exclude` string arrays and the real user/workspace policy paths.
- KR-HK-014 provides safe canonical trigger spelling fixes for supported V3 aliases and advisory legacy CLI hook migration hints. `Manual` is accepted without claiming CLI invocation support.
- Kiro CLI V3 support: standalone `.kiro/hooks/*.json` documents validate under
  new rules KR-HK-011 (document `version` must be `v1`), KR-HK-012 (documented
  PascalCase triggers, camelCase 2.x aliases accepted, required
  `name`/`trigger`/`action`) and KR-HK-013 (`action.type` `command`/`agent`
  with a non-empty payload; seconds-based `timeout` with a sanity ceiling).
- KR-AG-015 warns when a Kiro agent profile keeps CLI 2.x trust fields
  (`allowedTools`, `toolsSettings`) without a `permissions` block: CLI V3
  skips such profiles until `/upgrade-agent` converts them.
- Kiro agent profiles accept the V3 fields `excludedTools` and `includePowers`,
  and the V3 permission capabilities `power` and `sandbox_network`.
- CC-SET-033 flags a non-boolean `idleCompaction` in Claude Code settings
  (key added in v2.1.290, documented by the v2.1.299 release notes).

### Fixed
- Index Kiro V3 hook edit spans once per document, preserving duplicate decoded-key guards and avoiding quadratic alias validation and diagnostic-location scans.
- Missing or empty MCP tool descriptions no longer produce MCP-002 errors. Descriptions are optional in the MCP schema; MCP-004 provides informational advice instead.
- Add opt-in unsafe migrations for CC-SET-016 permission tool names, COP-027 `infer`, and KR-HK-011 version strings `1` / `1.0`; add unsafe OC-DEP-005 cleanup only after manually copying TUI settings. Keep OC-DEP-001 safe and OC-DEP-002 without a key-only fix.
- CDX-005 accepts zero and removes the invented 65536-byte ceiling on `project_doc_max_bytes`; negative and non-integer values remain invalid.
- CDX-CFG-001 follows the current Codex approval-policy schema, including granular objects.
- Add opt-in unsafe quoted-boolean fixes for Claude settings, hook `once`, output-style `keep-coding-instructions`, and MCP `alwaysLoad`. Converting ignored strings can activate security-sensitive behavior, so plain `--fix` leaves them untouched. Other wrong types remain manual corrections.
- Restore VS Code lint and native integration checks: configure ESLint, use the
  compiled test entry point, isolate the test profile, and check explicit settings.
- Accept the Codex rust-v0.162.0 config keys: the `[tui]` options (`mouse_scroll_speed`,
  `keymap`, `agents_overview_grouping` and the rest of the current schema) and the new
  root keys (`goals`, `cloud`, `browser_use`, `computer_use` and others).
- Accept the Codex rust-v0.163.0 config keys: root
  `include_environment_context_time`, `js_repl_node_module_dirs`,
  `js_repl_node_path` and the 67 new `[features]` flags.
- Accept numeric `autoCompactWindow` on Claude Code subagent frontmatter (v2.1.296).
  A non-number is a CC-AG-007 parse error. No range rule: the published
  `AgentDefinition` type is `number`, and the 100000-1000000 window is documented
  for settings and `/autocompact`, not this field.

### Changed
- Make CC-MEM-007, PE-001/002/003, XP-001, CC-PL-003, and MCP-004 informational advice rather than warnings or errors. Keep CC-AG-012 as a permission-safety warning without rewriting a valid mode.
- Update rustls to 0.23.46, quinn-proto to 0.11.18, and refresh editor and website dependency locks.
- Update VS Code development tooling to Mocha 12 and VSCE 4; package and publish on Node 22.
- Bump uuid to 1.27.0 and tokio to 1.53.2. Lockfile only.
- Review Claude Code 2.1.295 and Cursor 3.24.9; no new validation constraints.
- Review Claude Code v2.1.296 and Cursor 3.24.12. The gateway
  `managed.policies[].code` key lives in `gateway.yaml`, which agnix does not
  validate. Refresh the reviewed Claude Code hooks, memory, plugins, skills,
  and subagents spec hashes. Hook event names, skill frontmatter fields, plugin
  manifest keys, and the four-hop memory import limit are unchanged.
- Review Claude Code v2.1.299, Codex CLI rust-v0.163.0, Cursor 3.24.18 and
  Gemini CLI v0.64.0; refresh the drifted Cline and Cursor spec hashes.
- Review Kiro CLI 2.30.0 through 2.31.1 (V3 rollout) and add V3 validation.
- Review Cline v4.1.24; rule symlink loading and skill discovery change runtime behavior, with no new validation constraints.

## [0.57.0] - 2026-10-08

### Fixed
- Run workspace checks once over all requested directories and attribute version
  pinning diagnostics to the configuration actually loaded.
- Require suppression comments and add `--ignore-inline-suppressions` and
  `ignore_inline_suppressions` for CI validation.
- Honor skill resource exclusions and skip dependency directories in CC-SK-021.
- Validate local agent name and frontmatter skip conditions, and allow plugin
  agents to load under their filename when frontmatter is absent or malformed.

### Added
- CC-PL-017 warns on unknown plugin manifest keys.

### Changed
- Correct the Claude API upload warning to 30 MB, with no local Claude Code cap.
- Warn for missing skill references, redundant tool exclusions and plugin naming.
- Retire CC-SK-009, CC-SK-012 and CC-HK-004; migration metadata describes why.
- Accept Codex 0.161 Daybreak settings and review Kiro CLI 2.28 hook matchers.
- Review Claude Code 2.1.294, Cline 4.1.23 and Amp many-many-pucks;
  no new validation constraints.

### Security
- Update website dependencies and pin patched Tinypool, selector-parser and
  SockJS UUID versions. Upstream braces and sprintf-js advisories remain open.

### Changed
- Refresh reviewed releases: Claude Code 2.1.292, Codex CLI 0.160.1,
  OpenCode 1.18.35, Cursor 3.23.23 and Gemini CLI 0.63.0. Refresh the
  reviewed Claude Code specification baselines.

## [0.56.6] - 2026-10-06

### Changed
- Rewrite the agent-facing text for current models: AGENTS.md, the `/agnix`
  command, the `agnix-agent` agent and both agnix skills. Rules are stated once
  with their reasons; the "follow the flow exactly, no deviations" rails are
  gone; the `revuto-review` merge rule now says not to wait when revuto is
  capped. Rule IDs, count phrases, tier lines and config keys are unchanged.

### Fixed
- Preserve the workspace root for nested directory and watch scans so command
  and skill wrappers can import files from the project root without REF-001.
  Workspace-relative exclusions still apply, and scans stay limited to the
  requested paths (#1629).
- `/agnix` reported zero issues when the agent's `AGNIX_RESULT` block was
  missing; it now shows the raw output. The result block now carries the
  diagnostics the report table needs.
- `agnix-agent` loaded the skill with the Skill tool. The skill shares its name
  with the `/agnix` command, so that call can load the command and spawn the
  agent again. The agent now runs the CLI itself.
- The plugin skill defaulted `--target` to `claude-code`, while the command and
  the CLI default to `generic`. The skill now uses the CLI default, and the
  command, agent and skills accept `kiro`.

## [0.56.5] - 2026-10-05

### Fixed
- Retire CC-SK-011 and its unsafe auto-fix. Inline user permission can invoke a
  skill with both invocation flags; preserve the automatic-invocation guard.

### Changed
- Refresh reviewed Claude Code, Cursor cloud environment, and GitHub Copilot
  specification baselines after documentation clarifications.

## [0.56.4] - 2026-10-04

### Fixed
- Use event-specific command timeout advice, skip unenforced async timeouts,
  and handle the separate SessionEnd settings budget.
- Preserve matcher alternatives, match-all values, JavaScript regex paths and
  explicit older SessionEnd versions. Accept current tools and hook handlers,
  and free-form Claude skill metadata without weakening generic metadata checks.
- Clarify the permission inheritance version boundary and track modern MCP
  per-request metadata as an uncovered validation surface.

### Changed
- Advance the reviewed Claude Code release baseline to 2.1.289.
- Align hook fix metadata with the edits actually emitted by the validator.

## [0.56.3] - 2026-10-04

### Fixed
- CC-HK-008 checks executed scripts instead of script-like arguments, including
  shell chains and interpreter exec form.
- XML checks skip HTML comments, backslash escapes and wrapped code spans while
  preserving real tag locations, fixes and platform guard comments.
- Accept current Claude Code hook matchers, subagent experimental settings and
  HTTPS MCP bundles. Warn about ignored agent `once` fields. Treat plugin semver
  as optional dependency advice and align fix metadata with emitted edits.

### Changed
- Use line tables for dev/test debug information. Keep Cargo as the local test
  default after comparing it with nextest.
- Keep native Cargo tests in CI and releases after comparing nextest. Owner PRs
  run lint and merge contracts; external contributions and daily runs keep the
  full suite, including doc tests.
- Refresh six reviewed specification baselines and clarify legacy MCP checks.

## [0.56.2] - 2026-10-04

### Changed
- Update the Tiyuvta README link and copy for company model deployment and fine-tuning services.
- Advance Claude Code to `v2.1.288`, Codex CLI to `rust-v0.160.0`, Cline to
  `v4.1.22`, Cursor to `3.23.12`, OpenCode to `v1.18.34`, and Kiro CLI to
  `2.27.0` after reviewing current vendor documentation and releases.
- Update CodeQL action components together to v4.38.2 and group future updates.
- Update rust-i18n to 4.2.4 with a documented foldhash duplicate exception.

### Fixed
- KIRO-009 accepts line selectors in file references and checks folder references
  against directory targets.

## [0.56.1] - 2026-10-01

### Fixed
- XP-001 no longer reports Claude-specific features found inside fenced code
  blocks. Command examples such as `dig @192.168.40.4` in a bash fence were
  read as `@file` imports and reported as errors.
- XP-001 now skips every code form the other Markdown extractors skip: tilde
  fences, fences nested inside a longer fence, indented code blocks and inline
  code spans. It shares the fence scanner with `extract_imports` instead of
  toggling on triple-backtick lines.

### Security
- Patch brace-expansion (5.0.12, 2.1.7) and fast-uri (3.1.8) in the website
  and VS Code lockfiles for GHSA-6j4f-fj2g-mc7p, GHSA-qhr7-859c-m2p7,
  GHSA-q2hr-2g5m-vwhr and GHSA-hrr3-gc8f-f4qj. Lock-only, no manifest change.

## [0.56.0] - 2026-09-30

### Changed
- Advance Amp to `plaid-mode`, Claude Code to `v2.1.285`, Codex CLI to
  `rust-v0.159.1`, Cursor to `3.22.12`, Gemini CLI to `v0.62.0`, and OpenCode
  to `v1.18.33` after reviewing their primary releases. Claude Code adds the
  managed-only `allowedProviders` policy, validated by CC-SET-032; the other
  changes are outside agnix's configuration schemas.
- Consolidate repository instructions in AGENTS.md. Update instruction checks,
  rule bookkeeping and contributor guidance while retaining CLAUDE.md validation
  for user projects and fixtures.
- Add quick and full local preflight commands and reuse the full checks in the
  pre-push hook. Report per-check timing and fail on missing prerequisites.
- Cancel superseded CI and Security PR runs while preserving their main and
  scheduled runs.
- Remove the redundant release build before CodeQL's Rust extraction while
  retaining the security query suite and dependency checks.

## [0.55.0] - 2026-09-27

### Added
- CC-SK-022 flags local Claude Code skill names reserved for synced skills, which
  would otherwise make the skill silently fail to load.

### Fixed
- CC-AG-019 now accepts the documented `omitClaudeMd` subagent field and
  validates its boolean type through the agent schema.
- Cline rules under `.cline/rules/` now receive the same content and
  frontmatter checks as Markdown rules under `.clinerules/`.
- CC-HK-002 now rejects Claude Code agent hooks on `PermissionRequest` while
  continuing to allow prompt hooks on that event.
- AMP-004 accepts the documented `amp.runner.autoUpdate.enabled`,
  `amp.remoteThreadCreation.enabled`, and `amp.updates.mode` settings keys.
- The MCP server uses rmcp's current `ServerConfig` name, keeping warning-denied
  builds clean after the rmcp 3.4 update.

### Changed
- Update the Homebrew tap through a reviewed PR during releases instead of
  writing the formula directly to its default branch.
- Advance Amp to `less-noise`, Claude Code to `v2.1.283`, Cline to
  `v4.1.21`, Codex CLI to `rust-v0.157.1`, Cursor to `3.22.7`, Gemini CLI to
  `v0.61.0`, Kiro CLI to `2.24.0`, and OpenCode to `v1.18.32` after reviewing
  their live releases. The OpenCode and Gemini releases do not change a
  validated configuration format.
- Refresh the CodeQL action components together at v4.38.1, taiki-e/install-action
  at v2.87.18, and anthropics/claude-code-action at v1.0.231.
- Refresh nine spec source hashes after reviewing current Claude Code, Cline,
  Cursor, and MCP documentation. The Cline rules layout and Claude hook
  behavior changes are handled above.
- Add Claude Code 2.1.277+ `AGENTS.md` fallback and combined-instruction support
  to the tracked compatibility surface. Existing AGM and XP rules already
  validate the documented file, imports, hierarchy, and size constraints.
- Advance Claude Code to `v2.1.278`, Codex CLI to `rust-v0.155.1`, and Cursor
  to `3.21.16`; refresh the five changed Claude documentation hashes after
  reviewing the current vendor sources. The other release changes affect
  runtime classifier and reasoning-summary defaults outside validated schemas.
- Consolidate the current Rust patch updates, CodeQL v4.38.0 pins,
  `actions/setup-java` v6.0.1, and `anthropics/claude-code-action` v1.0.226.
- Advance Amp to `one-runner-is-now-enough`, Claude Code to `v2.1.276`, Cline
  to `v4.1.19`, Codex CLI to `rust-v0.155.0`, Cursor to `3.21.9`, and Kiro CLI
  to `2.22.0` after reviewing their primary release notes. Only Amp changed a
  validated configuration contract; the other releases cover runtime, UI,
  security, model, and session behavior outside the current schemas.

## [0.54.0] - 2026-09-16

### Added
- CUR-017 validates the `matcher` field on Cursor hook entries as a regex
  string, now that the hooks documentation types it as one.

### Changed
- CUR-010 requires `version` in `.cursor/hooks.json` and checks that it is a
  positive integer, matching the hooks documentation's per-file options table.
- Refresh the Cursor rules, hooks, and cloud-agent setup specification hashes
  after review. CUR-006 now cites the help-center migration guide, where the
  `.cursorrules` deprecation notice moved.
- Advance Claude Code to `v2.1.273`, Cursor to `3.20.21`, Gemini CLI to
  `v0.60.0`, and OpenCode to `v1.18.31` after reviewing their primary release
  notes. The changes are runtime, security, session-restoration, provider, and
  cloud-agent updates outside agnix's validated configuration schemas.
- Update `rustls` to 0.23.45 to address `RUSTSEC-2026-0285`, which allowed
  selected TLS 1.3 handshake messages at the wrong encryption level.

### Fixed
- CUR-016 no longer rejects the published environment schema's
  `egressAllowlist`, `egressMode`, `chromeExecutablePath`, `enable_testing`,
  `image`, and `build.dockerfileContents` fields, and validates their types.

## [0.53.0] - 2026-09-14

### Added
- CC-SET-031 validates top-level and per-model `maxEffortLevel` caps added in
  Claude Code 2.1.267.

### Changed
- Accept the eight configuration keys added in Codex CLI 0.154.0, including
  `features.worktrees`, `features.unified_exec_tty`, and the new TUI preferences.
- Advance current Amp, Claude Code, Codex CLI, Cursor, Gemini CLI, Kiro CLI,
  and OpenCode release baselines after reviewing their primary release notes.
  Refresh Cursor's hooks specification hash; its documented event and field
  contracts remain covered by CUR-010 through CUR-019.
- Advance the Claude Code release baseline to `v2.1.263` and refresh the
  current hooks, memory, plugins, skills, and subagent documentation hashes.
  The patch release contains reliability fixes only, and the documented
  configuration contracts remain covered by existing rules.

## [0.52.2] - 2026-09-06

### Added
- CC-SET-030 detects local-command entries that Claude Code skips in
  `managedMcpServers`.

### Changed
- Refresh current Claude Code, Codex CLI, OpenCode, Kiro, Cline, Cursor, Amp,
  Cursor/Copilot spec, and Copilot inventory baselines.
- Accept Codex CLI 0.153 configuration keys and synchronize CodeQL v4.37.9
  action pins.

### Fixed
- XML-001 now ignores fenced code blocks indented under ordered list items.

### Changed
- **Claude Code 2.1.261 and ecosystem baseline refresh**. Add `CC-SET-030`
  for local-command entries that Claude Code silently skips in
  `managedMcpServers`; accept Codex CLI 0.153's `tui.auto_recap`,
  `tui.disable_paste_burst`, and experimental context-management keys; and
  refresh Amp, Cline, Cursor, Kiro, OpenCode, and changed specification hashes.
- **Maintenance dependencies**. Keep CodeQL init/analyze together on v4.37.9
  and refresh the VS Code and docs-site npm lockfiles.
- **Claude Code and Codex patch baselines**. Advance Claude Code to `v2.1.258`
  and Codex CLI to `rust-v0.152.1`. Their primary notes contain only a macOS
  launch repair, remote-session message replay repair, and Guardian Node REPL
  policy fix; neither patch changes a configuration schema agnix validates.
- **OpenCode release baseline**. Advance OpenCode to `v1.18.26`; its primary
  release notes contain model-provider, replay, timing, patch metadata, Azure
  sign-in, and desktop bug fixes, with no change to a configuration surface
  agnix validates.
- **Tool and specification baselines**. Advance Amp to `fable-5.1`, Claude
  Code to `v2.1.257`, Codex CLI to `rust-v0.152.0`, Cursor to `3.18.25`, and
  Gemini CLI to `v0.58.0` after reviewing their current primary release notes
  and validated configuration surfaces. Refresh the Claude hooks, plugins,
  skills, and subagent documentation hashes after confirming the documented
  event, manifest, frontmatter, and matcher contracts remain covered by the
  existing rules. Claude's new clock and read-boundary preferences are not
  correctness constraints agnix currently validates; Codex's package-style MCP
  names, per-tool output limits, app-server timeout, and opt-in planning flag
  are accepted by the current lenient nested configuration handling. The Amp,
  Cursor, and Gemini markers do not change a schema agnix validates.
- **Maintenance dependencies**. Update `uuid` to 1.26.0, synchronize both
  CodeQL steps on 4.37.8, and refresh the pinned setup-java, install-action,
  and Claude Code action revisions.
- **Tool release baselines**. Advance Amp through `amp-on-ios-and-macos`, Claude
  Code to `v2.1.251`, Codex CLI to `rust-v0.151.0`, Cursor to `3.18.9`, OpenCode
  to `v1.18.25`, and Kiro CLI to `2.20.0` after reviewing their current upstream
  notes and validated configuration surfaces. Claude Code added the
  `PreModelSwitch` and `PostModelSwitch` hook events, now accepted by the
  existing `CC-HK-001` rule; the other releases do not change a schema agnix
  validates. The
  Codex research inventory now also records its shared `MCP` rule family and
  accepted `.yml`, `.mcp.json`, `[mcp_servers.*]`, and managed-environment
  `requirements.toml` surfaces, with parity regression assertions.

### Fixed
- **Floating `v0` tag pushes no longer trigger the release pipeline**. The
  release workflow matched every `v*` tag, so the manually pushed floating
  action tag ran the entire pipeline with version "0": the semver verification
  guards stopped crates.io, npm, PyPI, and VS Code, but a junk GitHub release
  was created, a junk Zed update PR was opened, and a version-"0" plugin update
  reached the JetBrains marketplace (all three cleaned up the same day; the
  marketplace update was deleted via the vendor API). The trigger now matches
  only semver-shaped tags (`v[0-9]*.[0-9]*.[0-9]*`), which the automated
  floating-tag move never produces - and that move uses `GITHUB_TOKEN`, whose
  events do not start workflows anyway.

### Fixed
- **`uses: agent-sh/agnix@v0` did not resolve**. The README, configuration
  guide, and marketplace snippet all instruct `agent-sh/agnix@v0`, but no `v0`
  tag or branch has ever existed - every user who copied the documented GitHub
  Action snippet got "unable to resolve action". The repo's own CI never
  noticed because it exercises the action as `uses: ./`. The floating tag now
  exists (pointing at v0.52.1) and the release workflow force-moves it to each
  new release commit, so the documented ref tracks the latest release the way
  major-version action tags are expected to.

### Fixed
- **Homebrew tap was 34 releases behind**. `brew install agnix` built v0.18.0
  from source because nothing told the tap about new releases: the tap's
  `update-formula.yml` listens for a `release-published` dispatch that the main
  repository never sent. The tap has been dispatched to v0.52.1 manually, the
  vestigial in-repo `Formula/agnix.rb` copy is synced to match, and release.yml now
  dispatches the tap directly from a new `homebrew` job. A separate
  `release: published` workflow could never have worked here: the release is
  published with the default `GITHUB_TOKEN`, and events created by
  `GITHUB_TOKEN` do not start workflow runs - which is exactly how the drift
  stayed invisible. The job reuses the existing cross-repo `COMMITTER_TOKEN`
  (already pushing to other repos in the zed and version-docs jobs), so no new
  secret is needed; the dispatch shape was verified live against the tap's
  `update-formula.yml`. Manual fallback stays
  `gh workflow run update-formula.yml --repo agent-sh/homebrew-agnix -f tag=<tag>`.

### Changed
- **CLAUDE.md/AGENTS.md no longer pin a stale version**. The "Current State"
  section claimed v0.37.3 fifteen releases later; nothing in the bookkeeping
  sync touches that line, so it now points at GitHub releases instead of
  hardcoding a number that drifts.

## [0.52.1] - 2026-08-27

### Fixed
- **pre-commit hooks skipped nearly every file agnix validates**
  ([#1444](https://github.com/agent-sh/agnix/issues/1444),
  [#1445](https://github.com/agent-sh/agnix/issues/1445)). The `files:` pattern
  in `.pre-commit-hooks.yaml` was `^(...)$`-anchored with root-level entries, so
  `SKILL\.md` matched only a repository-root SKILL.md - a skill at its normal
  `.claude/skills/<name>/SKILL.md` location, a nested `AGENTS.md`, a plugin
  manifest, or a scoped Copilot instruction file never reached agnix, and the
  hook reported Passed with nothing validated. The pattern now covers
  every tool-scoped path shape `file_types/detection.rs` recognizes: the
  filename-based entries (`SKILL.md`, the `CLAUDE.md`/`AGENTS.md` variants,
  `GEMINI.md`, `plugin.json`, `mcp.json`, `*.mcp.json`, `mcp-*.json`,
  `opencode.json{,c}`, `gemini-extension.json`, the `.cursorrules`,
  `.clinerules`, `.roorules`/`.roomodes`/`.rooignore`, and `.windsurfrules`
  legacy files) match at any depth via a shared `(?:.*/)?` prefix, and the
  `.claude`, `.github`, `.cursor`, `.codex`, `.gemini`, `.amp`, `.agents`,
  `.roo`, `.windsurf`, and `.kiro` directory surfaces are enumerated -
  including `.cursor/rules/**/*.md` so CUR-020 can flag plain-markdown rules
  Cursor silently ignores. Also covers plugin
  `hooks/hooks.json` at any root, bare `agents/` directories (which detection
  validates as agent configs, `agents/README.md` included), `.kiro/settings.json`,
  and the undotted `codex/requirements.toml` system surface - while deliberately
  not matching `.codex/requirements.toml`, which Codex does not read. Verified
  against the 149 concrete paths in `detection.rs`'s own tests; the only
  remaining exclusions are deliberate: detection's loose fallback arms outside a
  tool directory (a bare `settings.json`, `hooks.json`, `environment.json`,
  `POWER.md`, or `requirements.toml` anywhere), uppercase directory spellings,
  and generic markdown. Verified end to end: a repo with a nested skill, a
  package-level AGENTS.md, GEMINI.md, and a scoped instruction file - all
  invisible to the old pattern - now produces their diagnostics through the
  hook.

## [0.52.0] - 2026-08-27

### Changed
- **pre-commit hooks install agnix themselves**
  ([#1439](https://github.com/agent-sh/agnix/issues/1439)). The three hooks in
  `.pre-commit-hooks.yaml` move from `language: system` to `language: python`,
  so `pre-commit` and `prek` create a virtualenv and pull the `agnix` wheel that
  matches the pinned `rev` instead of requiring a manual `cargo install` on
  PATH. This is what the new PyPI distribution makes possible. A root
  `pyproject.toml` exists solely for that install: pre-commit clones the repo
  and `pip install .`s it, so the clone has to be pip-installable, and this shim
  declares the matching `agnix==<version>` as its only dependency.
  `scripts/sync-versions.sh` moves the shim's version and its pin together, so a
  hook pinned at `rev: vX.Y.Z` always runs agnix X.Y.Z. Platforms without a
  wheel can still pin `language: system` in their own config, which the
  configuration guide now documents.

### Added
- **CC-SET-028: invalid `feedbackDrafts` setting**
  ([#1435](https://github.com/agent-sh/agnix/issues/1435)). Claude Code v2.1.247
  added the `SendFeedback` tool and the `feedbackDrafts` setting that governs it.
  The setting is a string enum - `notify`, `quiet`, or `off` - so the natural
  guess of a boolean silently leaves the default `notify` in place. Flags any
  value outside the documented enum.
- **CC-SET-029: invalid `spinnerTipsOverride` shape**
  ([#1435](https://github.com/agent-sh/agnix/issues/1435)). v2.1.247 extended the
  key with tip objects (`id`, `text`, `cooldownSessions`, `priority`), `tipsFile`,
  and `label`. Claude Code drops an invalid tip with a debug warning instead of
  rejecting the file, so a malformed tip is simply never shown. Validates the
  object's fields, each tip entry, the documented `id`/`text` limits, the
  `0`-`1000` and `-10`-`10` numeric ranges, the 40-character `label` cap, and
  that `tipsFile` is absolute or `~/`-rooted.
- **CC-PL-016: plugin name not kebab-case**. The plugin reference documents
  `name` as a kebab-case identifier with no spaces, and v2.1.247 hardened
  marketplace handling to reject names containing control or invisible
  characters. Those fail kebab-case by construction, so this catches them before
  a plugin reaches a marketplace.

### Fixed
- **`SendFeedback` and `ListAgents` reported as unknown tools**
  ([#1435](https://github.com/agent-sh/agnix/issues/1435)). `KNOWN_AGENT_TOOLS`
  had not been refreshed since 2026-07-31, so CC-AG-009/010 flagged two
  documented built-in tools - `ListAgents` from Claude Code v2.1.224 and
  `SendFeedback` from v2.1.238 - as invalid names in an agent's `tools` or
  `disallowedTools` list. Diffed the whole list against the live tools reference,
  and these were the only two missing.

### Changed
- **Tool baselines refreshed** (closes
  [#1435](https://github.com/agent-sh/agnix/issues/1435),
  [#1436](https://github.com/agent-sh/agnix/issues/1436),
  [#1437](https://github.com/agent-sh/agnix/issues/1437)). Claude Code
  `v2.1.246` to `v2.1.247`, Cline `v4.1.15` to `v4.1.16`, and Codex CLI
  `rust-v0.149.1` to `rust-v0.150.0`. Cline's release moves hook workspace
  resolution from shared global state to the VS Code window, which changes
  runtime behaviour rather than any validated file contract. Codex adds an
  `Interrupt` hook event; CDX-PL-013 validates hook shape without an event-name
  allowlist, so nothing false-positives, and the missing allowlist is recorded in
  RESEARCH-TRACKING along with the uncovered `spinnerVerbs` setting.

### Fixed
- **Tool-release triage produced no summaries**. Two separate faults, both of
  which the watcher degrades silently to "post the raw changelog": the
  `GLM_API_KEY` secret had expired, and `scripts/glm-extract.js` ran with an
  output budget too small for a thinking model. Reasoning tokens are drawn from
  the same `max_tokens` budget as the answer, so at 4096 the model intermittently
  spent the entire budget reasoning and returned `finish_reason: "length"` with
  empty `content` (reproduced at 1 failure in 3 runs, 4095 of 4096 tokens on
  reasoning). `MAX_TOKENS` is now 32768, roughly six times the 1.9k-5.2k
  reasoning observed on real triage prompts, and thinking stays enabled because
  it measurably improves the "does this touch a validated config surface?"
  judgement. The default model is now named `glm-5.3` explicitly rather than
  relying on the endpoint's `glm-5` alias, so an alias move cannot change triage
  behaviour silently. The empty-content error now also reports `finish_reason`,
  reasoning size, and usage instead of just "empty content", and
  `scripts/glm-extract.test.js` - which no workflow ran - is now part of CI.

## [0.51.0] - 2026-08-27

### Added
- **PyPI distribution**. `pip install agnix` and `uvx agnix .` now work. The
  wheels in `pypi/` bundle the release binary for each supported target
  (manylinux and musllinux x86_64, manylinux aarch64, macOS Apple silicon,
  Windows x86_64), so there is no Rust toolchain to install and nothing is
  downloaded after install. `python -m agnix` and a small Python API
  (`agnix.run`, `agnix.lint`, `agnix.version`) mirror the Node wrapper.
  `pypi/build_wheels.py` repacks the archives the release already built and
  verified against their `.sha256` sidecars, deriving each manylinux tag from
  the binary's own glibc symbol references rather than a hardcoded floor.
- **JetBrains plugin: WSL execution mode**
  ([#1346](https://github.com/agent-sh/agnix/issues/1346)). IntelliJ on Windows
  can now run `agnix-lsp` from inside a WSL distribution for projects that live
  in WSL, without Remote Development. The plugin launches an argument-safe
  `wsl.exe --distribution <name> --exec <path>` command, maps document and
  workspace URIs at the LSP boundary, validates configuration, and skips the
  host-local binary installer. Native launches remain unchanged.

### Changed
- **Tool and spec baselines refreshed** (closes
  [#1426](https://github.com/agent-sh/agnix/issues/1426),
  [#1427](https://github.com/agent-sh/agnix/issues/1427),
  [#1428](https://github.com/agent-sh/agnix/issues/1428),
  [#1429](https://github.com/agent-sh/agnix/issues/1429)). Advanced Claude Code
  from `v2.1.245` to `v2.1.246`, Cursor from `3.17.19` to `3.17.21`, and amp from
  `friendly-urls-for-sharing-orbs` to `setup-without-a-commit`, and re-baselined
  the eight drifted spec sources (Claude Code hooks/skills/plugins-reference;
  Cursor rules/hooks/subagents/mcp and the environment schema). Reviewing all
  eight against the rules they back found no contract change that agnix asserts
  incorrectly: Claude Code's 31 known hook events still cover every event the
  hooks reference documents, the skill frontmatter allowlist still covers all 20
  documented fields, the plugin path-bearing keys remain a superset of the
  documented table, Cursor's hook events (including the still-supported
  `beforeShellExecution` / `beforeMCPExecution`) and per-script options are
  unchanged, subagent frontmatter and model-parameter syntax still validate, the
  environment schema's property set still matches `ALLOWED_ROOT_FIELDS`, and
  neither MCP nor hook entries reject unknown fields, so newly documented keys
  cannot produce false positives. Coverage gaps the review surfaced (upstream's
  new wildcard-permission warning, unvalidated `keybindings.json`, Cursor's
  now-required MCP `type` and STDIO-only `envFile`) are recorded in
  RESEARCH-TRACKING. amp's release stores pre-clone and pre-setup scripts in
  server-side project settings rather than any validated file. Cline
  (`v4.1.16`) and Codex (`rust-v0.150.0`) published after those issues were
  opened and are deliberately left at their previous baselines so the watcher
  files their own triage issues.
- **Tool release baselines**. Advanced Claude Code from `v2.1.243` to
  `v2.1.245` and OpenCode from `v1.18.22` to `v1.18.23` after reviewing their
  live release notes. Claude Code's change is a Linux glibc 2.44 startup-crash
  fix; OpenCode's changes fix Cloudflare AI Gateway routing, Anthropic model
  slugs, parent-session headers, and immutable-OIDC GitHub auth. None changes
  an agnix-validated configuration contract. Advanced Gemini CLI from `v0.56.0`
  to `v0.57.0`; its changes affect OAuth redirects, IDE and Git worktree state,
  runtime retry and cancellation behavior, agent enablement, and command help,
  without changing an agnix-validated configuration contract.

### Fixed
- **Stale rule count in the npm long description**. `npm/README.md` advertised
  405 rules against a canonical 451, and no automation covered it, so the number
  had drifted for several releases and was copied into the new PyPI README.
  Corrected, and both wrapper READMEs are now in `sync-rule-bookkeeping.js`'s
  `COUNT_FILES` so CI fails on the next drift.

## [0.50.0] - 2026-08-25

### Added
- **Claude Code 2.1.242 settings validation**. Add `CC-SET-025` for the
  user-or-managed `modelPicker` scope and documented option shape,
  `CC-SET-026` for the `promptCacheTtl` enum, and `CC-SET-027` for the
  `subagentPromptCacheTtl` enum.

### Changed
- **Tool release baselines**. Advance Claude Code to `v2.1.243`, Codex CLI to
  `rust-v0.149.1`, Cursor to `3.17.19`, and OpenCode to `v1.18.22`. Accept
  Codex's new `compaction_image_budget` feature flag; the remaining release
  changes outside the three Claude settings above do not alter a validated
  configuration contract.
- **Tool release baselines**. Advance Cline to `v4.1.15` and Amp to
  `friendly-urls-for-sharing-orbs` after reviewing the intervening live release
  notes. The changes affect runtime MCP approval behavior, model metadata,
  telemetry, and shared-orb URLs, not an agnix-validated configuration contract.
- **Maintenance refresh**. Advance Claude Code to `v2.1.241`, Cline to
  `v4.1.13`, OpenCode to `v1.18.21`, and Amp to `explain-usage` after reviewing
  the live releases against agnix's validated configuration surfaces. Refresh
  all CodeQL action pins to `v4.37.7`; these pins move together to avoid the
  action's mixed-version configuration failure.
- **Claude Code specification baselines**. Refresh the reviewed hooks, memory,
  plugins, skills, and subagent documentation hashes. The current documented
  hook lifecycle and configuration surfaces are already represented by the
  existing schemas and rule families, so no validator rule changes are needed.
- **Cursor environment MCP policy**. Update `CUR-016` for the published
  `disableAllMcpServers` and `mcpServerAllowlist` fields, including HTTP and
  stdio server identities, optional tool allowlists, and closed-field checks.
- **Tool release baselines**. Advance Claude Code to `v2.1.238`, Codex CLI to
  `rust-v0.149.0`, Cursor to `3.17.8`, Kiro CLI to `2.19.0`, Gemini CLI to
  `v0.56.0`, OpenCode to `v1.18.19`, and Amp to `mcp-in-orbs`. Apart from the
  Cursor schema change above, the reviewed releases do not change an
  agnix-validated configuration contract.

### Fixed
- **Rust 1.98 clippy compatibility**. Replace a constant-only `format!` call
  that is now rejected by `clippy::useless_format`.
- **CC-HK-025 Notification matcher compatibility**. Accept the documented
  `elicitation_url_dialog` matcher instead of reporting it as invalid, and
  advance the reviewed Claude Code hooks, memory, plugins, skills, and
  subagent specification baselines.
- **Spec drift baseline hashing**. Recalculate the five reviewed Claude Code
  hashes with the sentinel's trailing-newline normalization so those sources
  do not immediately re-report drift.
- **RustSec dependency audit**. Update `h2` from 0.4.13 to 0.4.16 to address
  RUSTSEC-2026-0258 (unbounded empty DATA frames).

### Changed
- **Tool release baselines**. Advanced Claude Code from `v2.1.232` to
  `v2.1.235`, Cline from `v4.1.9` to `v4.1.10`, and Amp's release marker from
  `global-plugins-and-skills` to `edu-discount`. These releases do not change
  an agnix-validated configuration surface, so no validator or rule update is
  required.

## [0.49.0] - 2026-08-15

### Added
- **CC-SET-024: ineffective project-level `sandbox.ripgrep`**
  ([#1358](https://github.com/agent-sh/agnix/issues/1358)). Claude Code
  v2.1.232 honors the sandbox ripgrep binary only from user settings, managed
  settings, and the `--settings` flag, so a value in a repository's
  `.claude/settings.json` or `.claude/settings.local.json` is silently ignored.
  agnix now warns on that dead override and points at the scopes that still
  apply. User and managed settings are unaffected.

### Changed
- **Tool release baselines** (#1356, #1357, #1358, #1359, #1375). Advanced the
  tracked releases for Kiro CLI (`2.17.0` to `2.18.0`), OpenCode (`v1.18.17` to
  `v1.18.18`), Claude Code (`v2.1.229` to `v2.1.232`), Cline (`v4.1.8` to
  `v4.1.9`), and Cursor (`3.15.19` to `3.16.17`). Only the Claude Code and Kiro
  CLI releases touched a validated surface; the OpenCode, Cline, and Cursor
  deltas were bookkeeping only.
- **Kiro CLI inventory covers `AGENTS.md` steering** (#1356). Kiro CLI 2.18.0
  loads nested `AGENTS.md` files as steering context from anywhere in the
  workspace tree, so the tool inventory and release baseline now list
  `AGENTS.md` and the `agents_md` validator (AGM rules) for Kiro. No validation
  behaviour change - agnix already validated those files.

## [0.48.1] - 2026-08-15

### Changed
- **Tool release and spec baselines** (#1354). Advanced the tracked releases for
  Claude Code (`v2.1.226` to `v2.1.229`), OpenCode (`v1.18.15` to `v1.18.17`),
  Kiro CLI (`2.16.0` to `2.17.0`), Cline (`v4.1.6` to `v4.1.8`), Cursor
  (`3.15.6` to `3.15.19`), Gemini CLI (`v0.54.4` to `v0.55.1`), and amp (news
  marker `size-the-orbs-of-production` to `global-plugins-and-skills`), plus the
  `cursor-environment` spec hash. Registered the `output_style`, `gemini_agent`,
  and per-client skill validators in the tool inventory and filled in the
  matching config surfaces and rule prefixes (`CC-OS`, `MCP`, `OC-SK`, `CR-SK`,
  `GM-AG`) in `knowledge-base/RESEARCH-TRACKING.md`. Watcher bookkeeping only -
  no validation behaviour changes.

### Fixed
- **Skill directory size exclusions** (#1360). AS-015 now omits paths matched
  by top-level `exclude` or `[files].exclude` when calculating the 8 MB skill
  directory total, while continuing to validate the rest of the skill.
- **CC-MEM-001 false positive when several paths are passed on the command
  line** ([#1368](https://github.com/agent-sh/agnix/issues/1368)). The
  workspace root came from the parent of the first path, so a file in a
  subdirectory listed first became the root and `CLAUDE.md`'s root-relative
  `@imports` were reported as escaping the project. Since pre-commit passes
  matched files in sorted order, `.claude/...` sorted ahead of `CLAUDE.md` and
  the same tree passed or failed depending on argument order. The root is now
  the deepest common ancestor of every path, walked up to the nearest `.git` or
  `.agnix.toml` marker, so results no longer depend on argument order or on
  which files a commit happens to touch.
- **Linux x86_64 release binary unusable on glibc older than 2.39**
  ([#1371](https://github.com/agent-sh/agnix/issues/1371)). The x86_64 gnu
  build ran natively on `ubuntu-latest`, so it linked the runner's glibc and
  failed at load time with `version 'GLIBC_2.39' not found` on Debian bookworm,
  RHEL/Rocky 9, and Ubuntu 22.04. Both gnu targets now build through `cross`
  against an old sysroot (currently `GLIBC_2.18`), a release gate fails the
  build if any binary needs newer than `GLIBC_2.31`, and `npm install -g agnix`
  plus `scripts/download.sh` probe the downloaded binary and retry with the
  static musl archive when the host cannot load it.

### Security
- **Dependency lockfile bumps (website + VS Code extension)**: js-yaml
  GHSA-5p4m-2wfm-xmqj (quadratic `!!omap` complexity) and nanoid
  GHSA-2v37-7h3g-55p8 (zero-size generator loop). Lockfile-only; no manifest
  range changes.

## [0.48.0] - 2026-08-09

### Fixed
- **Claude Code skill and hook schema compatibility**. Accept skills without
  explicit `name` or `description`, validate the documented `disallowed-tools`
  field with the existing Claude tool vocabulary, and parse prompt-hook
  `continueOnBlock` as a boolean.
- **Claude Code specification baselines**. Advance the reviewed hooks, memory,
  plugins, skills, and subagent documentation hashes after auditing the current
  validation contracts.

## [0.47.0] - 2026-08-08

### Added
- **CC-SET-022 and CC-SET-023**. Validate Claude Code 2.1.224's `crossSessionInbound` and `dialogExpiry` enums. Rule count 445 -> 447.

### Changed
- **Tool release baselines**. Advanced Claude Code to `v2.1.226`, Codex CLI to `rust-v0.147.0`, OpenCode to `v1.18.15`, Cline to `v4.1.6`, Cursor to `3.15.6`, Gemini CLI to `v0.54.4`, and Amp's release marker to `size-the-orbs-of-production` after reviewing their current validated surfaces.
- **Dependency refresh**. Updated `rmcp` to `3.1.2`, `ignore` to `0.4.33`, and `similar` to `3.1.2`.
- **CI action refresh**. Updated `actions/setup-node` to `7.0.0`, `github/codeql-action` to `4.37.6`, `softprops/action-gh-release` to `3.0.2`, and `actions/attest` to `4.2.2`, keeping synchronized action families and SHA assertions in lockstep.

### Fixed
- **Claude Code 2.1.224 credential masking compatibility**. Extend CC-SET-012 for structured environment extraction, JWT-aware `decode` and `maskClaims`, AWS credential pairs, and SigV4 policies.
- **Codex 0.147 plugin name compatibility**. Accept dotted legacy plugin names while rejecting leading, trailing, and repeated dots.

## [0.46.0] - 2026-08-05

### Added
- **CC-SET-021: Ineffective Project Remote Control Auto-start**. Claude Code 2.1.222 no longer honors `remoteControlAtStartup: true` in project settings; agnix now warns on the ignored value while allowing project-level `false` and managed settings. Rule count 444 -> 445.

### Changed
- **Tool release baselines**. Advanced Claude Code to `v2.1.222`, OpenCode to `v1.18.13`, Cline to `v4.1.4`, Cursor to `3.14.27`, the Agent Skills specification to `217be548739f`, and Amp's release marker to `attach-anything` after reviewing their current release notes and validated configuration surfaces (closes #1311, #1312, #1313, #1316, #1317, #1318, and #1319).

### Fixed
- **Claude Code credential protection compatibility**. Extend CC-SET-012 for environment-variable masking added in 2.1.199 and file masking added in 2.1.221, including ECMAScript extraction validation, structured file controls, injection host lists, environment variable names, and `allowPlaintextInject`; accept mask-only fields that Claude Code ignores on `deny` entries; accept the newly documented `skills: "."` plugin-root path under CC-PL-007.
- **Agent Skills metadata type enforcement**. Reject non-map `metadata` and metadata entries with non-string keys or values, matching the clarified Agent Skills specification instead of silently coercing YAML scalars.

### Security
- **Undici 7.29.0**. Refresh both npm lockfiles for the upstream cache-control, request-header, retry-response, and cookie validation security fixes from Dependabot PR #1314.

## [0.45.0] - 2026-08-01

### Added
- **CUR-020: Ignored Plain Markdown Cursor Rule**. Cursor now explicitly documents that project rules under `.cursor/rules/` must use `.mdc`; plain `.md` files are ignored. agnix reports the silent failure and suggests renaming the file. Rule count 443 -> 444.

### Fixed
- **Cursor 3.14 configuration compatibility**. Accept parameterized subagent model IDs such as `composer-2.5[]` and `claude-opus-5[effort=high]`; validate prompt hooks as non-empty strings; accept comments and enforce the full published `environment.json` schema; and infer HTTP transport for documented URL-only servers in `.cursor/mcp.json`, including MCP-017 HTTPS enforcement for remote endpoints (closes #1306).
- **Spec Drift Sentinel HTML noise**. Hash canonical Markdown/raw source documents instead of rendered site chrome, monitor MCP overview/schema/component sources at `2026-07-28`, compare newly detected MCP releases directly, and add Cursor MCP documentation to drift coverage (closes #1305).

### Changed
- **Tool release baselines**. Advanced Cursor to `3.14.7`, Gemini CLI to `v0.53.1`, and Kiro CLI to `2.16.0` after reviewing their validated configuration surfaces. Gemini's patch is error-reporting only; Kiro adds `/tangent` and context display without changing persisted config (closes #1307, #1308).

## [0.44.0] - 2026-07-31

### Added
- **XP-009: Codex Instruction Chain Exceeds project_doc_max_bytes**. Codex's 32 KiB `project_doc_max_bytes` cap is cumulative across the instruction chain, not per-file - it "stops adding files once the combined size reaches the limit". XP-007 checks each `AGENTS.md` in isolation, so a project split across several mid-size files was truncated with no diagnostic at all. The new project-level rule builds the chain the way Codex discovers it (root down, at most one file per directory, `AGENTS.override.md` before `AGENTS.md`), sums root-first, and reports on the file where the running total crosses the limit - that file and everything deeper is what Codex drops. Rule count 442 -> 443 (closes #1289).
- **`args` on command hooks**. The exec-form field - "When present, `command` is resolved as an executable and spawned directly with `args` as the argument vector, with no shell involved" - was absent from the schema, so it was silently ignored and two rules could not tell exec form from shell form.

### Removed
- **CC-SK-003 (Context Without Agent)**. The rule errored when `context: fork` had no `agent` field and shipped an unsafe autofix inserting `agent: general-purpose`. The skills reference states "The `agent` field specifies which subagent configuration to use... **If omitted, uses `general-purpose`**", so the rule demanded that users restate a default the tool already applies. Rule count 443 -> 442.
- **CC-HK-019 (Deprecated Setup Event)**. The rule warned that the `Setup` hook event was deprecated in favor of `SessionStart` and shipped an unsafe autofix that rewrote the event key. `Setup` is not deprecated: it is documented as a current event that fires on `--init-only` and on `--init`/`--maintenance` in `-p` mode, with its own matcher set (`init`, `maintenance`), exit-code row, and decision-control entry. `SessionStart` fires on every session begin/resume, so applying the "fix" silently changed *when* a hook ran. The rule cited no upstream deprecation notice when it was added. Rule count 444 -> 443. Follows the origin-less-rule removal precedent from PR #979.

### Fixed
- **COP-005 rejected the documented `excludeAgent` value and autofixed it wrong**. The valid values are `code-review` and `cloud-agent`; agnix listed `coding-agent`, which was never upstream - so the doc's own value errored, and the unsafe autofix rewrote a *correct* value into the invalid one. `coding-agent` is retained as a deprecated alias so configs written against agnix's previous wrong advice keep validating, reported at info level rather than accepted silently, and kept out of the autofix candidate list so the fixer can never write it. Fixed across the validator, all 12 locale files, both `rules.json` copies, and the knowledge-base docs.
- **COP-003 rejected comma-separated `applyTo`**. "You can specify multiple patterns by separating them with commas", with `applyTo: "**/*.ts,**/*.tsx"` as the doc's own example. The whole string went to `glob::Pattern`, so every such config errored. A correct brace/bracket-aware splitter already existed with 18 passing tests but was marked `#[allow(dead_code)] // reserved for future use` and never called.
- **CUR-004 rejected comma-separated `globs`**. Same class as COP-003, same upstream wording ("Separate multiple patterns with commas"). This one was *intermittently* wrong, which is why it survived: the doc's literal example `docs/**/*.md, docs/**/*.mdx` happens to parse as one pattern, while `src/**, tests/**` does not.
- **CUR-010 required `version` in `.cursor/hooks.json`**. It is documented with a default of `1` and several of the doc's own examples omit it. Now optional, and type-checked as a number (not an integer) only when present.
- **CUR-012 required `command` on prompt hooks**. "Prompt hooks use an LLM to evaluate a natural language condition" and carry `prompt` instead - the doc's example has only `type`, `prompt`, `timeout`. CUR-018 already checked `prompt` for those.
- **CUR-016 required `install` in `.cursor/environment.json`**. The published schema has no `required` array at all (`definitions.common`) and `required: []` (`definitions.container`), and the setup page's own snapshot example omits `install`. Terminal entries now require only `command` (`name`/`description` are optional per both `oneOf` branches, and the array branch is accepted), and `update` - absent from the schema, which sets `unevaluatedProperties: false` - is reported as renamed to `install` rather than accepted as valid.
- **Cursor hook `timeout` suggestions said milliseconds**. The option is "Execution timeout in **seconds**".
- **CC-MEM-014 fired on Cursor `.mdc` files**. `ClaudeMdValidator` is registered for `FileType::CursorRule` for its generic prose checks, so a `.cursor/rules/*.mdc` file was reported as `CLAUDE.md has N non-empty lines, exceeding the recommended 200 line limit` - wrong filename, wrong threshold (Cursor documents 500), wrong tool attribution. Now scoped to Claude memory files.
- **Stale evidence URLs for 18 rules**. `docs.github.com/en/copilot/customizing-copilot` 301-redirects and `docs.cline.bot/features/cline-rules/overview` 308-redirects; both are updated in `rules.json` and `.github/spec-baselines.json`, so those two sentinel sources can match again.
- **`AGENTS.override.md` was not recognized as an instruction file**. Codex checks it before `AGENTS.md` in each directory, but `is_instruction_file()` did not list it, so it was invisible to every cross-platform rule. This also made the `AGENTS.override.md` handling added to XP-007 in the previous release unreachable in practice.
- **CC-SK-009 miscounted dynamic injections in both directions**. It counted raw `` !` `` occurrences, so inert `` KEY=!`cmd` `` forms inflated the count (the doc: a `!` following another character "is left as literal text and the command does not run"), while ` ```! ` fenced blocks - where every line is a command - counted as zero. Counting now honors both documented forms and ignores plain fences.
- **CC-SK-012/CC-SK-016 recognized only `$ARGUMENTS`**. The substitution table documents four forms; a body using the `$N` shorthand or a `$name` declared in `arguments` was reported as ignoring its own arguments, and `$0` escaped CC-SK-016 entirely. The `arguments` frontmatter field is now parsed so named placeholders can be resolved. The shorthand is matched as a single digit, matching the documented examples, so `${CLAUDE_SKILL_DIR}`, `x$3y`, and prose amounts like `$500` are not mistaken for positional arguments.
- **CC-HK-028 flagged the exec form the doc recommends**. `${user_config.*}` is rejected only in shell form: "Plugin hooks additionally substitute `${user_config.*}` values, **in exec form only**". The rule fired regardless of `args`, so `{"command": "${user_config.formatter}", "args": ["--fix"]}` errored.
- **CC-HK-008 skipped scripts named in `args`**. In exec form the script sits in `args` while `command` names an interpreter, so exec-form hooks - the form the doc recommends for path placeholders - got no script-existence checking at all.
- **AS-013 only inspected `references/` paths**. The spec scopes skill resources to "`scripts/`, `references/`, or `assets/`" and uses `scripts/extract.py` in its own example, so deep `scripts/` and `assets/` paths were invisible. Git ref paths stay excluded.
- **AS-017 rejected Claude Code display labels**. Claude Code decouples `name` from the directory ("`name` sets only the display label... the command still comes from the directory or file name"), and a plugin skill's `name` deliberately replaces the last command segment - the reference's own `name: fancy` in `skills/review/` example errored. Scoped out for Claude Code skills, following the AS-008 precedent; the agentskills.io baseline still requires the match.
- **CC-PL-002 checked four of eight directories**. The doc names `commands/`, `agents/`, `skills/`, `workflows/`, `output-styles/`, `themes/`, `monitors/`, and `hooks/` as forbidden inside `.claude-plugin/`.
- **CC-PL-007/CC-PL-008 checked four of ten path fields**. `workflows`, `mcpServers`, `outputStyles`, `lspServers`, `experimental.themes`, and `experimental.monitors` accepted absolute paths, `..` traversal, and `.claude-plugin/` targets unchecked. Dotted `experimental.*` keys are now traversed, which a plain field lookup could not do.
- **XP-007 ignored `AGENTS.override.md`**. Codex reads it first in each directory, so it draws on the same `project_doc_max_bytes` budget; the code comment claiming Codex "reads this file, not local/override variants" was contradicted by the current guide. The cap is cumulative across the root-to-cwd chain while this check remains per-file - noted in the rule docs as a known gap.
- **AGM-006's suggestion contradicted upstream**. It advised consolidating files, while Codex documents root-down concatenation with nearest-file-wins precedence and recommends splitting across nested directories to stay under the byte cap.
- **MCP-008 flagged the current protocol revision**. `2026-07-28` is now the current MCP revision and the unversioned `/specification` URL serves it, but agnix compared against a single pinned default of `2025-11-25`. With no revision pinned, both are now accepted: the two are behaviorally incompatible rather than sequential (2026-07-28 drops the `initialize`/`initialized` handshake and `Mcp-Session-Id` sessions), so a config written for either is legitimately current and demanding one would only move the false positive onto the other. Pinning `[spec_revisions] mcp_protocol` still enforces exactly one revision and keeps the autofix; the unpinned diagnostic now names every accepted revision instead of claiming a single one is required. A revision outside the current set is still reported.
- **CC-SK-001's message listed a stale alias set**. It advertised only `sonnet, opus, haiku, inherit, or claude-*` after the accepted list had been widened.
- **`codex-cli-agents-md` source URL was dead**. `https://developers.openai.com/codex/guides/agents-md/` 308-redirects to `https://learn.chatgpt.com/docs/agent-configuration/agents-md` - the doc moved host and site, so the Spec Drift Sentinel baseline for that source could never match again. Updated in `spec-baselines.json`, in all 20 affected `evidence.source_urls` entries, and across the knowledge-base docs.
- **Parenthesized tool arguments were shattered by tokenization**. `tools: Agent(worker, researcher), Read, Bash(npm run test:*)` - the sub-agents reference's own verbatim example - reported `Unknown tool 'researcher)'`, `'run'`, and `'test:*)'` under CC-AG-009/010, because the string deserializer split on commas and spaces before parentheses were stripped. The skill validator already had a paren-aware tokenizer; it is now shared as `validation::split_tool_list` so `allowed-tools`, `tools`, and `disallowedTools` cannot drift apart again.
- **CC-AG-004 rejected `auto` and `manual`, and accepted the undocumented `delegate`**. The permission-modes reference documents six modes (`default`, `acceptEdits`, `plan`, `auto`, `dontAsk`, `bypassPermissions`) plus `manual` as a CLI alias for `default` (v2.1.200+). `delegate` appears in neither that reference nor sub-agents and was added without a cited source, so it is no longer accepted.
- **CC-AG-003/CC-SK-001 rejected documented model values**. `model` "Accepts the same values as the `--model` flag", so `default`, `best`, `fable`, `opusplan`, `sonnet[1m]`, and `opus[1m]` are all valid and were all erroring. The alias list is now shared between the agent and skill validators rather than duplicated.
- **MCP-020 warned on two valid capability keys**. `tasks` is in the 2025-11-25 capability-negotiation table - the revision agnix already pins - and `extensions` was added in 2026-07-28. Note the spec calls capabilities an open set ("any server can define its own, additional capabilities"), so this rule is advisory.
- **CC-MEM-001 rejected absolute and home-directory imports**. The memory reference states "Both relative and absolute paths are allowed" and prescribes `@~/.claude/my-project-instructions.md` as the way to share personal instructions across git worktrees; Claude Code gates external imports behind a one-time approval dialog rather than rejecting them. Existence is still checked, and the path-shape guard is retained for non-memory files under REF-001, where no spec sanctions escaping the project root.
- **CC-MEM-003 allowed two more hops than documented**. The doc says "a maximum depth of four hops"; the limit was 5 and the check is `depth + 1 > MAX`, so the diagnostic first fired at six.
- **`.claude/rules/` was only validated one level deep**. The doc says "All `.md` files are discovered recursively, so you can organize rules into subdirectories like `frontend/` or `backend/`", but both the file-type detector and the validator required `rules/` to be the immediate parent. Nested rule files got no validation at all - CC-MEM-011/012 never ran on them.
- **CC-HK-025 rejected the documented `fork` SessionStart matcher**. `fork` covers `--fork-session` with `--resume`/`--continue`, the `/fork` background copy, and `/branch`. It was missing from the known-value list, so a valid hook config was flagged. (`resume` stays valid: before Claude Code v2.1.214 a forked session reported `resume`.)
- **CC-PL-015 flagged additive and merge-semantics plugin fields as shadowing**. The rule warned that a default component folder was ignored whenever the matching manifest key was present, but the plugins reference splits those keys three ways: `skills` **adds** to the default (the default `skills/` directory is always scanned), while `hooks`/`mcpServers`/`lspServers` have their own merge rules. Neither can shadow, so both `skills` and `hooks` produced false warnings on plugins that kept their default folder. The rule now checks only the six documented replace-semantics fields, which also closes a coverage gap: `workflows`, `outputStyles`, `experimental.themes`, and `experimental.monitors` were never checked. Folder names that differ from their manifest key are handled (`outputStyles` -> `output-styles/`, `experimental.*` -> root-level `themes/`, `monitors/`).
- **Spec Drift Sentinel pointed maintainers at 15 rule IDs that do not exist**. `.github/spec-baselines.json` mapped `claude-code-subagents` to `CC-SA-001`..`007`, `github-copilot` to `GH-001`..`004`, and `cline-rules` to `CLINE-001`..`003` - none of which were ever in this repo; the real rules are `CC-AG-*`, `COP-*`/`CP-SK-*`, and `CLN-*`/`CL-SK-*`. It also still listed `AS-014`, removed in PR #979. Every drift issue rendered these straight into the "rules may need review" list, sending the reader to rules they could not look up. Mappings are now derived from each rule's own evidence URLs, and a new `test_spec_baseline_rule_ids_exist` parity test fails CI if an unknown ID is ever added.
## [0.43.0] - 2026-07-31

### Changed
- **`validation::is_valid_mcp_tool_format` accepts the server-only MCP form**. The function is in the Public/Unstable tier and its signature is unchanged, but it now returns `true` for `mcp__<server>` where it previously returned `false`, so a downstream caller relying on the stricter behavior will see a change. Whitespace in the server segment is newly rejected.

### Fixed
- **`[[overrides]]` had no effect on any skill rule**. Reported as Windows-specific path matching, but the platform was incidental: `SkillValidator`'s internal `ValidationContext` stored the `&LintConfig` that `PerFileLintConfig` derefs to, so the per-file override layer was discarded before any `is_rule_enabled` call. Every AS-* and CC-SK-* rule ignored `[[overrides]]` on all platforms, with no way to suppress one for a single file. The context now holds the per-file view, and an end-to-end regression test covers the case (closes #1277).
- **CC-SK-008/CC-AG-009/CC-AG-010 rejected the documented server-only MCP form**. `mcp__playwright` errored while the doc-equivalent `mcp__playwright__*` passed, even though the permissions reference lists both as valid ways to name every tool from one server. Both forms are now accepted. A glob in the server segment (`mcp__supabase-*`, `mcp__*`) is still rejected, since a rule must name a specific configured server, and the tool segment may still glob (`mcp__github__get_*`).
- **Unknown-tool false positives on current built-in tools**. `Workflow`, `Artifact`, `ReportFindings`, `SendUserFile`, and `EndConversation` are in the built-in tools reference but were missing from CC-SK-008's known-tools list. CC-AG-009/010's list was further behind - 26 documented tools absent, including the `Cron*`/`Task*` families, `PowerShell`, `LSP`, `ToolSearch`, and the worktree and MCP-resource tools - so a subagent declaring any of them failed. Tools that subagents never receive stay listed: Claude Code filters those from the resolved pool rather than rejecting the name.

## [0.42.0] - 2026-07-31

### Added
- **OC-DEP-007: Deprecated Reference Field**. The published OpenCode schema marks the top-level `reference` key as `@deprecated Use 'references' field instead`; the new rule warns and offers a safe autofix rename. Rule count increased from 443 to 444.

### Fixed
- **JetBrains `SKILL.md` highlighting**. Register `SKILL.md` with the bundled Markdown language and declare the Markdown plugin dependency, restoring syntax highlighting and Markdown editor features in supported JetBrains IDEs.
- **Codex 0.146 config compatibility**. Accept `shell_environment_policy.filters`, validate its `include`/`exclude` actions and legacy-list conflicts, recognize the four new feature flags, validate structured `features.non_prefixed_mcp_tool_names`, and refresh the managed `requirements.toml` allowlist without the removed `allowed_permissions` key.
- **Codex Agent Plugins compatibility**. Recognize schema-discriminated Agent Plugins 1.0 root `plugin.json` manifests, validate required metadata types, inspect Codex `apps`, `hooks`, and `interface` fields under `extensions.com.openai`, accept all supported hooks forms, stop after unsupported schemas, and avoid Claude plugin location false positives.
- **OpenCode MCP environment validation**. Validate local server `environment` maps as string-to-string objects and reject the unsupported `env` spelling that OpenCode ignores.
- **Cursor `workspaceOpen` hooks**. Recognize the documented hook event without a CUR-011 unknown-event warning.
- **Rule-count bookkeeping now covers every file CI validates**. `scripts/check-rule-counts.py` enforced the rule total in 13 locations that `scripts/sync-rule-bookkeeping.js` never wrote — the six editor/website docs, the per-category tables in `knowledge-base/INDEX.md` and `knowledge-base/VALIDATION-RULES.md`, and the `SPEC.md` table — so every rule addition failed the "Rule count table check" step until someone hand-patched the numbers. The checker gained a `--fix` mode (it already owns the category-to-label maps, so duplicating them in the sync script would have guaranteed drift) and the sync script now invokes it. The Auto-Fix column is also validated for the first time, which surfaced pre-existing drift: Claude Skills read 13 against 11 autofixable rules.
- **Deprecated-key autofix no longer produces a duplicate key**. OC-DEP-001/002/003 (and the new OC-DEP-007) offered a rename fix unconditionally, so running `--fix-safe` on a config that already contained the replacement key emitted both: `{"mode": "agent", "agent": {}}` became `{"agent": "agent", "agent": {}}`. The rename is now only offered when the replacement key is absent; when both keys are present the diagnostic still fires but carries no fix, since merging the two values is a judgment call about which one wins.
- **OC-004/OC-CFG-003 false positives on five current OpenCode config keys**. `attachment`, `reference`, `references`, `shell`, and `tool_output` are all present in the published `https://opencode.ai/config.json` schema but were missing from agnix's known-key allowlist, so each one produced a pair of spurious "unknown config key" warnings on a perfectly valid `opencode.json`. Found by diffing the allowlist against the live schema rather than reading release notes — the notes for v1.18.6/v1.18.7 are desktop-UX only and mention none of these keys.

### Changed
- **Tool release baselines (2026-07-30 sweep)**. Advanced Codex CLI to `rust-v0.146.0`, OpenCode to `v1.18.10`, Cursor to `3.13.25`, Kiro CLI to `2.15.0`, Cline to `v4.0.12`, Gemini CLI to `v0.53.0`, and amp to `amp-labs-westpac` after reviewing the validated surfaces (closes #1267 through #1273).
- **OpenCode release baseline advanced to v1.18.7**. v1.18.6 and v1.18.7 contain no changes to a validated config surface (repository cache fix, client-API compatibility, macOS titlebar inset, command palette, project-selector scrolling).

## [0.41.1] - 2026-07-27

### Fixed
- **CC-HK-008 false positive on script paths containing spaces**. The script-path patterns matched `[^\s"']+`, so a hook command pointing at `/Applications/My App.app/Contents/hook.js` matched only the tail after the space and was reported missing as `App.app/Contents/hook.js`. Quoting did not help — double quotes, single quotes, and backslash escapes all failed identically. `command` strings are now split into shell words that honor all three forms before script paths are matched, so a quoted or escaped path is taken whole. An unquoted space stays split, since it is genuinely ambiguous without a shell. Nested fragments such as `bash -c "python script.py"` still have the path picked out of them, and the URL, glob, and regex exclusions are unchanged (closes #1259).

### Changed
- **Dependency refresh**. Updated `serde_json` to `1.0.151` and `thiserror` to `2.0.19`. `thiserror-impl` 2.0.19 moved to `syn` 3.x, so `syn` joins the `[bans.skip]` duplicate allowlist in `deny.toml` alongside the other proc-macro crates that span two majors.
- **CI action refresh**. Advanced all four `github/codeql-action` pins to `v4.37.3` and `actions/setup-python` to `v7.0.0`. The CodeQL pins must move together: `init` and `analyze` reject a split, failing with `Loaded a configuration file for version '4.37.1', but running version '4.37.3'`, so `upload-sarif` in `test-action.yml` is bumped alongside them.

### Security
- **Cleared all open high-severity npm advisories in both lockfiles.** `website/`: `fast-uri` to `3.1.4` (GHSA-v2hh-gcrm-f6hx, GHSA-4c8g-83qw-93j6), `brace-expansion` to `5.0.8` (GHSA-3jxr-9vmj-r5cp), `js-yaml` to `4.3.0` (GHSA-52cp-r559-cp3m), `shell-quote` to `1.10.0` (GHSA-395f-4hp3-45gv), and `svgo` to `3.3.4` (GHSA-2p49-hgcm-8545). `editors/vscode/`: `fast-uri` to `3.1.4`, `brace-expansion` to `5.0.8`, `js-yaml` to `4.3.0`, and `linkify-it` to `5.0.2` (GHSA-v245-v573-v5vm). Lockfile-only; no manifest ranges changed and no major upgrades pulled in.

## [0.41.0] - 2026-07-26

### Added
- **CC-SET-017: Non-boolean sandbox.filesystem.disabled Setting**. Claude Code v2.1.216 added a strict boolean setting that disables filesystem isolation while preserving network isolation; the new rule catches quoted and other non-boolean values.
- **CC-SET-018: Non-boolean emojiCompletionEnabled Setting**. Claude Code v2.1.217 added a strict boolean setting for named emoji completion; the new rule catches non-boolean values.
- **Claude Code v2.1.218-v2.1.219 validation**. Added CC-AG-020 for colon-containing agent names, CC-SET-019 for non-boolean `sandbox.network.strictAllowlist`, and CC-SET-020 for invalid `workflowSizeGuideline` values.
- **KR-AG-014: Invalid Kiro agent permission**. Kiro CLI 2.14 universal agent profiles now validate permission capabilities, effects, match patterns, and exclusions. Rule count increased from 437 to 443.

### Changed
- **Tool release baselines (2026-07-26 sweep)**. Advanced amp to `event-driven-orbs`, Claude Code to `v2.1.220`, OpenCode to `v1.18.5`, Kiro CLI to `2.14.0`, Cline to `v4.0.11`, Cursor to `3.13.10`, and Gemini CLI to `v0.52.0`; confirmed Codex CLI `rust-v0.145.0` and the other tracked markers remain current (closes #1238, #1239, #1240, #1241, #1242, #1243, #1244, and #1245).
- **Claude Code skill frontmatter compatibility**. Boolean skill fields now accept the documented case-insensitive boolean aliases, and the v2.1.218 `background` field is recognized.
- **Tool release baselines (2026-07-20 sweep)**. Advanced Claude Code to `v2.1.215`, Codex CLI to `rust-v0.144.6`, OpenCode to `v1.18.3`, Kiro CLI to `2.13.0`, Cline to `v4.0.10`, Cursor to `3.12.17`, Gemini CLI to `v0.51.0`, and amp to `subscriptions` after reviewing the current release notes (closes #1217, #1218, #1219, #1220, #1221, #1222, #1223, and #1234).
- **Dependency and CI action refresh**. Updated `toml` to `1.1.3`, `clap` to `4.6.2`, `rust-i18n` to `4.2.1`, `regex` to `1.13.1`, and `ignore` to `0.4.30`; refreshed the pinned cargo-deny, CodeQL, setup-java, and taiki-e action revisions. The `rust-i18n` update removes the deprecated transitive `serde_yaml` package.

### Fixed
- **Codex 0.145 config compatibility**. Accept the four new feature flags and `tui.resume_cwd`, and evolve CDX-CFG-029 for the unified positive-integer agent concurrency limit. The current `agents.max_concurrent_threads_per_session` field and legacy `agents.max_threads` alias now work with `multi_agent_v2` without the obsolete conflict diagnostic.
- **Claude Code hook compatibility**. Recognize the v2.1.219 `DirectoryAdded` hook event without an unknown-event false positive.
- **Kiro 2.14 universal agent compatibility**. Validate nested Markdown or JSON profiles under `.kiro/agents/`, derive omitted agent names from relative paths, and resolve nested subagent references.
- **Cline release tracking**. Filter the mixed GitHub release feed to the core `vX.Y.Z` train so desktop, CLI, and SDK releases no longer produce false tool-release issues.
- **Cline UTF-8 BOM compatibility**. Parse BOM-prefixed Cline rules, workflows, and skill frontmatter so validation matches Cline's current parser behavior instead of silently skipping scoped rules.
- **CodeQL action version consistency**. Pin CodeQL initialization, analysis, and SARIF upload to the same `v4.37.1` revision, preventing mixed-version configuration failures.

## [0.40.0] - 2026-07-16

### Added
- **OC-CFG-014: Invalid subagent_depth Value** (#1214). OpenCode v1.18.2 added a top-level `subagent_depth` field (`Schema.optional(NonNegativeInt)`); the new rule warns when the value is present but not a non-negative integer (string, float, bool, negative number). `"subagent_depth"` is also added to `KNOWN_TOP_LEVEL_KEYS` so valid v1.18.2 configs no longer trigger the OC-004/OC-CFG-003 unknown-key false positive. Source: https://github.com/anomalyco/opencode/releases/tag/v1.18.2. Rule count 436 → 437. Closes #1214.

## [0.39.0] - 2026-07-16

### Added
- **CC-SET-016: Deprecated Tool-Scoped Permission Rule Form** (#1208). Claude Code v2.1.210 added a startup warning for `Write(path)`, `NotebookEdit(path)`, and `Glob(path)` permission rule forms; the new rule warns on their presence in any of the three settings files and suggests `Edit(path)` or `Read(path)` instead. Rule count 435 → 436.

## [0.38.0] - 2026-07-15

### Added
- **CC-SET-014: autoMode Setting Ignored in settings.local.json** (#1203). Claude Code v2.1.207 stopped reading `autoMode` from repo-resident `.claude/settings.local.json`; the new rule warns when the key is present there so users move it to `~/.claude/settings.json`.
- **CC-SET-015: Dead pluginConfigs in Project-Level Settings** (#1203). Claude Code v2.1.207 removed support for `pluginConfigs` in project-level `.claude/settings.json` and `.claude/settings.local.json`; plugin option values are now only read from user settings, `--settings` files, and managed settings. The new rule warns on presence in the wrong tier.
- **CC-HK-028: Rejected user_config Interpolation in Shell-Form Command** (#1203). Claude Code v2.1.207 rejects `${user_config.*}` in shell-form hook command strings at load time as a shell-injection fix; the rule flags (error) any command string containing the pattern and directs users to `$CLAUDE_PLUGIN_OPTION_<KEY>` or environment-passing instead. Rule count 432 → 435.

### Changed
- **Tool release baselines (2026-07-15 sweep)**. Advanced Claude Code to `v2.1.207`, Cline to `cli-v3.0.40`, Codex CLI to `rust-v0.144.4`, Cursor to `3.11.19`, and OpenCode to `v1.17.20` (closes #1198 through #1202); the three rule-worthy v2.1.207 changes landed as CC-SET-014/015 and CC-HK-028 above.
- **Tool release baselines**. Triaged the current release-watch batch and advanced Claude Code to `v2.1.206`, Codex CLI to `rust-v0.144.1`, OpenCode to `v1.17.18`, Kiro CLI to `2.12.0`, Cline to `cli-v3.0.39`, Cursor to `3.11.13`, amp to `the-dial`, and Gemini CLI to `v0.50.0` (closes #1181 through #1188). Releases without validated schema changes were classified as runtime, UI, provider, packaging, or news updates.

### Fixed
- **Rust 1.97 CI compatibility**. Apply the new Clippy simplifications in YAML parsing and CLI result destructuring so the warnings-denied Linux gate remains clean.
- **Crossbeam advisory remediation**. Update the locked `crossbeam-epoch` dependency to `0.9.20`, resolving RUSTSEC-2026-0204 in both dependency security gates.
- **Codex 0.144.1 config compatibility**. Accept the current feature and MCP server keys, including session authentication, and recognize the managed `marketplaces` requirements table so valid Codex configuration no longer triggers unknown-key diagnostics.
- **Kiro 2.12 OAuth validation**. Treat `oauth.clientId` as optional for Dynamic Client Registration, validate the new `clientSecret`, `redirectUri`, and `oauthScopes` fields, and enforce documented HTTP loopback redirect forms.
- **Locale mirror parity**. Reconcile the canonical locale files with recently added panic, config-load, and hook-timeout messages, then resync all crate-local copies so the locale parity gate passes on Linux.

## [0.37.5] - 2026-07-05

### Fixed
- **Crates.io package completeness**. Ship the removed-rule lifecycle index inside `agnix-core` and mirror it from `knowledge-base/removed-rules.json`, so published `agnix-core` tarballs verify outside the workspace and downstream crates can publish cleanly.

## [0.37.4] - 2026-07-05

### Added
- **Issue batch: diagnostics, config UX, lifecycle, security taxonomy, and CI portability** (closes #1151, #1159, #1160, #1161, #1162, #1163, #1164). CI now runs the workspace test suite on Linux, Windows, and macOS; Windows-sensitive tests normalize CRLF and canonical paths. Diagnostics now carry optional ranges, text output shows code frames, JSON/SARIF/LSP/WASM preserve spans, SARIF includes fixes, and `--format github` emits GitHub Actions annotations. Added `agnix explain <RULE>` with text/JSON output. `.agnix.toml` now supports `extend`, `[rules.severity]` per-rule overrides, and inline suppressions (`agnix: noqa`, `agnix-disable-next-line`). Rule lifecycle policy is documented, removed `AS-*` rule IDs warn in config, and 37 security-facing rules now carry CWE/OWASP/vulnerability-class metadata that SARIF exports as taxonomies.

## [0.37.3] - 2026-07-04

### Added
- **Release provenance attestations**. Release archive builds now generate GitHub artifact attestations with job-scoped OIDC and attestation permissions, while release publishing keeps write access isolated to the release job.

### Fixed
- **Markdown import scanner performance**. Avoided repeated prefix rescans when extracting `@import` references from large non-code spans, keeping dense-at-sign inputs linear while preserving UTF-8 behavior.
- **Rule suppression config warnings**. Recognized every shipped rule-prefix namespace in `.agnix.toml` validation, avoiding spurious `core.config.unknown_rule` warnings when disabling valid rules.
- **Windows checkout line endings**. Added repository attributes that keep source files LF-normalized across platforms while preserving CRLF for Windows command and PowerShell scripts.
- **npm installer checksum verification**. The npm postinstall downloader now verifies release archive SHA-256 sidecars before extraction, binds sidecar entries to the expected archive filename, streams archive hashing, and cleans temporary artifacts after failed installs.
- **Stale version references in documentation**. Updated project instructions and configuration docs to consistently reference the current release version, so release guidance and user-facing docs match the published version.
- **Security follow-ups** (closes #1149, #1150, #1154, #1155, #1156, #1157, #1158). Hardened MCP validation against handler panics and absolute-path disclosure, extended panic isolation to project-level checks, bound shell checksum parsing to the selected artifact filename, added VS Code release-download redirect host validation, corrected the YAML parser safety comment, and documented the remaining deprecated transitive `serde_yaml` dependency from `rust-i18n`.
- **CLI config and autofix safety followups** (closes #1152, #1153, #1165, #1166, #1167). The CLI now fails non-zero when a discovered or explicitly passed `.agnix.toml` cannot be parsed instead of validating with defaults, skill frontmatter now reports duplicate top-level YAML keys instead of silently applying last-wins parsing, telemetry storage failures are logged at debug level, `agnix-lsp` initializes stderr tracing for startup/config-load visibility, bare `agnix --fix` / `--dry-run` now apply or preview only safe fixes unless `--fix-unsafe` is explicitly selected, and the rule-doc parity test now catches stale inline/table rule IDs such as the removed `AS-010` and `AS-014` references.

## [0.37.2] - 2026-07-04

### Fixed
- **Supply-chain hygiene** (closes #1144). Removed stale `cargo audit` ignores for advisories whose crates are no longer in `Cargo.lock`, realigned the audit and `cargo-deny` advisory policies with `docs/RUSTSEC-ADVISORIES.md`, and moved agnix's direct YAML/frontmatter parser dependency to the maintained `serde_norway` fork while keeping the internal `serde_yaml` crate alias stable. Added regression coverage so the advisory lists and YAML parser package cannot drift silently.
- **Docs website deployment payload**. Reduced the GitHub Pages deploy window from six to three docs versions while keeping all versioned snapshots in the repository, so release docs publish with a smaller Pages artifact and avoid repeated `syncing_files` deployment failures.
- **Security: MCP path confinement and panic hardening**. The MCP `validate_file` and `validate_project` tools now reject client-supplied paths that canonicalize outside the server working directory. Completion helpers clamp raw byte offsets to UTF-8 character boundaries before slicing, project validation converts per-file validator panics into diagnostics, and release builds keep unwinding enabled so one bad file cannot abort an entire scan.
- **Release download integrity and publish gating**. The GitHub Action installer, VS Code extension, JetBrains plugin, and Zed extension now verify release SHA-256 sidecars before using downloaded `agnix`/`agnix-lsp` artifacts. Release tags now run fmt, clippy, and workspace tests before GitHub releases, crates.io publish, or VS Code Marketplace publish can proceed.

## [0.37.1] - 2026-07-04

### Fixed
- **HetCreep validation issue batch** (closes #1121 through #1140). Fixed LSP UTF-16 position/range handling for non-BMP characters, stricter `.agnix.toml` unknown-key rejection with explicit legacy no-op compatibility, character-based skill length checks, lossy non-ASCII AS-004 fix suppression, deterministic diagnostic ordering, and i18n tests that no longer mutate global locale state. Regenerated `.agnix.toml` schemas, added schema/rule-count CI gates, corrected stale rule/version/package/config docs, updated plugin contact metadata, and made `rules.json` / `VALIDATION-RULES.md` parity bidirectional.
- **JetBrains plugin LSP binary path validation**. The **LSP binary path** setting now rejects relative values like `agnix-lsp.exe` and tells users to provide the full absolute executable path, so locked-down Windows users do not silently fall back to the blocked auto-downloaded binary.

## [0.37.0] - 2026-07-02

### Added
- **Claude Code hook schema refresh for v2.1.198** (closes #1106). The Claude hooks validator now recognizes the current hook event set, including `UserPromptExpansion`, `PermissionDenied`, and `PostToolBatch`; treats `PermissionDenied` as a tool/matcher event; supports the current prompt/agent hook event matrix; and validates documented event-specific matcher values. `Notification` matchers now accept the new `agent_needs_input` and `agent_completed` values. Agent hooks use the current 60-second default timeout threshold, while prompt hooks keep the 30-second threshold. Rule count remains 432.

### Changed
- **Tool baselines**: triaged the current release-watch batch and bumped `amp` `custom-agents` -> `read-bigger-threads`, `claude-code` `v2.1.195` -> `v2.1.198`, `cline` `cli-v3.0.31` -> `v4.0.6`, `codex` `rust-v0.142.3` -> `rust-v0.142.5`, `cursor` `3.9.8` -> `3.9.16`, and `opencode` `v1.17.11` -> `v1.17.13` (closes #1104, #1105, #1107, #1108, #1109). Aside from the Claude hook schema changes above, the releases were triaged as model/runtime/UI/provider/news changes outside agnix's current validated config surfaces. `.github/tool-release-baselines.json`, `knowledge-base/RESEARCH-TRACKING.md`, hook rule metadata, generated rule docs, and locales were updated.

### Fixed
- **Dead documentation host in shipped rule-doc URLs** (refs #1099). The docs site is served at `https://agent-sh.github.io/agnix/` (HTTP 200), but several user-facing rule-doc links still hard-coded the pre-migration `https://avifenesh.github.io/agnix` host, which now returns 404. Updated the live host in the LSP diagnostic `code_description` (clickable rule links in IDEs), the SARIF `helpUri` emitted for every rule (CI integrations), the VS Code `showRules`/`showRuleDoc` actions, the Neovim `AgnixShowRuleDoc` command and rule pickers, the npm/VS Code/`agnix-rules` READMEs, and the Docusaurus `url`/`organizationName`/JSON-LD and `robots.txt` sitemap. Historical `website/versioned_docs/**` snapshots and past changelog entries are intentionally left untouched. This is the same broken-doc-link class as the JetBrains Marketplace **Documentation** resource link in #1099 (that link is corrected in the Marketplace web admin, not in-repo).
- **JetBrains plugin: actionable notification when the OS blocks `agnix-lsp` execution** (refs #1102). On locked-down/managed Windows (AppLocker, Windows Defender Application Control, EDR, or antivirus), the OS can refuse to *execute* the auto-downloaded `agnix-lsp.exe` from its user-writable plugin directory, surfacing as `CreateProcess error=5, Access is denied`. Previously this appeared only as a raw `CannotStartProcessException` stack trace. The plugin now detects access-denied launch failures (locale-independent: matches the Win32 `error=5` / POSIX `errno=13`/`EACCES` codes, not localized text) and shows an explanatory notification with "Set Binary Path" and "Troubleshooting" actions, since upgrading the IDE does not resolve an OS-level execution block. The original exception is re-thrown so LSP4IJ's lifecycle handling is unchanged. Documented the workaround in `editors/jetbrains/README.md` and `docs/EDITOR-SETUP.md`.

## [0.36.2] - 2026-06-27

### Fixed

- **JetBrains plugin IDE compatibility through build `262.*`**. Upgraded the plugin build toolchain (Gradle 9.6.1, IntelliJ Platform Gradle plugin 2.17.0), raised `until-build` to `262.*`, and resolve the plugin version from a build-time generated resource (with jar-manifest fallback) so LSP binary version checks work in local development and pass `verifyPlugin` without internal `PluginManagerCore` APIs. Release workflow now runs plugin verification before publish.

## [0.36.1] - 2026-06-27

### Added
- **CC-SET-013: Non-boolean autoMode.classifyAllShell Setting** (closes #1084). Claude Code v2.1.193 added `autoMode.classifyAllShell` to route all Bash/PowerShell commands through the auto-mode classifier. New MEDIUM `claude-settings` rule warns when `autoMode.classifyAllShell` is present with a non-boolean value in `settings.json`, `settings.local.json`, or `managed-settings.json`; strict `true`/`false` values, `null`, and absent keys are accepted.
- **CDX-PL-016: Invalid Dark-mode Logo Path** (closes #1081). Codex CLI `rust-v0.142.2` added local plugin manifest `interface.logoDark` for dark-mode logo assets. New MEDIUM Codex plugin rule validates that `logoDark` starts with `./` and does not traverse outside the plugin root. Rule count 430 -> 432.

### Changed
- **Tool baselines**: completed the release-watch sweep and bumped `amp` `end-of-public-threads` -> `custom-agents`, `claude-code` `v2.1.187` -> `v2.1.195`, `cline` `cli-v3.0.24` -> `cli-v3.0.31`, `codex` `rust-v0.142.0` -> `rust-v0.142.3`, `cursor` `3.8.11` -> `3.9.8`, `gemini-cli` `v0.45.1` -> `v0.49.0`, `kiro` `2.8.0` -> `2.10.0`, and `opencode` `v1.17.7` -> `v1.17.11` (closes #1079, #1082, #1083, #1085, #1086, #1087). Aside from the Claude Code and Codex changes above, the releases were triaged as UI/runtime/provider/model/packaging/news changes outside agnix's current validated config surfaces. `.github/tool-release-baselines.json`, `knowledge-base/RESEARCH-TRACKING.md`, rule metadata, and generated rule docs were updated.

## [0.36.0] - 2026-06-25

### Added
- **CC-SET-012: Invalid sandbox.credentials Setting** (closes #1078). Claude Code v2.1.187 added `sandbox.credentials` to block sandboxed commands from reading credential files and secret environment variables. New MEDIUM `claude-settings` rule validates the documented `sandbox.credentials.files[]` and `sandbox.credentials.envVars[]` shapes: file entries require a non-empty string `path` and `mode: "deny"`, env var entries require a non-empty string `name` and `mode: "deny"`, and no other mode is documented. Validated across `settings.json`, `settings.local.json`, and `managed-settings.json`. Rule count 429 -> 430.

### Changed
- **Tool baseline**: bumped `claude-code` `v2.1.186` -> `v2.1.187` after release-note/source triage. The other v2.1.187 changes are model restrictions, UI behavior, CLI flag/help, runtime bug fixes, and remote-session behavior outside agnix's validated config surfaces. No `ToolVersions` or `SpecRevisions` change required. `.github/tool-release-baselines.json`, `knowledge-base/RESEARCH-TRACKING.md`, rule metadata, and generated rule docs were updated.

## [0.35.0] - 2026-06-24

### Added
- **CC-SET-010: Invalid teammateMode Setting** and **CC-SET-011: Non-boolean respondToBashCommands Setting** (closes #1075). Claude Code v2.1.186 added `iterm2` teammate display mode support and the `respondToBashCommands` setting. New MEDIUM `claude-settings` rules validate `teammateMode` against `in-process|auto|tmux|iterm2` and require `respondToBashCommands`, when present, to be a strict boolean. Claude skill frontmatter allow-listing also accepts the new v2.1.186 aliases `display-name`, `default-enabled`, and `fallback`. Rule count 426 -> 428.
- **CDX-CFG-030: Invalid web_search Mode** (closes #1076). Codex CLI `rust-v0.142.0` added the `indexed` web-search mode and new config-facing surfaces around `orchestrator`, token/rollout/current-time feature config, and multi-agent mode. The Codex config allow-lists now cover those surfaces and `CDX-CFG-030` validates `web_search` against `disabled|cached|indexed|live`. Rule count 428 -> 429.

### Changed
- **Tool baselines**: bumped `claude-code` `v2.1.185` -> `v2.1.186` and `codex` `rust-v0.141.0` -> `rust-v0.142.0` after release-note/source triage. `.github/tool-release-baselines.json`, `knowledge-base/RESEARCH-TRACKING.md`, rule metadata, and generated rule docs were updated.

## [0.34.2] - 2026-06-22

### Fixed
- **Security dependency update**. Updated `quinn-proto` to `0.11.15` via `Cargo.lock` to address `RUSTSEC-2026-0185`, which was reported after the `v0.34.1` release workflow completed.

## [0.34.1] - 2026-06-22

### Fixed
- **AS-004/AS-017 plugin-prefixed skill names**. Skills named with the standard `plugin:skill-name` form now validate each segment independently and compare the parent directory against only the local skill-name segment, eliminating false positives for bundled plugin skills while preserving existing bare-name checks.

## [0.34.0] - 2026-06-21

### Added
- **CC-SET-009: Non-boolean attribution.sessionUrl Setting** (closes #1060). Claude Code v2.1.183 added the `attribution.sessionUrl` toggle for omitting claude.ai session links from commits and PR descriptions created from web or Remote Control sessions. New MEDIUM `claude-settings` rule warns when `attribution.sessionUrl` is present with a non-boolean value in `settings.json`, `settings.local.json`, or `managed-settings.json`; strict `true`/`false` values, `null`, and absent keys are accepted. Rule count 425 -> 426.

### Changed
- **Tool baseline**: `cursor` bumped `3.7.42` -> `3.8.11` (closes #1061). The stable update endpoint still reports `3.8.11`; Cursor 3.8 changelog entries are Automations, Slack/GitHub triggers, cloud-agent computer use, templates, and UI behavior outside agnix's validated Cursor surfaces. No validator, rule, `ToolVersions`, or `SpecRevisions` change required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.

## [0.33.2] - 2026-06-18

### Added
- **CC-SET-008: Non-boolean sandbox.allowAppleEvents Setting** (closes #1055). Claude Code v2.1.181 added the macOS `sandbox.allowAppleEvents` opt-in for sandboxed commands that need to send Apple Events. New MEDIUM `claude-settings` rule warns when `sandbox.allowAppleEvents` is present with a non-boolean value in `settings.json`, `settings.local.json`, or `managed-settings.json`; strict `true`/`false` values, `null`, and absent keys are accepted. Rule count 424 -> 425.

### Changed
- **Tool baselines**: triaged `codex` `rust-v0.140.0` -> `rust-v0.141.0` (closes #1056) as agnix-irrelevant for current validated config surfaces, and `kiro` `2.6.0` -> `2.8.0` (closes #1057) as V3 early-access opt-in without enough stable schema detail for a validator addition. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.
- **Documentation**: carried the generated `v0.33.1` versioned docs snapshot into the release range.

## [0.33.1] - 2026-06-17

### Fixed
- **CC-SK-008 allowed-tools scoped matcher parsing** (closes #1052). `allowed-tools` tokenization now preserves scoped matchers with spaces inside parentheses, such as `Bash(git add *)`, while still supporting normal comma- and space-separated tool lists. Added regressions for the official Claude Code docs example and a comma-separated scoped matcher.

## [0.33.0] - 2026-06-16

### Added
- **CC-SET-007: Non-boolean enforceAvailableModels Setting** (closes #1039). Claude Code v2.1.175 added the managed `enforceAvailableModels` setting for the `availableModels` allowlist. New MEDIUM `claude-settings` rule warns when the key is present with a non-boolean value in `settings.json`, `settings.local.json`, or `managed-settings.json`; strict `true`/`false` values, `null`, and absent keys are accepted. Claude Code v2.1.178 also added parameter-scoped tool examples such as `Agent(model:opus)`, so the Claude agent and skill tool allow-lists now accept the `Agent` tool in those forms. Rule count 423 -> 424.

### Changed
- **Tool baseline**: `codex` bumped `rust-v0.138.0` -> `rust-v0.140.0` (closes #1048). Diffed upstream `codex-rs/core/config.schema.json`; rust-v0.140.0 added the top-level `experimental_realtime_webrtc_call_base_url` key and `apps._default.approvals_reviewer`. The Codex config allow-list and `CDX-CFG-024` validation now cover both without false positives.
- **Tool baseline**: `opencode` bumped `v1.15.13` -> `v1.17.7` (closes #1041). OpenCode v1.17.4 added optional local MCP server `cwd`; `OC-CFG-007` now validates that `cwd`, when present, is a non-empty string while keeping the existing local `command` and remote `url` checks.
- **Tool baselines**: triaged `cline` `v3.88.1` -> `cli-v3.0.24` (closes #1040) and `cursor` `3.7.27` -> `3.7.42` (closes #1047) as agnix-irrelevant for the current validated config surfaces. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.

## [0.32.0] - 2026-06-12

### Added
- **CC-SET-006: Non-boolean disableBundledSkills Setting** (closes #1034). Claude Code v2.1.169 added a `disableBundledSkills` setting (and a `CLAUDE_CODE_DISABLE_BUNDLED_SKILLS` environment variable) that hides bundled skills, workflows, and built-in slash commands from the model. New MEDIUM `claude-settings` rule warns when the key is present with a non-boolean value (quoted `"true"`, numbers, arrays, objects) - only strict `true`/`false` is documented, mirroring the CC-SET-002 `channelsEnabled` shape check. Validated across `settings.json`, `settings.local.json`, and `managed-settings.json`; `null` and absent keys are not flagged. Verified against the v2.1.169 release notes and the code.claude.com settings reference. Covered by 11 unit tests. Rule count 422 -> 423. The other v2.1.169 changes were agnix-irrelevant or already covered (the "CLAUDE.md is too long" threshold now scaling with the model's context window is a Claude Code display change; agnix's CC-MEM-014 200-line SHOULD heuristic is independent of it).

### Changed
- **Tool baseline**: `codex` bumped `rust-v0.137.0` -> `rust-v0.138.0` (closes #1035). Diffed upstream `codex-rs/core/config.schema.json` between the tags; three config-surface changes: (1) new `[features]` key `terminal_visualization_instructions` added to the feature allow-list (CDX-CFG-011 / CDX-CFG-006 no longer flag it); (2) `responses_websocket_response_processed` was removed upstream, so it moved to the older-version tolerance block (still accepted, per the established back-compat policy); (3) `model_reasoning_effort` is no longer a closed enum - rust-v0.138.0 supports model-defined reasoning efforts (any non-empty string the model advertises, openai/codex#26444), so `CDX-CFG-003` now flags only non-string types and empty strings instead of hard-erroring on values outside `none|minimal|low|medium|high|xhigh`. The new `code_mode` object form (`{ enabled, excluded_tool_namespaces }`, openai/codex#26320) needs no change - feature values are not shape-checked. Regression-tested in `test_codex_0_138_0_*`.
- **Tool baselines**: triaged the remaining release-watch issues as agnix-irrelevant and bumped `claude-code` `v2.1.159` -> `v2.1.169` (closes #1034 - see CC-SET-006 above), `cline` `v3.86.2` -> `v3.88.1` (closes #1032), and `cursor` `3.7.12` -> `3.7.27` (closes #1033, covering the 3.7.19/3.7.21/3.7.27 markers appended to the same issue). Cline v3.87.0 through v3.88.1 were model additions, dependency security bumps, an extension-internal MCP settings file-watcher fix, a tester-only debug settings section, and walkthrough packaging - nothing touching the validated `.clinerules`/workflows/hooks/skills surfaces. Cursor's tracked source exposes only a version marker. No `ToolVersions` or `SpecRevisions` change required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.

## [0.31.0] - 2026-06-08

### Changed
- **Performance**: the `agnix`, `agnix-lsp`, and `agnix-mcp` binaries now use [mimalloc](https://github.com/microsoft/mimalloc) as the global allocator on Linux. Linting is allocation-heavy (per-file parse trees, diagnostics, parallel rayon workers), and mimalloc reduces allocator contention versus the default system allocator. Gated behind `cfg(target_os = "linux")`, so macOS and Windows builds are unaffected.
- **Tool baselines**: triaged the release-watch sweep and bumped `cursor` `3.6.31` -> `3.7.12` (closes #1024), `kiro` `2.5.0` -> `2.6.0` (closes #1018), and `gemini-cli` `v0.44.1` -> `v0.45.1` (closes #1017). All three were agnix-irrelevant for current validated config surfaces: Cursor and Gemini publish version markers / patch cherry-picks only, and Kiro 2.6.0's sole config-adjacent change - terminal window titles - is toggled via `/settings display` and is explicitly "not available as a CLI setting" (per the Kiro settings reference), so `.kiro/settings.json` validation is unaffected and the auto-triage `KR-SET-004` candidate was not added. No validator, rule, `ToolVersions`, or `SpecRevisions` change required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.

## [0.30.0] - 2026-06-04

### Changed
- **Tool baseline**: `codex` bumped `rust-v0.136.0` -> `rust-v0.137.0` (closes #1013). Diffed upstream `codex-rs/core/config.schema.json` and refreshed Codex config allow-lists for new `local_thread_store_compression` / `unified_exec_zsh_fork` feature flags plus per-app `approvals_reviewer`, preventing false positives from `CDX-CFG-011` and `CDX-CFG-006`; `CDX-CFG-024` now accepts `auto_review` and validates app-level reviewer overrides. Added `CDX-PL-015` for non-string `.codex-plugin/plugin.json` `skills` fields, which Codex now ignores with a warning. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.
- **Tool baselines**: completed the release-watch sweep and bumped `amp` `end-of-public-threads`, `claude-code` `v2.1.159`, `cline` `v3.86.2` (closes #1010), `codex` `rust-v0.136.0`, `cursor` `3.6.31` (closes #1011), `gemini-cli` `v0.44.1`, `kiro` `2.5.0` (closes #1009), `opencode` `v1.15.13`, and `roo-code` `v3.54.0`. Codex v0.136.0 added current config feature flags and managed `requirements.toml` keys, so the Codex allow-lists, rule evidence, generated rule docs, and regression tests were refreshed; the other tool releases were agnix-irrelevant for current validated config surfaces. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.

## [0.29.0] - 2026-05-30

### Added
- **CC-SK-021: Hardcoded User Directory Path** (closes #832). New MEDIUM/SHOULD `claude-skills` rule flagging hardcoded user-home paths (`/Users/<name>/`, `/home/<name>/`, `C:\Users\<name>\`) in bundled skill content - they leak the author's identity and are non-portable. The `SkillValidator` walks the skill directory and scans the `SKILL.md` body, sibling `.md` bodies (frontmatter skipped), and bundled scripts (`.sh`/`.bash`/`.zsh`/`.fish`/`.py`/`.rb`/`.pl`/`.lua`/`.js`/`.ts`/`.mjs`, or any extensionless file with a `#!` shebang - scanned whole, including the shebang). Placeholder names (`user`, `example`, `foo`, ...) and `<name>`/`${...}`/`{{...}}`/`$HOME` forms are not flagged. Manual fix only (`~/`, `$HOME/`, a project-relative path, or `$PROJECT_ROOT`). Covered by 12 unit/integration tests. Rule count 420 -> 421.

### Fixed
- **`CC-HK-001` no longer flags the `MessageDisplay` hook event** (closes #989). Claude Code v2.1.152 added a `MessageDisplay` hook event (lets hooks transform or hide assistant message text as it is displayed). It was missing from `HooksSchema::VALID_EVENTS`, so a valid `MessageDisplay` hook in `settings.json` tripped `CC-HK-001` "Invalid hook event". Added to the valid-event set; left out of `MATCHER_EVENTS`/`PROMPT_EVENTS` since it is a command-type display hook (so matcher and prompt/agent misuse still flag). Regression-tested in `test_cc_hk_001_message_display_event_valid`.

### Changed
- **Tool baselines**: triaged the auto-opened release-watch issues and bumped `claude-code` `v2.1.142` -> `v2.1.152` (closes #989), `codex` `rust-v0.133.0` -> `rust-v0.134.0` (closes #990), `opencode` `v1.15.10` -> `v1.15.11` (closes #992), `cline` `cli-v3.0.3` -> `cli-v3.0.13` (closes #988), and `cursor` `3.5.33` -> `3.5.38` (closes #991). Aside from the Claude Code `MessageDisplay` fix above, the changes were agnix-irrelevant: Codex `mcp` `oauth`/`env_vars` keys and `profile` config are already covered; OpenCode `headerTimeout`/`modalities` sit under `provider.*` (not the OC-004 top-level allow-list); Cline was TUI-only; Cursor exposes only a version marker. No further validator, rule, `ToolVersions`, or `SpecRevisions` change required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.

## [0.28.1] - 2026-05-24

### Changed
- **Codex config allow-list audited against the upstream schema** (closes #969). Audited the Codex top-level allow-list against `codex-rs/core/config.schema.json` (rust-v0.129.0 through rust-v0.134.0-alpha.3); no valid upstream key was missing, so there are no new false positives.
  - Dropped three keys that appear in no audited schema and are not `[features]` sub-keys: `include_apply_patch_tool` (also removed from the feature-key list), `js_repl_node_path`, and `js_repl_node_module_dirs`.
  - Kept keys that an older Codex version shipped but a newer schema dropped (e.g. `commit_attribution`) for backwards compatibility; the rationale is now documented inline on the list.
  - Net effect: `CDX-004` / `CDX-CFG-006` now flag the dropped keys as unknown, a small typo-detection improvement.

## [0.28.0] - 2026-05-24

### Removed
- **Five `AS-*` rules with no normative origin** (part of #957). A full re-audit of every `AS-*` rule against the current agentskills.io spec and its `skills-ref` reference validator (and, for the platform ones, current Claude Code docs) found five rules with no basis in any spec or vendor doc - they were agnix heuristics producing false positives. Removed: **AS-007** (reserved names - no reserved-name list in spec/validator/Claude docs), **AS-010** ("Use when" literal trigger phrase - spec endorses the *intent* but never the literal phrase), **AS-014** (backslash/Windows path separator - spec is silent on separators), **AS-018** (first/second person in description - spec is silent, and `optimizing-descriptions` actually recommends second-person imperative "Use this skill when…"), and **AS-019** (vague skill name - spec defines name *format* only). Rule count 425 → 420.

### Changed
- **AS-013 corrected to a SHOULD-level warning** (part of #957). The re-audit found AS-013 (file references one level deep) *is* in the agentskills.io spec but as a SHOULD ("Keep file references one level deep"), not a MUST. Its `normative_level` and severity were wrong (MUST/HIGH/error) - corrected to SHOULD/MEDIUM/warning, and the source fixed from `platform.claude.com` to `agentskills.io/specification`.

### Added
- **agentskills.io spec is now tracked by the release watcher** (part of #957). agentskills.io (the source of the `AS-*` rules) publishes no GitHub releases or tags, so a new `commit_repo` + `commit_path` source type in `scripts/check-tool-releases.sh` watches the latest commit SHA touching `docs/specification.mdx` in `agentskills/agentskills`. Any spec change opens a per-tool issue to diff the spec against the `AS-*` rules - complementing the weekly `spec-drift.yml` check. Baselined at the current spec commit.
- **CDX-REQ-000 / CDX-REQ-001: Codex managed `requirements.toml` validation** (closes #965). New `FileType::CodexRequirements` detects Codex's admin-written managed `requirements.toml` (system location: `/etc/codex/requirements.toml` on Unix, `%ProgramData%\OpenAI\Codex\requirements.toml` on Windows; the project `.codex/` directory is deliberately not matched, since Codex never reads `requirements.toml` from there). `CodexRequirementsValidator` adds `CDX-REQ-000` (HIGH, invalid TOML syntax) and `CDX-REQ-001` (MEDIUM, unknown top-level key checked against the 19 documented `ConfigRequirementsToml` keys). Upstream has no `deny_unknown_fields`, so a typo'd managed constraint is silently ignored by Codex and never enforced - `CDX-REQ-001` is the only catch. MVP is parse + unknown-key; cross-field invariants are tracked as a follow-up. Covered by 9 unit tests plus detection tests.
- **Rule count**: 423 -> 425 across all derived locations via `scripts/sync-rule-bookkeeping.js` (`rules.json`, `crates/agnix-rules/rules.json` mirror, `CLAUDE.md`/`AGENTS.md`, `README`/`docs` counts, `plugin`/`skill` metadata, generated website rule pages). Validator count 42 -> 43.

### Changed
- **Tool baseline**: `codex` bumped `rust-v0.130.0` -> `rust-v0.133.0` (closes #959). Diffed upstream `codex-rs/core/config.schema.json` between `rust-v0.129.0` and `rust-v0.133.0` and extended the config-key allow-lists so `CDX-004` / `CDX-CFG-026` do not false-positive on valid `v0.133` configs. Added (additive only - removed upstream keys are kept for older-version tolerance): top-level `apps_mcp_product_sku`, `include_collaboration_mode_instructions`, `model_auto_compact_token_limit_scope`, and the opaque `[desktop]` table; `[features]` `mentions_v2` / `network_proxy` / `plugin_sharing`; `[mcp_servers.*]` `oauth`; `[permissions.network]` `mitm`. New hook events (`SubagentStart`/`SubagentStop`, compact `SessionStart`) were already recognized by `schemas/hooks.rs`; the `FileSystemAccessMode` `deny`-canonical change (openai/codex#23493) and per-profile permission keys have no agnix enum to update. New `[tui]` keys (`pet`/`pet_anchor`) were intentionally not added - TUI display tweaks are on the codex irrelevant list. Regression-tested in `test_codex_0_133_0_*`.
- **Tool baselines**: triaged the auto-opened release-watch issues as agnix-irrelevant and bumped `cursor` `3.4.17` -> `3.5.33` (closes #960) and `opencode` `v1.15.0` -> `v1.15.10` (closes #961). Cursor's tracked source exposes only a version marker; OpenCode's sole change was a desktop-app bugfix. No validator, rule, `ToolVersions`, or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` updated.

### Fixed
- **Claude/platform-specific `AS-*` rules scoped correctly, and AS-012 re-sourced** (part of #957). An audit of every `AS-*` rule against the current agentskills.io spec found four that cited `platform.claude.com` rather than the generic spec: **AS-007** (reserved names), **AS-010** ("Use when" trigger phrase), and **AS-015** (8 MB upload limit) are genuinely Claude/platform-specific (absent from the agentskills.io spec and its reference validator), so they now fire only for Claude Code (and unscoped) skills and are suppressed for known non-Claude clients. **AS-012** (500-line `SKILL.md` body) is the opposite case - it *is* in the agentskills.io spec ("Keep your main `SKILL.md` under 500 lines"), so its evidence was corrected from `platform.claude.com` / `claude-code`-only to `agentskills.io/specification` and it remains a generic rule for all clients.
- **XML-001 no longer flags placeholders in skill/agent frontmatter** (part of #957). The XML balance validator scanned the whole file, so `<name>`/`<X>`-style placeholders in a skill's frontmatter `description` (or any frontmatter value) tripped XML-001 "Unclosed XML tag". The YAML frontmatter region is now masked before the balance check - it is structured metadata, not body XML. Body XML is still validated, with line/column offsets preserved. Applies to all frontmatter file types the validator runs on (Skill, Agent, Copilot, …).
- **The entire `CC-SK-*` family is now scoped to Claude Code skills** (part of #957). The Claude Code skill rules previously fired on every `SKILL.md` regardless of owning tool, so a Codex/OpenCode/Cursor skill was judged against Claude's model values, tool vocabulary, and frontmatter fields. They now run for Claude Code skills and unscoped skills (no identifiable client) but are suppressed for skills owned by another known tool, which are covered by the generic `AS-*` rules and the per-client skill validator.
- **Claude-specific skill/agent rules corrected and scoped (part of #957).**
  - **CC-SK-008** (unknown tool name): refreshed `KNOWN_TOOLS` to the current Claude Code built-in set (adds `PowerShell` - the reported false positive - plus `Agent`, `Cron*`, `Team*`, `EnterWorktree`/`ExitWorktree`, `ScheduleWakeup`, `ListMcpResourcesTool`/`ReadMcpResourceTool`/`WaitForMcpServers`, etc.; legacy names kept). Now scoped with the CC-SK family (Claude Code and unscoped skills; suppressed for known non-Claude clients - see above) - other clients have their own tool vocabularies.
  - **CC-SK-017** (unknown frontmatter field): added the documented `when_to_use` and `arguments` fields. Now scoped with the CC-SK family (Claude Code and unscoped skills; suppressed for known non-Claude clients - see above) (other clients' fields are checked by the per-client skill validator). `aliases` remains correctly flagged - it is not a documented Claude skill field.
  - **CC-AG-007** (agent parse error): sub-agent `tools`/`disallowedTools` now accept a comma/space-separated **string** (the canonical `tools: Read, Glob, Grep` form) as well as a YAML list, so the documented string form no longer surfaces as a parse error.
- **`allowed-tools` as a YAML list no longer trips AS-016** (part of #957). Claude Code accepts `allowed-tools` as a space-separated string *or* a YAML list; agentskills.io documents a space-separated string. The skill frontmatter parser previously only accepted a string, so the list form failed to deserialize and surfaced as an AS-016 skill parse error. It now deserializes both shapes (a list is joined with spaces for downstream tool parsing). The list form is accepted for every client by design. It is a Claude-specific feature, and the tools that follow agentskills.io (Codex/OpenCode/Kiro) do not constrain the field's shape. Since an unscoped skill using a list is almost certainly a Claude skill, agnix does not warn on it - a warning would re-introduce a false positive with no client to safely attach it to.
- **Skill rules now scope by owning client, fixing Claude Code false positives** (part of #957). Skills are attributed to a client via their path (`.claude/skills/`, `.agents/skills/`, …) or the configured `target`/`tools`, and two divergent rules are resolved per client: **AS-008** description length is the agentskills.io baseline `1024` (matched by Codex/OpenCode/Kiro) but `1536` for Claude Code skills (Claude truncates at 1536); **AS-009** (angle brackets in description) now fires **only for Codex skills** - its `quick_validate.py` rejects `<`/`>`, but agentskills.io and Claude Code impose no such restriction, so AS-009 no longer false-positives on Claude/generic skills. Verified against agentskills.io, Codex, OpenCode, Kiro, and Claude Code specs.
- **Codex top-level allow-list drift between the TOML and JSON/YAML backends** (closes #966). The Codex config top-level allow-list was maintained twice (`KNOWN_TOP_LEVEL_KEYS` + `KNOWN_TABLE_KEYS` in `schemas/codex.rs` for TOML; `KNOWN_CONFIG_TOP_LEVEL_KEYS` in `rules/codex.rs` for JSON/YAML) and had diverged, so the same key was accepted by one backend and flagged by the other: `debug` and `include_apply_patch_tool` false-positived on JSON/YAML (`CDX-CFG-006`), while `js_repl_node_path` / `js_repl_node_module_dirs` false-positived on TOML (`CDX-004`). Both backends now consult a single `schemas::codex::is_known_top_level_key` predicate; the duplicate const was removed. Lenient union (102 keys), so strictly fewer false positives.

## [0.27.1] - 2026-05-18

### Fixed
- **XML-001 false positives inside indented Markdown code blocks** (related to #942). The shared Markdown scanner now skips 4-space and tab-indented code blocks before extracting XML tags, so placeholder syntax such as `<resolved feature dir>` inside indented JSON/YAML examples no longer triggers XML balance diagnostics or safe-fix suggestions. Fenced code blocks and inline code remain skipped as before, and document-level XML is still validated outside code.
- **AS-014 false positives on shell-escape syntax and backtick-wrapped backslashes** (closes #940). The Windows path-separator detector's loose token regex previously matched any non-whitespace run containing a `\`, so prose like `'I'\''m Groot'` (single-quote shell-escape) and `` `\` `` (markdown documenting the backslash character) tripped a HIGH-confidence safe autofix that rewrote `\` → `/` and corrupted the content. `extract_windows_paths` now requires matched tokens to be path-shaped and keeps standalone regex escapes out of the rule. Plain Windows paths (`foo\bar\baz`, `references\guide.md`, `C:\Users\me\file.txt`) and quoted Windows paths still fire as before. Covered by regression tests; existing AS-014 fixture and safe-fix tests unchanged.

## [0.27.0] - 2026-05-17

### Added
- **`[[overrides]]` per-file rule suppression** (closes #909). New `.agnix.toml` array-of-tables lets users disable specific rules for files matching a glob list without losing the rule globally. Each entry has `paths` (glob list, matched with `require_literal_separator = true` to mirror `[files].exclude` semantics) and `disabled_rules` (rule IDs). Multiple blocks stack as a set union; the layer is additive only - overrides can never re-enable a globally or category-disabled rule. Targets the original use case from #909: `~/.claude/CLAUDE.md`-style memory files that legitimately contain quoted-example patterns (`"in the future we should..."`, `"make sure to verify ..."`) which would otherwise trip CC-MEM-005 / CC-MEM-007.
  - **Schema validation**: glob syntax, traversal (`..`), and absolute paths are rejected at config load; unknown rule-ID prefixes warn via the same code path as `[rules].disabled_rules` (`validate_rule_ids` helper).
  - **Per-file dispatch**: validators now receive a `PerFileLintConfig<'_>` view bound to the file being linted; `config.is_rule_enabled(rule_id)` consults `global disabled_rules ∪ matching [[overrides]].disabled_rules` for that file. `Validator::validate_per_file` is the new abstract trait method; the original `validate(&LintConfig)` remains as a default impl that builds the view and dispatches, so external `Validator` impls (LSP, etc.) keep working unchanged.
  - **Project-level rules** (`AGM-006`, `XP-004`, `XP-005`, `XP-006`, `VER-001`) also honor `[[overrides]]`. For cross-file rules the participating file set is filtered up front by `config.for_path(path).is_rule_enabled(rule_id)` before the detector runs, so an overridden file is invisible to the rule - it neither fires nor appears in other files' diagnostic messages. This makes suppression deterministic regardless of which file the cross-file detector picks as the diagnostic report path. `VER-001` (single report path) honors an override targeting `.agnix.toml` (or the project root when `.agnix.toml` is absent).
  - **Symlink resolution**: `for_path` retries `strip_prefix` once via the configured `FileSystem::canonicalize` when the direct path remains absolute (typical for dotfile-manager symlinks like `~/.claude/` → mackup/stow/chezmoi stores). Non-symlinked paths pay no syscall cost.
  - Covered by 27 unit tests (12 schema + 3 wiring + 12 matching + symlink regression) and 8 end-to-end integration tests via `validate_project` (CC-MEM-005 carve-out, AGM-006 full + partial, XP-004 full + partial, VER-001). Documented in `docs/CONFIGURATION.md` and `SPEC.md`.

### Changed
- **Tool baselines**: triaged the three auto-opened release-watch issues and bumped baselines for `claude-code` `v2.1.141` -> `v2.1.142` (#920), `cline` `v3.83.0` -> `cli-v3.0.3` (#921), and `opencode` `v1.14.50` -> `v1.15.0` (#922). No new validator, rule, `ToolVersions`, or `SpecRevisions` update is required: Claude Code's root-level plugin `SKILL.md` behavior is already covered by generic `SKILL.md` detection, plugin LSP server metadata is already covered by `CC-PL-011`, `skills: ["./"]` is already accepted by the component path checks, and the Cline/OpenCode releases are runtime, CLI, TUI, desktop, or SDK changes outside currently validated config surfaces.
- **Tool baselines**: triaged the three open release-watch issues and bumped baselines for `amp` `neo` -> `npm-package-changes` (#916), `cursor` `3.4.16` -> `3.4.17` (#917), and `opencode` `v1.14.49` -> `v1.14.50` (#918). All three are agnix-irrelevant for current validated config surfaces: Amp changed npm packaging and package names only, Cursor's stable endpoint exposed only a version marker, and OpenCode v1.14.50 contains runtime/SDK/TUI fixes already covered by existing config validators. No validator, `ToolVersions`, or `SpecRevisions` update required.

## [0.26.0] - 2026-05-14

### Added
- **CC-PL-015: Default component folder shadowed by manifest** (closes #905). Claude Code v2.1.140 now warns when default plugin component folders are ignored because `plugin.json` overrides the matching component path. CC-PL-015 mirrors that behavior for `.claude-plugin/plugin.json`: if a root `commands/`, `agents/`, `skills/`, or `hooks/` folder exists and the matching manifest field is set without including `./<component>`, agnix emits a MEDIUM warning. Covered by 6 unit tests for shadowing, explicit inclusion, absent default folder, file-vs-directory false positives, invalid manifest path shapes, and disabled-rule behavior.
- **KR-MCP-006: Invalid OAuth client ID configuration** (closes #912). Kiro CLI 2.3.0 added pre-registered `oauth.clientId` support for HTTP-based MCP servers that do not support Dynamic Client Registration. KR-MCP-006 warns when `oauth` is not an object, `oauth.clientId` is missing/non-string/empty, or the OAuth block is attached to a command, `sse://`, `ws://`, or otherwise non-HTTP(S) MCP server. Covered by 6 unit tests.
- **Rule count**: 421 -> 423 across all derived locations via `scripts/sync-rule-bookkeeping.js`, including `crates/agnix-rules/rules.json`, CLAUDE.md/AGENTS.md, README/docs counts, plugin/skill metadata, and generated website rule pages.

### Changed
- **OpenCode JSONC config detection** (closes #908). OpenCode v1.14.49 now creates a global `opencode.jsonc` when no config exists. agnix already parses JSONC comments, and now file type detection plus LSP project-change triggering recognize `opencode.jsonc` alongside `opencode.json`.
- **Tool baselines**: refreshed every open tool-release issue from the release watcher. `claude-code` `v2.1.133` -> `v2.1.141` (#905), `codex` `rust-v0.129.0` -> `rust-v0.130.0` (#906), `cursor` `3.3.27` -> `3.4.16` (#907), `opencode` `v1.14.41` -> `v1.14.49` (#908), `cline` `v3.82.0` -> `v3.83.0` (#910), `gemini-cli` `v0.41.2` -> `v0.42.0` (#911), and `kiro` `2.2.0` -> `2.3.0` (#912). Codex, Cursor, Cline, Gemini, and Claude Code v2.1.141 changes were triaged as already covered or runtime-only for currently validated surfaces. OpenCode v1.14.49 only required the `opencode.jsonc` file-detection update above. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` were updated.
- **Docs release checks**: `scripts/check-rule-counts.py` now covers all current rule categories in the knowledge-base tables and SPEC count sum. The docs-site workflow keeps PR validation lightweight, while non-PR deploy builds use the normal searchable/minified Docusaurus build.

## [0.25.0] - 2026-05-09

### Added
- **CC-SET-003: Invalid `worktree.baseRef` value** (closes #883). Claude Code 2.1.133 added the `worktree` nested object with a `baseRef` enum. Allowed values: `"fresh"` (branch from `origin/<default>`, the v2.1.133 default) or `"head"` (branch from local `HEAD`, the pre-v2.1.133 `EnterWorktree` behavior). Any other string value silently falls back to the default with no warning. CC-SET-003 (MEDIUM, WARNING) parses `.claude/settings.json` / `.local.json` / `managed-settings.json`, walks `worktree.baseRef`, and flags non-enum string values and non-string types. Missing field, missing `worktree`, and `baseRef: null` are not flagged. Case-sensitive (`"FRESH"` is not accepted). Non-object `worktree` is intentionally not flagged to avoid false-positiving on future schema extensions. Covered by 8 unit tests including case-sensitivity, null handling, disabled-rule path, and line-position pinning.
- **CC-SET-004: Invalid sandbox path setting** (closes #883). Claude Code 2.1.133 added `sandbox.bwrapPath` and `sandbox.socatPath` managed settings (Linux/WSL) so admins can point the sandbox at custom bubblewrap/socat binaries. CC-SET-004 (MEDIUM, WARNING) walks both fields under `sandbox`, flags empty strings and non-string values independently (both fields fire their own diagnostic when both are wrong), and does not stat the path (agnix validates files, not filesystem state). `null` and absent are not flagged. Non-object `sandbox` is intentionally tolerated. Covered by 9 unit tests including independent-firing and managed-settings-path coverage.
- **CC-SET-005: Invalid `parentSettingsBehavior` value** (closes #883). Claude Code 2.1.133 added this admin-tier top-level key to let admins opt SDK `managedSettings` (parent tier) into the policy merge. Allowed values: `"first-wins"` (preserve existing behavior) or `"merge"`. CC-SET-005 (MEDIUM, WARNING) flags non-enum strings, non-string types. `null` and absent are not flagged. Case-sensitive. Covered by 9 unit tests. Also rounds out the CC-SET family to five rules covering the full v2.1.133 settings-schema additions.
- **MCP-026: Reserved MCP server name (`workspace`)** (closes #869). Claude Code 2.1.128 reserved the server name `workspace` for internal use - existing `mcpServers.workspace` entries are silently skipped at startup with only a log warning that users can easily miss. MCP-026 (HIGH) walks the top-level keys of `mcpServers` and flags any match against a reserved list (currently just `workspace`). Case-sensitive (JSON keys are case-sensitive and so is Claude Code's comparison), string-literal-safe (shares the JSON-key walker with MCP-023's duplicate detector so mentions inside prose values are ignored), and emits one diagnostic per reserved occurrence without suppressing siblings. Covered by 6 unit tests plus a fixture at `tests/fixtures/mcp/reserved-server-name.mcp.json`.
- **CC-SET-002: Non-boolean `channelsEnabled` setting** (closes #869). Claude Code 2.1.128 added `--channels` support for console (API-key) authentication and requires console orgs with managed settings to opt in via `channelsEnabled: true`. A quoted `"true"` or numeric value leaves Channels silently disabled - same footgun shape as MCP-025 `alwaysLoad`. CC-SET-002 (MEDIUM, WARNING) parses `.claude/settings.json` / `.local.json` / `managed-settings.json` and flags non-boolean values of `channelsEnabled`; missing, explicit `null`, and explicit `false` are not flagged. Covered by 11 unit tests including coexistence with CC-SET-001 on the same file. Validates across all three Claude Code settings paths - if a user misplaces the key, the mis-typed value is still wrong.
- **Rule count**: 416 -> 421 across all derived locations (rules.json, CLAUDE.md, AGENTS.md, README.md, plugin.json, SKILL.md files, website docs) via `scripts/sync-rule-bookkeeping.js`. The 2 -> 5 jump in the CC-SET family adds a new `CC-SET-` prefix to the `config/schema.rs` validated-prefix allowlist so the `disable_rule("CC-SET-00X")` pattern stops warning on `build()`.

### Changed
- **Tool baseline**: `claude-code` bumped from `v2.1.128` to `v2.1.133` (closes #883). Five upstream releases span the jump (v2.1.129, v2.1.130, v2.1.131, v2.1.132, v2.1.133); the bulk of config-affecting changes arrive in v2.1.133, which ships three new settings-schema additions that land as CC-SET-003/004/005 above.
  - **Config-affecting** (all in v2.1.133): `worktree.baseRef` nested enum, `sandbox.bwrapPath` / `sandbox.socatPath` Linux/WSL managed settings, `parentSettingsBehavior` admin-tier key. All three are now validated.
  - **Runtime-only** (v2.1.129-132): hook effort-level metadata (`effort.level` JSON input / `$CLAUDE_EFFORT` env var) - behavior-only, no schema change; parallel-session credential race fix; Edit/Write allow-rule matching fix for drive-root and POSIX `/` scopes; file-lock `ECOMPROMISED` unhandled-rejection fix; compaction Esc notification fix; MCP OAuth proxy `HTTP(S)_PROXY` / `NO_PROXY` / mTLS plumbing fix; network-drive `--add-dir` fix; Remote Control stop/interrupt cancellation fix; cross-session `/effort` leakage fix; subagent skill-discovery fix via the Skill tool; `claude --help` listing `--remote-control`; VSCode extension unsupported-platform fix; memory improvements releasing warm-spare background workers under memory pressure; focus mode polish.
  - No `ToolVersions` or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for Claude Code) updated.
- **Tool baseline**: `codex` bumped from `rust-v0.128.0` to `rust-v0.129.0` (closes #888). Diffed upstream `codex-rs/core/config.schema.json@rust-v0.129.0` against our `KNOWN_TOP_LEVEL_KEYS` / `KNOWN_TABLE_KEYS` and added the one new table (`debug`) to `KNOWN_TABLE_KEYS` to prevent CDX-004 false-positives on valid v0.129 configs.
  - **Schema additions** (config-surface relevant):
    - `[debug]` top-level table with nested `[debug.config_lockfile]` sub-table carrying `allow_codex_version_mismatch`, `export_dir`, `load_path`, `save_fields_resolved_from_model_catalog`. Added to `KNOWN_TABLE_KEYS`. Regression-tested in `test_codex_0_129_0_new_table_keys_not_flagged`.
    - `HookStateToml.trusted_hash` string field (hook trust metadata, openai/codex#20321). Nested inside the already-known `[hooks]` table, so does not trigger CDX-004; no validator change required.
    - `HooksToml.PreCompact` / `HooksToml.PostCompact` hook events (compact lifecycle hooks, openai/codex#19905). These event names were already recognized by `schemas/hooks.rs` for the Claude Code hooks validator; Codex does not have a hook-event enum validator, so the new events surface through existing hook shape checks without modification.
    - `Tui.raw_output_mode` / `Tui.session_picker_view` / `Tui.status_line_use_colors` / `Tui.vim_mode_default`, plus `TuiEditorKeymap.kill_whole_line`, `TuiGlobalKeymap.toggle_fast_mode` / `.toggle_raw_output` / `.toggle_vim_mode`, `TuiKeymap.vim_normal` / `.vim_operator`, and the new `ProfileTui` nested inside `ConfigProfile`. All TUI-layer - nested inside the already-known `[tui]` table and explicitly listed as irrelevant in the codex `changes_of_interest.irrelevant` list ("TUI keyboard shortcuts and display tweaks"). No validator action.
  - **Runtime-only changes** (not validated):
    - Large TUI / plugin-sharing / plugin-marketplace refactor (openai/codex#20278, #21124, #21419, #20560, #19843, #20478, #20268, #20298); goals lifecycle polish (#20083, #20790, #20746, #20558); hooks browser (#19882) and hooks PreToolUse additionalContext (#20692); Codex Apps auth + eligible MCP elicitations through TUI/Guardian flows (#19193, #19431); `/copy` in tmux (#20207); Windows paste/typing latency (#18914); Linux sandbox bundled bwrap + bubblewrap 0.11.2 (#21255-21257, #21312, #21285, #21389); large paste / Ctrl+C drafts / `/clear` resilience (#21091, #21190, #21351, #21397); TUI startup and accessibility tightening (#20654, #21450, #20564); Windows sandbox ConPTY / git safe.directory / heredoc redirects / dangerous project-config keys / unbounded MCP output growth fixes (#20270, #20685, #20336, #21409, #21275, #20676, #20275, #20098, #20113, #20260, #21069); analytics and diagnostics expansion across tool lifecycles / goals / plugins / thread sources / service tiers / PR labeling (#17089, #17090, #20799, #20923, #20949, #20969, #20893); app-server and protocol internal decomposition (#20324-20325, #20348, #20545, #21251, #21278, #21395); Bazel Windows CI cross-compile (#20585, #20701, #21057).
  - **Docs**: embedded OpenAI Docs sample skill alignment (#21263); generated git-commit-attribution doc gated by `codex_git_commit` inside `[features]` (nested, no CDX-004 impact) (#21379); local planning/spec docs removed (#20896).
  - No `ToolVersions` or `SpecRevisions` update required; no new CDX- or CDX-CFG- rule needed. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for Codex CLI) updated.
- **Tool baseline**: `cursor` bumped from `3.2.21` to `3.3.27` (closes #884). The api2.cursor.sh stable-update endpoint only exposes a version marker; spot-checked cursor.com/changelog for the 3.3 line.
  - Notable 3.3 features: parallel "Build in Parallel" execution via async subagents, Explore subagent behavior controls (`model: opus` and similar generic model names), Security Reviewer and Vulnerability Scanner agents for PR checks / scheduled codebase scans, context-usage breakdown across rules/skills/MCPs/subagents, enterprise model-access and spend controls.
  - Triage: none of these changes touch validated config surfaces - `.cursor/rules/**/*.{md,mdc}` frontmatter (CUR-001-009), `.cursor/hooks.json` schema (CUR-010-013, CUR-017-019), `.cursor/agents/**/*.md` subagent frontmatter (CUR-014-015, which already accepts generic model names like `opus` via the alphanumeric id validator), `.cursor/environment.json` (CUR-016), or `.cursor/mcp.json`.
  - No validator, `ToolVersions`, or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for Cursor) updated.
- **Tool baseline**: `amp` bumped from `gpt-5.5` to `neo` (closes #882). Major upstream "Neo" rebuild of the Amp CLI.
  - **New**: Plugin system (`.amp/plugins/*.ts`), remote control from ampcode.com, auto-compaction (replacing Handoff), queuing/steering, large performance improvements.
  - **Changed**: Default permission model no longer prompts before tool calls; users who opt back in via `amp.permissions`, `amp.dangerouslyAllowAll: false`, or `amp.guardedFiles.allowlist` keep the old behavior via a built-in permissions plugin.
  - **Removed**: Handoff, rollback on message edit, built-in skill-management CLI commands (Agent Skills still supported via external tools like `vercel-labs/skills`), custom themes, manual `$`/`$$` bash invocation.
  - **Triage**: agnix-irrelevant. None of this changes the config surfaces agnix validates: `.amp/settings.json` top-level keys (AMP-004), `.agents/checks/*.md` frontmatter (AMP-001/002), or AGENTS.md glob parsing (AMP-003). Plugin files live in `.amp/plugins/*.ts` which agnix does not validate - they are user TypeScript code executed by the Amp runtime. AMP-SK-001 (amp Agent Skills) is currently unreachable without explicit Amp-specific config context (the `.agents/` directory defaults to Codex in `per_client_skill::ClientRegistry` - see the code comment at `crates/agnix-core/src/rules/per_client_skill.rs:83`), so the removal of the skill-management CLI doesn't change any reachable validator path.
  - No AMP / AMP-SK validator, `ToolVersions`, or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for amp) updated.
- **Tool baseline**: `opencode` bumped from `v1.14.37` to `v1.14.41` (closes #886). Four upstream releases span the jump (v1.14.38, v1.14.39, v1.14.40, v1.14.41).
  - Runtime bugfixes: reasoning-block preservation, missing-session errors, CORS-before-auth ordering, ACP/serve/web re-entry, web-terminal CSP, surrogate sanitization, Cloudflare AI Gateway provider options, `/new` workspace handling, editor selection stability, server-overload retries, Mistral Medium 3.5 restoration, compaction-summary ordering.
  - New `.well-known/opencode` config-discovery mechanism (pointer to a remote config file - does not change OpenCode's config schema, only how the file is located).
  - TUI fixes: model-refresh selection, `/agent` -> `/agents` path, `/connect` custom provider setup.
  - Desktop polish: clipboard permission, EPIPE logging, no-auto-install on quit, Sentry noise, sync bootstrap, macOS Settings menu, utility-process server split, uncommitted-changes carry on warp.
  - ACP clients now restore last model/mode/effort on session load.
  - Triage: agnix-irrelevant. None touch the config surfaces agnix validates (`.opencode/config.json` top-level keys, permission config, LSP config, MCP server definition shape, AGENTS.md grammar).
  - No OC / AGM / XP validator, `ToolVersions`, or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for OpenCode) updated.
- **Tool baseline**: `claude-code` bumped from `v2.1.126` to `v2.1.128` (closes #869). Upstream v2.1.127 was skipped; v2.1.128 is the single bridge release. Ships two config-affecting items that land as MCP-026 and CC-SET-002 above (both documented via upstream release notes at <https://github.com/anthropics/claude-code/releases/tag/v2.1.128>). The other 35 items in the release notes are triaged as agnix-irrelevant: UI/display fixes, CLI flag extensions that do not touch settings.json, model picker changes, OTEL env handling at subprocess spawn, piping/resume/vim/clipboard/progress/crashes, error message wording, streaming output. Also refreshes Claude Code "Last Reviewed" in `knowledge-base/RESEARCH-TRACKING.md` to 2026-05-06 and adds the `CC-SET` rule prefix to the row (was missing - pre-existing gap now that CC-SET is a two-rule family).
- **MCP-023 / MCP-026 shared JSON-key walker**. Extracted `collect_mcp_server_name_offsets` as a single top-level `mcpServers` key walker, then had MCP-023 (duplicates) and MCP-026 (reserved names) consume it via different predicates. One JSON walk per file regardless of how many name-based rules exist; further server-name rules can reuse the same iterator.

### Fixed
- **CC-HK-008 false-positive on `~`-prefixed hook paths** (closes #894, reported by @philipstancil). Claude Code passes hook commands to the shell, which expands a leading `~/` to `$HOME/...` at runtime. `resolve_script_path` now expands these paths via `dirs::home_dir()` before the existence check, and `has_unresolved_env_vars` treats `~user/...` forms as unresolved to avoid false-positives on arbitrary user home lookups. Existing `$CLAUDE_PROJECT_DIR` / `$FOO` semantics preserved via regression tests. Covered by 8 unit tests plus 2 integration regression tests for the reported reproduction.
- **`kiro.validators` drift in tool-release-baselines.json** (closes #880). The `kiro.validators` array listed five validators (`kiro_steering`, `kiro_power`, `kiro_agent`, `kiro_hook`, `kiro_mcp`) but `crates/agnix-core/src/rules/kiro_settings.rs` (shipped in v0.21.0 with KR-SET-001/002/003) was absent. The array is consumed by `.github/workflows/tool-release-watch.yml` to classify changes of interest per tool; with `kiro_settings` missing, upstream changes to `.kiro/settings.json` parsing or schema would not be correctly attributed. Added `kiro_settings` to the array. Pairs with #879 (RESEARCH-TRACKING Kiro row drift).
- **RESEARCH-TRACKING.md Kiro row drift** (closes #875). The Kiro CLI row's Config Format column was missing `.kiro/settings.json` and `.kiro/skills/*/SKILL.md`, and the Rule Prefix column was missing `KR-SET` - both of which are present in `.github/tool-release-baselines.json` `kiro.changes_of_interest.config_surfaces` and in `crates/agnix-core/src/rules/kiro_settings.rs` (KR-SET-001/002/003, shipped in v0.21.0). Per the CLAUDE.md rules.json source-of-truth principle, RESEARCH-TRACKING is the derived view and must match; both omissions are now filled. Observed during #874 (Kiro 2.2.0 triage) review.
- **Codex config schema drift at rust-v0.128.0** (closes #851). Diffed upstream `codex-rs/core/config.schema.json@rust-v0.128.0` against `KNOWN_TOP_LEVEL_KEYS` / `KNOWN_TABLE_KEYS` (used by CDX-004 unknown-config-key detection) and added the 30 keys Codex now accepts but agnix was still flagging: 14 new `[section]` tables (`agents`, `analytics`, `apps`, `audio`, `auto_review`, `approvals_reviewer`, `experimental_thread_store`, `ghost_snapshot`, `hooks`, `memories`, `permissions`, `plugins`, `tools`, `windows`) and 16 new scalars (`allow_login_shell`, `background_terminal_max_timeout`, `commit_attribution`, `default_permissions`, three `experimental_realtime_ws_*`, `experimental_thread_config_endpoint`, `mcp_oauth_callback_url`, `model_catalog_json`, `openai_base_url`, `plan_mode_reasoning_effort`, `service_tier`, `sqlite_home`, `suppress_unstable_features_warning`, `zsh_path`). Two new regression tests pin both the scalar and table form. Also refreshed CDX-CFG-029 evidence metadata - the rule was briefly removed by openai/codex#19733 and reinstated by openai/codex#19792 (which moved the thread cap into `features.multi_agent_v2.max_concurrent_threads_per_session`); citations now cover all three upstream PRs and the tag-pinned source URL. Baseline `last_known_version` bumped `rust-v0.125.0` -> `rust-v0.128.0`.

### Changed
- **Tool baseline**: `gemini-cli` bumped from `v0.40.1` to `v0.41.1` (closes #873). The span covers v0.41.0 (substantial minor release) and v0.41.1 (single cherry-pick patch). No existing GM rule (GM-004 tools allow/deny schema, GM-009 unknown-keys, GM-010 memoryManager-without-autoMemory) is broken by any v0.41.0 change - verified by reading the upstream diff against the validator. Three v0.41.0 items are potential future rule candidates if Gemini CLI escalates above Tier C (community fixes only):
  1. google-gemini/gemini-cli#26118 adds boolean/number casting for env vars in `.gemini/settings.json` - analogous shape to MCP-025 where a typoed quoted value becomes a silent footgun.
  2. google-gemini/gemini-cli#25873 persists an auto-memory scratchpad, which validates GM-010's existing premise (`memoryManager` and `autoMemory` are genuinely independent surfaces) and doesn't require a rule change.
  3. google-gemini/gemini-cli#24174 introduces real-time voice mode with cloud/local backends - may add new settings keys in a future release worth watching.

  No validator, `ToolVersions`, or `SpecRevisions` update in this release. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for gemini cli) updated.
- **Tool baseline**: `opencode` bumped from `v1.14.33` to `v1.14.37` (closes #871). Four upstream releases span the jump (v1.14.34, v1.14.35, v1.14.37 - v1.14.36 was skipped upstream) and every change is agnix-irrelevant: HTTP/auth/PTY server internals, v2 session rendering and failure events, diff-boundary preservation, task-cancellation cascade to subtasks, workspace-warp, Azure/Codex OAuth model resolution, web-UI proxy fixes, and desktop migration/titlebar fixes. None touch the OpenCode config surfaces agnix validates (`.opencode/config.json` top-level keys, permission config, LSP config, MCP server definition shape, AGENTS.md grammar). No OC / AGM / XP validator, `ToolVersions`, or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for OpenCode) updated.
- **Tool baseline**: `kiro` bumped from `2.1.1` to `2.2.0` (closes #870). Upstream release ships two changes - adaptive thinking/reasoning preserved across multi-turn conversations, and a runtime bug fix for silent failures in subagent tool dispatch when MCP servers update tool specs mid-execution. Neither touches a validated surface: the first is inference-layer state, the second is a Kiro-internal dispatch path. No KIRO / KR-AG / KR-HK / KR-MCP / KR-PW / KR-SK validator, `ToolVersions`, or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for Kiro CLI) updated.
- **Tool baseline**: `cline` bumped from `v3.81.0` to `v3.82.0` (closes #859). Upstream release is UI/model/docs/runtime-fix oriented (VS Code terminal restore, new OpenAI/SAP AI Core/Z AI models, hook template JSON-escape fix, ripgrep error handling, hardcoded-model-list docs cleanup) and does not change any validated surface - no Cline validator, `ToolVersions`, or `SpecRevisions` update required. `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md` ("Last Reviewed" for Cline) updated.
- **Internal**: Gated XP-004/005/006 schema helpers in `agnix-core` behind the `filesystem` feature (#848). These helpers are only consumed by `rules::project_level`, which is itself feature-gated, but they were unconditionally compiled - which made every `agnix-wasm` build (no default features) emit 29 dead_code warnings. Mirrors the gate on 28 items in `schemas/cross_platform.rs` and `check_agents_md_hierarchy` in `schemas/agents_md.rs`, plus the corresponding `std::path::Path` imports and the unit tests that exercise them. No behavior or rule changes; the default (`filesystem`) build path is unchanged. Non-breaking for the default cargo build; `--no-default-features` consumers lose access to the XP-004/005/006 helper API (which was already unreachable through any public entry point in that configuration since `rules::project_level` was already gated).

## [0.24.0] - 2026-04-30

### Added
- **GM-010: memoryManager without autoMemory after v0.40 split** (#846). Gemini CLI v0.40 (PR google-gemini/gemini-cli#25601) split the combined `experimental.memoryManager` flag. Pre-v0.40 it gated both the Memory Manager subagent and background skill extraction + `/memory inbox`. Post-v0.40 `memoryManager` gates only the subagent; extraction and the inbox move to the new `autoMemory` flag. Users carrying forward only `memoryManager: true` lose the inbox silently. GM-010 (MEDIUM) warns when `memoryManager` is true and `autoMemory` is missing or false, suggesting setting both to preserve pre-v0.40 behavior. Covered by 6 comprehensive tests plus 3 schema parsing tests.
- **Tool baselines**: Updated via `.github/tool-release-baselines.json` for four tools:
  - `claude-code`: v2.1.121 -> v2.1.123 (closes #842) - OAuth 401 retry-loop fix under `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1`; no config surface.
  - `cursor`: 3.2.11 -> 3.2.16 (closes #843) - 3.2 line ships Multitask / Worktrees / Multi-root Workspaces (agent-window UX, on Cursor's explicit irrelevant list).
  - `gemini-cli`: v0.39.1 -> v0.40.0 (closes #844) - `memoryManager` split covered by GM-010; remaining changes are model/provider/UX.
  - `opencode`: v1.14.28 -> v1.14.29 (closes #845) - sole validator-adjacent item (`opencode agent create` writing valid `permissions.deny`) already enforced by OC-008.
- **Rule count**: 415 -> 416 across all derived locations (rules.json, CLAUDE.md, AGENTS.md, README.md, plugin.json, SKILL.md files, website docs) via `scripts/sync-rule-bookkeeping.js`.

## [0.23.0] - 2026-04-28

### Added
- **MCP-025: non-boolean `alwaysLoad` in MCP server config** (#836). Claude Code 2.1.121 introduced an `alwaysLoad: boolean` field on MCP server entries - when `true`, every tool from that server skips tool-search deferral and is always available. A typo like `"alwaysLoad": "true"` (quoted string) is a silent footgun: Claude Code treats it as truthy in some code paths and ignores it in others, so the user's intent silently fails. MCP-025 (MEDIUM) flags non-boolean values before they reach Claude Code. Also teaches MCP-024 that `{ "alwaysLoad": true }` is a deliberate field, not an "empty server" false positive.
- **Tool baseline**: `claude-code` bumped from v2.1.119 to v2.1.121 in `.github/tool-release-baselines.json` and `knowledge-base/RESEARCH-TRACKING.md`.
- **Rule count**: 414 -> 415 across all derived locations (rules.json, CLAUDE.md, AGENTS.md, README.md, website docs) via `scripts/sync-rule-bookkeeping.js`.

### Changed
- **Tool-release triage is now grounded in the rule catalog** (#837). `scripts/glm-extract.js --mode=agnix-triage` used to ask GLM to classify release notes against a `changes_of_interest` list without any knowledge of existing rules, so its "Rule candidates" invented freeform names (e.g. `mcp-server-always-load-type`) and its "Agnix-relevant changes" never explained *why* a bullet was surfaced. Two changes:
  1. **Citation requirement**: every Agnix-relevant bullet must cite the `changes_of_interest.relevant` line it matched, shaped `- <phrase> -- matches: <interest>`. Makes the triage auditable and tightens the hallucination guard.
  2. **Rule-catalog grounding**: `scripts/check-tool-releases.sh` now builds a compact per-tool rule manifest (via the new `scripts/build-rule-manifest.js`) and passes it to the triage prompt via a new `--rules-manifest` flag. GLM can now reclassify changes as "already covered by MCP-024" and propose real next-in-sequence ids (MCP-025 not `mcp-server-always-load-type`). A new `#### Already-covered changes` section surfaces rules that already cover a change so maintainers can close the tracker issue without adding a new rule. Prompt degrades gracefully to the un-grounded form when the manifest is absent.
- Covered by 18 new unit tests (`node --test scripts/*.test.js`), including prompt-structure regression guards so future prompt edits can't silently drop the citation requirement or the Already-covered section.
- **Bookkeeping sync now covers plugin/skill files and plugin/npm versions** (this release). The previous `scripts/sync-rule-bookkeeping.js` only rewrote rule-count phrases in `CLAUDE.md`, `AGENTS.md`, and `README.md`, leaving `knowledge-base/README.md`, `knowledge-base/INDEX.md`, `plugin/commands/agnix.md`, `plugin/skills/agnix/SKILL.md`, `skills/agnix/SKILL.md`, and `plugin/.claude-plugin/plugin.json` free to drift (observed: 405 rules in these files while CLAUDE.md said 414). Also: `plugin/.claude-plugin/plugin.json` version was 4+ minor versions behind Cargo's workspace version and `npm/package.json` was 2 behind, because release commits only bumped `Cargo.toml` and `editors/vscode/package.json`. `sync-rule-bookkeeping.js` now (a) rewrites count phrases across every file in the extended `COUNT_FILES` list using per-file pattern scoping to avoid clobbering per-category counts in table rows, and (b) syncs `plugin/.claude-plugin/plugin.json` + `npm/package.json` `version` fields from `Cargo.toml [workspace.package] version`. `--check` mode fails when drift is present, so both CI (`.github/workflows/ci.yml`) and the local pre-push hook (`scripts/pre-push-rust`, which now runs the check as its first gate) refuse to ship a drifted tree.
- **`plugin/skills/agnix/SKILL.md` now declares `allowed-tools`** matching its root-level counterpart in `skills/agnix/SKILL.md` (#830). Closes a security-relevant divergence where users installing via the plugin got an unrestricted skill while users loading the root skill got one scoped to `Bash(agnix:*)`, `Bash(cargo:*)`, and read-only file ops.

## [0.22.1] - 2026-04-26

Security-only patch release shipped via PR #826. No user-visible feature changes.

### Security
- **VS Code extension archive extraction uses argv-only spawn** (#826). Replaced shell-string `execAsync` with a `child_process.spawn`-based wrapper using PowerShell `-LiteralPath` on Windows and `tar` argv on POSIX. Closes the audit finding that a single quote in a user's home directory path could break command quoting.
- **LSP caps `textDocument/didOpen` + `didChange` content at 5 MiB** (#826). Previously any editor could push arbitrary-size documents that were cached in `self.documents`. Oversized docs are now rejected and dropped from cache. The reject is surfaced to the user as a visible WARNING diagnostic so the editor shows *why* validation was skipped instead of silently presenting an empty diagnostic set that looks identical to "no issues".
- **YAML frontmatter rejects pathological nesting > 32 levels** (#826). `serde_yaml` (unmaintained upstream) is still used but guarded by a pre-parse depth check to prevent YAML-bomb memory blowup within the 1 MiB file cap. The depth counter uses raw column positions (not `spaces/2 + tabs`) so 1-space-indented YAML bombs cannot bypass the cap by widening the file rather than deepening it.

## [0.22.0] - 2026-04-26

Shipped via PRs #820-#823 (`agnix tools check/detect`, `agnix schema --fix`, LLM changelog triage CI).

### Added
- **`agnix tools check` + `agnix tools detect` for version-pin drift (#717)**. Two new subcommands for keeping `.tool_versions` in `.agnix.toml` honest against what's actually installed on PATH:
  - **`agnix tools check`** walks every pinned/installed pair, classifies the outcome (`[ok]`, `[drift]`, `[unpinned]`, `[missing]`), prints a report, and exits 0 by default. With `--strict` it exits 1 on any `[drift]` or `[missing]` - fits pre-commit and CI.
  - **`agnix tools detect`** runs `<cli> --version` for each supported tool found on PATH and prints a suggested `[tool_versions]` TOML snippet. With `--write` it merges the detected versions into `.agnix.toml`'s `[tool_versions]` section in place, preserving comments, blank lines, and untouched keys via a pure string-level transform (no TOML round-trip that would lose comments).
  - Resolves petemounce's #717 thread ending where you agreed to "auto-detect and warn. If the user pinned it, it's legit. If not, I detect and warn." Warn-by-default in `check`, `--strict` gives fail-by-default for his pre-commit case. Exact-match comparison (range matching deferred).
  - Semver extractor accepts `N.N.N` with optional pre-release / build-metadata (`beta.3`, `+1234`), skips two-segment versions like `v20.11`, and parses the first match in stdout+stderr combined so CLIs logging to either stream are covered.
  - Scoped to the 4 tools ToolVersions already covers (claude_code, codex, cursor, copilot). Expanding ToolVersions to cover all 11 validated tools is a separate refactor the commands will inherit for free.
  - 19 unit tests (version extraction edge cases + classify-outcome + TOML section round-trip including comment preservation) plus 5 CLI integration tests covering subcommand help discoverability, `check` exit-0 path with nothing pinned, `check --strict` exit-1 path via a pinned-but-missing-CLI fixture (guarded to degrade gracefully when the CLI is unexpectedly present), and `detect --write` exit-0 regardless of whether tools are on the runner's PATH. Locale entries in en/es/zh-CN. Closes #717.
- **`agnix schema --fix` for source-controlled schema drift detection (#716)**. Pete source-controls `schemas/agnix.json` and wanted a pre-commit hook that regenerates it when the agnix binary is bumped. New `--fix` flag reads the current target file, compares against the binary's live schema output, and overwrites only when they differ. Defaults the target path to `schemas/agnix.json` when `--output` is absent. Silent on clean runs (pre-commit stays quiet on no-op), prints `Schema created: <path>` or `Schema updated: <path>` when it writes. Creates parent directories as needed. `.pre-commit-hooks.yaml` ships a new `agnix-schema` hook entry that runs `agnix schema --fix` with `always_run: true` + `pass_filenames: false`. 5 new integration tests cover create-missing, silent-on-clean, update-on-drift, custom path with parent creation, and --help discoverability. Closes #716.

### Changed
- **Schema output now ends with a trailing newline**. Affects both legacy modes (`agnix schema` to stdout and `agnix schema --output <path>`) and the new `--fix` mode. Matches what most editors and formatters produce, so source-controlled schema files round-trip cleanly without spurious "no newline at EOF" diffs. Consumers that grep or diff schema output byte-for-byte may need a one-time refresh; schema parsers are unaffected (trailing whitespace in JSON is legal).
- **LLM-assisted changelog triage in tool-release-watch (#802)**. When `GLM_API_KEY` is set and a tool declares `changes_of_interest` in `.github/tool-release-baselines.json`, the watcher now runs `scripts/glm-extract.js --mode=agnix-triage` after fetching the release notes. The LLM filters the notes down to validator-relevant items + rule candidates using the per-tool descriptor (`config_surfaces`, `relevant`, `irrelevant`). The filtered summary is posted as `## Agnix Triage (auto-filtered)` at the top of the issue body, with the full upstream changelog preserved in a `<details>` block below. Gracefully falls back to raw changelog on any LLM failure (missing key, empty response, HTTP error, node unavailable) - zero regressions vs. prior behavior. `changes_of_interest` descriptors authored for 10 of 11 tracked tools (all except amp, which is already filtered via RSS CDATA). Closes #802.

## [0.21.0] - 2026-04-26

Shipped via PRs #810-#819 (v0.21 rule-candidates sprint: 9 new rules, 3 new validators, rule-bookkeeping automation, safe auto-fixes for Kiro toolSearch).

### Changed
- **Auto-fix for KR-SET-001/002/003 type coercion**. The three Kiro settings rules now ship safe auto-fixes for the common case of "user wrote a string when the docs say bool/number". KR-SET-001 strips quotes + normalizes case on `"true"` / `"False"` / `"TRUE"` → `true`/`false`; KR-SET-002/003 strip quotes on numeric strings (KR-SET-003 only accepts integer strings since minTokens must be whole). Fixes are marked `safe: true` - Kiro rejects quoted booleans/numbers anyway, so unquoting preserves user intent exactly. Other paths (negative values, fractional tokens, non-bool-ambiguous strings like "yes") stay manual. Audit of all 9 rules from the sprint found only these 3 to be mechanically fixable - the others require user-specific values (API tokens, server names, URL templates) that can't be guessed. 19 new unit tests covering autofix paths + `find_value_span` JSON-value-slicing helper.
- **Rule bookkeeping: extend automation to VALIDATION-RULES.md footer stats**. `scripts/sync-rule-bookkeeping.js` now also syncs the three derived lines at the end of `knowledge-base/VALIDATION-RULES.md`: **Total Coverage** (N rules across M categories), **Certainty** (HIGH/MEDIUM/LOW counts), and **Auto-Fixable** (count + percentage). Previously these drifted whenever a rule was added or a rule's `autofix` flag flipped - now they're derived from the rules.json source of truth on every sync run.
- **Rule bookkeeping automation (#129)**. Adding a rule previously meant hand-updating eight or so derived locations - `total_rules` and `last_updated` in `knowledge-base/rules.json`, the `crates/agnix-rules/rules.json` mirror, the "N rules" / "N validators" phrases in CLAUDE.md/AGENTS.md/README.md, and the website docs regen. New `scripts/sync-rule-bookkeeping.js` handles them all from the single source of truth: run it after editing `rules.json` (optionally with `--validators=N` if a new validator was registered) and it syncs every derived file. CI now runs `node scripts/sync-rule-bookkeeping.js --check --skip-docs` in the `test` job so drift fails the build.

### Added
- **GM-AG-001: Validate `auth` block in Gemini CLI agent MCP config (#809)**. Gemini CLI v0.39.0 added an `auth` block to `mcp_servers.*` entries in local agent markdown frontmatter (`.gemini/agents/*.md`) - see google-gemini/gemini-cli#24770. Two variants: `type: "google-credentials"` (only `scopes` allowed) and `type: "oauth"` (`client_id`, `client_secret`, `scopes`, `authorization_url`, `token_url`). GM-AG-001 enforces the discriminator, rejects unknown fields per variant, type-checks string/array values, and validates URL shape. Introduces `FileType::GeminiAgent` for `.gemini/agents/*.md` detection + a new `GeminiAgentValidator` with its own frontmatter extraction + auth-block line scanner. 24 unit tests + valid/invalid fixtures. New `gemini-agents` rule category. Closes #809.
- **KR-SET-001 + KR-SET-002 + KR-SET-003: Validate Kiro Tool Search settings (#808)**. Kiro CLI 2.1 added the Tool Search feature configured via flat-key JSON in `.kiro/settings.json` (or `~/.kiro/settings.json`): `toolSearch.enabled` (boolean master toggle, default false), `toolSearch.minPct` (number, default 5), and `toolSearch.minTokens` (integer, default 50000). Docs at kiro.dev/docs/cli/mcp/tool-search/. Introduces a new `FileType::KiroSettings` variant + detection for files named `settings.json` with a `.kiro` parent directory, a new `KiroSettingsValidator`, and three rules: KR-SET-001 (HIGH, non-boolean `toolSearch.enabled`), KR-SET-002 (MEDIUM, type/negative/>100 on `toolSearch.minPct`), KR-SET-003 (MEDIUM, type/negative/fractional on `toolSearch.minTokens`). 23 unit tests + valid/invalid fixtures. New `kiro-settings` rule category. Closes #808.
- **CC-HK-026 + CC-HK-027: Validate required fields on `type: "mcp_tool"` hooks (#804)**. Claude Code v2.1.118 added the `mcp_tool` hook action type; the docs at code.claude.com/docs/en/hooks#mcp-tool-hook-fields specify `server` (required string, names an already-connected MCP server) and `tool` (required string, names the tool to invoke), plus optional `input` (object for tool arguments with `${path}` substitution). CC-HK-026 flags missing/empty/non-string `server`; CC-HK-027 flags the same for `tool`. Both are HIGH severity (hook will fail at runtime), independently disableable. Also updated the typed `Hook::McpTool` schema in `schemas/hooks.rs` with the correct shape (was a stub with wrong fields). 8 new tests + valid/invalid fixtures. Closes #804.
- **CC-SET-001: Validate `prUrlTemplate` in `.claude/settings.json` (#803)**. Claude Code v2.1.119 added `prUrlTemplate` as a top-level settings key that points the footer PR badge at a custom code-review URL instead of github.com. CC-SET-001 flags three misconfigurations: (a) non-string values (ERROR), (b) empty strings (ERROR, badge would never render), (c) strings with none of the documented placeholders `{host}`, `{owner}`, `{repo}`, `{number}`, `{url}` (WARNING, every PR would resolve to the same static URL). Ships with a new `ClaudeSettingsValidator` scoped to `.claude/settings.json`, `.claude/settings.local.json`, and `.claude/managed-settings.json` so sibling tools (`.amp/settings.json`, etc.) that share the Hooks FileType aren't false-positived. 19 unit tests + valid/invalid fixtures. Introduces a new `claude-settings` rule category to distinguish top-level settings rules from hooks, memory, skills, etc. Closes #803.
- **CDX-CFG-029: agents.max_threads incompatible with multi_agent_v2 (#806)**. In rust-v0.125.0 Codex rejects the config at load time with "agents.max_threads cannot be set when multi_agent_v2 is enabled" - the v2 agent lifecycle manages threading internally and accepting the legacy limit alongside creates conflicting semantics (openai/codex#19129). CDX-CFG-029 detects the feature in either shape Codex accepts (flat `[features] multi_agent_v2 = true` or table `[features.multi_agent_v2] enabled = true`) and errors when `[agents] max_threads` is also set. Closes #806.
- **CDX-CFG-028: Reject unsupported inline MCP `bearer_token` field (#805)**. In rust-v0.125.0 Codex runtime rejects `mcp_servers.<name>.bearer_token` and requires `bearer_token_env_var` instead; schemars generation also dropped the field (openai/codex#19294). agnix now emits a HIGH-severity diagnostic pointing users at the correct replacement, with a specific suggestion that keeps secrets out of the config file. Removed `bearer_token` from `KNOWN_MCP_SERVER_KEYS` and suppressed it from the generic CDX-CFG-006 (nested unknown-key) path when CDX-CFG-028 is enabled, so users get one specific diagnostic rather than two. Disabling CDX-CFG-028 intentionally falls through to CDX-CFG-006 so the field is never silently accepted. Closes #805.

### Changed
- **MCP validator now accepts flat top-level server-map shape (#807)**. Codex rust-v0.123.0 made plugin MCP loading accept both `{ "mcpServers": {...} }` (the MCP spec / Claude Code / Cursor shape) and a flat `{ "serverName": {...}, ... }` top-level map. Previously agnix's `extract_mcp_servers` silently returned empty when `mcpServers` was absent, so per-server rules (MCP-009..012, MCP-024) didn't fire on flat-form files. Now the extractor falls back to reading the root object as a server map when every top-level value looks like a server config (has `command` or `url`). Guardrails: when `mcpServers` is present it still wins (flat shape is fallback-only), and generic JSON-RPC payloads + partial typos are rejected conservatively so the heuristic doesn't misread non-server JSON as servers. 8 new unit tests cover both shapes plus the rejection guardrails. Closes #807.
- **Tool-release watcher triage (2026-04-25)**: full changelog review of 8 tracked tools against their validators. Bumped baselines in `.github/tool-release-baselines.json` and `Last Reviewed` in `knowledge-base/RESEARCH-TRACKING.md` for Claude Code (v2.1.117 → v2.1.119), Codex CLI (rust-v0.122.0 → rust-v0.125.0), OpenCode (v1.14.20 → v1.14.25), Kiro CLI (2.0.1 → 2.1.1), Cline (v3.80.0 → v3.81.0), Cursor (3.1.17 → 3.2.11), Roo Code (v3.52.1 → v3.53.0), Gemini CLI (v0.38.2 → v0.39.1). No validator code changes — rule candidates surfaced (Claude Code `prUrlTemplate`, `type:"mcp_tool"` hook action; Codex `.mcp.json` dual-shape, `agents.max_threads`+`multi_agent_v2` conflict, `bearer_token` rejection; Kiro `toolSearch.enabled`; Gemini agent MCP `auth` block) are filed as separate follow-up issues so each gets a proper design pass against upstream docs. Closes #778, #779, #780, #781, #782, #795, #796, #797.

## [0.20.1] - 2026-04-25

Shipped via PR #800.

### Fixed
- **#799 + full i18n audit: 84 missing rule-locale keys across 37 rules** - a comprehensive audit of every `t!("rules.X.Y")` call against `locales/en.yml` surfaced 84 missing entries, spanning Codex (CDX-CFG-013..022, CDX-APP-002/003), Kiro (KIRO-010/011/013/014, KR-AG-008..013, KR-HK-007/009/010, KR-MCP-003/004, KR-PW-005..008), and OpenCode (OC-AG-001/002, OC-CFG-001/005/006/007). Every one would have rendered the lookup key to users instead of the diagnostic text — same regression class as #799 but much wider. Added complete entries (message + suggestion, plus type_error/local_missing/etc where the code expects them). New automated regression guard `i18n_tests::test_every_rule_locale_key_referenced_in_source_resolves` walks `src/**/*.rs` at test time, extracts every literal `t!("rules.X.Y")` reference (word-boundary match so `format!(...t!(...)...)` calls within other macros are handled correctly), and fails CI if any key is missing from `locales/en.yml` — so this class of bug can never ship silently again.
- **#798 XML-balance false positive on `list<string>`** - bare lowercase primitive-type names in `<...>` inside Markdown tables or prose (`list<string>`, `map<string,int>`, `Vec<&str>`) were flagged as unclosed XML tags. Extended `is_likely_type_parameter` with a lowercase-primitive allowlist (`str`, `string`, `int`, `bool`, `float`, `char`, `byte`, `list`, `map`, `vec`, `slice`, etc) plus Rust sized int/float pattern (`i32`, `u64`, `f32`). Guardrail test ensures non-primitive lowercase tags (e.g. `<custom>`) still flag.

## [0.20.0] - 2026-04-24

### Changed
- **Dependency bumps (dependabot queue drain)**: consolidated 8 open dependabot PRs (#783-#790) into a single verified branch:
  - Rust crates: `rayon 1.10 -> 1.12`, `toml 0.8 -> 1.x` (the clean `cargo update` resolved to the latest 1.x release at merge time; coexists with `rust-i18n-support`'s `0.8.x`), `rmcp 1.4 -> 1.5`, `similar 3.0 -> 3.1`, `uuid 1.23.0 -> 1.23.1`.
  - CI actions: `actions/setup-node` in `tool-release-watch.yml` bumped `v4.4.0 -> v6.4.0`; other `setup-node` callers bumped `v6.3.0 -> v6.4.0`; `taiki-e/install-action 2.75.17 -> 2.75.21`; `anthropics/claude-code-action@v1` SHA updated to `e58dfa5` (v1.0.101 -> v1.0.105).
  - `deny.toml` skip list updated: the post-bump dep tree dropped `0.48.5` from several `windows_*` arch crates and added a new `0.53.1` family (transitive via newer tokio/notify).
  - `cargo audit` ignores two new transitive advisories from `rust-i18n-macro 3.1.2` → `libyml` (RUSTSEC-2025-0067) and `serde_yml` (RUSTSEC-2025-0068); both tracked in `docs/RUSTSEC-ADVISORIES.md` for removal when rust-i18n migrates off `serde_yml`.
  - Full workspace build + `cargo test` + `cargo clippy --workspace --all-targets -- -D warnings` pass after the bump.

## [0.19.0] - 2026-04-23

### Added
- **Output-style validator (CC-OS-001..006)** - new validator for `.claude/output-styles/*.md` files, surfaced during the Claude Code v2.1.117 triage (#745). The output-style frontmatter spec was added in v2.1.94 with the `keep-coding-instructions` field. New rules: CC-OS-001 missing description (LOW), CC-OS-002 invalid `keep-coding-instructions` type (HIGH), CC-OS-003 unknown frontmatter key (MEDIUM), CC-OS-004 empty body (MEDIUM), CC-OS-005 name exceeds 64 chars (LOW), CC-OS-006 invalid frontmatter syntax (HIGH). All non-autofix. New `FileType::ClaudeOutputStyle`, `OutputStyleSchema`, `OutputStyleValidator`. Total rules: 399 -> 405.
- **Daily tool-release watcher** (`.github/workflows/tool-release-watch.yml`, `scripts/check-tool-releases.sh`, `scripts/glm-extract.js`) - polls every supported tool's release feed daily at 7am UTC and opens a per-tool issue when a new release is detected. Supports four source types via `.github/tool-release-baselines.json`: GitHub releases (claude-code, codex, opencode, copilot via `microsoft/vscode-copilot-chat`, cline, roo-code, gemini-cli), JSON update endpoint (cursor's `api2.cursor.sh` stable channel), HTML scrape with regex (kiro, windsurf), and RSS slug (amp). Per-tool `notes_extractor` selects between LLM-extracted markdown via GLM (`glm-5` by default; activates only when `GLM_API_KEY` repo secret is set), `<item><description>` CDATA parse, or stub link. Issues are deduped by `tool-release:<id>` label so re-runs comment on existing open issues. `workflow_dispatch` accepts `tool` filter and `update_baselines: true` toggle.
- **Playground state in URL** - playground configs are now shareable by link via `?file=`, `?tool=`, and `?code=` querystring params (URL-safe base64 for UTF-8 content, debounced writes, capped at 6 KB to stay URL-safe).

### Changed
- **Clippy gate now covers tests and benches** - `cargo clippy` in `.github/workflows/ci.yml` and `scripts/pre-push-rust` now runs with `--all-targets --all-features`, so warnings in test, bench, and example code fail the build instead of slipping through. Surfaced and fixed 8 latent warnings: `items_after_test_module` in `agnix-cli/src/main.rs`, `unnecessary_literal_unwrap` and `Ok(...).unwrap()` in `agnix-cli/src/sarif.rs` and `agnix-core/tests/api_contract.rs` (both intentional contract tests, marked `#[allow]`), needless `<'a>` lifetime in `agnix-cli/tests/kiro_fixture_inventory.rs`, deprecated `criterion::black_box` -> `std::hint::black_box` in `agnix-core/benches/validation.rs`, `needless_borrows_for_generic_args` in `agnix-core/src/rules/cross_platform.rs` and `agnix-core/src/rules/project_level.rs` (3 sites), `unnecessary_cast` in `agnix-lsp/src/backend/tests.rs`, and unused `DiagnosticLevel` / `LintConfig` imports in `agnix-lsp/tests/lsp_integration.rs`.
- **Tool-tier list reorganised** in `CLAUDE.md` / `AGENTS.md` - split into "Validated" (the 11 tools with a per-tool validator in `crates/agnix-core/src/rules/`) and "Watchlist" (8 aspirational entries with no validator yet) so a reader can tell at a glance what agnix actually supports today. `knowledge-base/RESEARCH-TRACKING.md` aligned: Kiro CLI moved B-tier -> S-tier (matches the canonical tier list), Roo Code repo URL updated (`RooVetGit/Roo-Code` -> `RooCodeInc/Roo-Code` after upstream rename), and watchlist entries removed from the per-tier tables since they have no rules to track.
- **Search UX** - the top-right search now shows 8 inline preview hits as you type (via `searchResultLimits` on `docusaurus-search-local`) instead of only a "See all results" link.
- **Docs drift** - updated validation rule count from 385 to 399 across 20+ user-facing locations: `CLAUDE.md`, `AGENTS.md`, `README.md`, `SPEC.md`, `npm/README.md`, `crates/agnix-lsp/README.md`, `docs/EDITOR-SETUP.md`, Neovim and VS Code editor READMEs, `editors/vscode/package.json`, `editors/zed/README.md`, `knowledge-base/INDEX.md` (5 places), `knowledge-base/README.md`, `plugin/.claude-plugin/plugin.json`, `plugin/commands/agnix.md`, `plugin/skills/agnix/SKILL.md`, `skills/agnix/SKILL.md`, `crates/agnix-mcp/src/main.rs` server instructions (3 places), and website docs (intro, getting-started, contributing). `rules.json` is the source of truth; these human-written references had drifted.
- **CONTRIBUTING tone** - `CONTRIBUTING.md` and `website/docs/contributing.md` use first-person singular ("I welcome", "I want to know") since agnix is single-maintainer. Previously used "we" which implied a team.
- **Docusaurus** - bumped `@docusaurus/core` and `@docusaurus/preset-classic` from 3.9.2 to 3.10.0.
- **Cursor 3.0.0 -> 3.1.17 doc refresh + URL migration** (#749) - re-verified all 19 CUR-* rules against the upstream changelog at `cursor.com/changelog` (3.0 "New Cursor Interface" 2026-04-02, two patch posts 2026-04-08 / 2026-04-15, 3.1 "Tiled Layout and Upgraded Voice Input" 2026-04-13). The 3.0/3.1 features are all UX-side (Agents Window, /worktree, /best-of-n, Design Mode, tiled layout, voice input, Canvases) or cloud-side (Bugbot learned rules, Bugbot MCP) - none touch any on-disk file agnix validates. MDC frontmatter (`description`, `globs`, `alwaysApply`), Cursor agent fields (`name`, `description`, `model`, `readonly`, `is_background`), and the 20 hook events all match agnix's allow-lists exactly (verified against the new docs). No code changes required. Cursor's docs URL structure migrated upstream: `/docs/context/rules` -> `/docs/rules` (CUR-001..009), `/docs/agent/hooks` -> `/docs/hooks` (CUR-010..013, CUR-017..019), `/docs/context/subagents` -> `/docs/subagents` (CUR-014/015). Updated 18 source URL references across 18 rule entries (CUR-016 cloud-agent URL is unchanged). Bumped `verified_on` for all 19 CUR-* rules to 2026-04-22; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for Cursor from 2026-02-26 to 2026-04-22; expanded the Config Format column to list all 5 file types Cursor validates (was only listing `.cursor/rules/*.mdc` and `.cursorrules`; added `.cursor/hooks.json`, `.cursor/agents/*.md`, `.cursor/environment.json`); updated the per-doc-source breakdown rows to use the new URLs.
- **Cline v3.77.0 -> v3.80.0 doc refresh** (#746) - re-verified all 10 Cline rules (CLN-001..006, CLN-009 + CL-SK-001..003; CLN-007/008 are reserved IDs not currently defined) against the upstream `https://docs.cline.bot/features/cline-rules/overview` and `https://docs.cline.bot/features/hooks` docs. The 3-version bump introduced `globalSkills` enterprise remote config with `alwaysEnabled` enforcement (v3.79.0/v3.80.0), removed foreground terminal mode (v3.80.0), added quota-exceeded UI, and fixed long-conversation OOM crashes - none of these touch any on-disk file agnix validates. `globalSkills`/`alwaysEnabled` live exclusively in Cline's `RemoteConfigSchema` (delivered over the network via the enterprise remote-config API), not in `.cline/skills/*/SKILL.md` or `.clinerules/skills/*/SKILL.md` frontmatter. Foreground terminal removal is VS Code extension internals; agnix has no validator for Cline settings files. Verified the v3.77.0 changelog mention "Polish Notification hook functionality" against the official hooks docs - `Notification` is NOT a valid Cline hook event (the 8 valid events match agnix's `VALID_HOOK_EVENTS` exactly: TaskStart, TaskResume, TaskCancel, TaskComplete, PreToolUse, PostToolUse, UserPromptSubmit, PreCompact). No code changes required. Bumped `verified_on` for all 10 Cline rules to 2026-04-22; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for Cline from 2026-02-05 to 2026-04-22; expanded the Config Format column to list all 5 file types Cline validates (was only listing 2) and filled in the Rules column (was `--`).
- **Kiro CLI 1.28.3 -> 2.0.1 doc refresh** (#751) - re-verified all 51 Kiro rules (KIRO-* steering, KR-AG-* agents, KR-HK-* hooks, KR-MCP-* MCP, KR-PW-* powers, KR-SK-* skills) against the upstream `https://kiro.dev/changelog/cli/` HTML changelog and the relevant pages under `https://kiro.dev/docs/`. The 1.28 -> 2.0 jump was platform expansion (Windows native, headless mode `KIRO_API_KEY`, TUI graduation, granular tool trust, session settings tool, simplified agent creation) - none of those add fields to any of the 5 Kiro file types agnix validates. Two ambiguous changelog mentions (`availableAgents`/`trustedAgents` from v1.25, `knowledgeIndex` resource type from v1.23/v1.24) were verified against `kiro.dev/docs/cli/custom-agents/configuration-reference` and confirmed NOT to appear in `.kiro/agents/*.json` field lists - they're either global settings or were never shipped as documented config. No code changes required. Bumped `verified_on` for all 51 Kiro rules to 2026-04-22; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for Kiro CLI from 2026-02-05 to 2026-04-22 (also added `.kiro/powers/*/POWER.md` to the Config Format column - it was missing). Discovered: agnix has FIVE Kiro validators, not four - `kiro_power.rs` (KR-PW-001..008) for `.kiro/powers/*/POWER.md` was undocumented in earlier triage briefings.
- **OpenCode v1.14.20 -> v1.14.21 doc refresh** (#766) - re-verified all 46 OC-* rules against the upstream changelog. v1.14.21 is a runtime/UI-only patch (LSP pull diagnostics support, bare Git repo project caching, session compaction improvements, UTF-8 BOM preservation, Roslyn for C#, Mistral high reasoning variant, TUI/Desktop fixes) - zero on-disk file schema changes. No code changes required. Bumped `verified_on` for all 46 OC-* rules to 2026-04-23; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for OpenCode 2026-04-22 -> 2026-04-23 and added OC to the Rules column (was just `AGM, XP`).
- **Roo Code v3.51.1 -> v3.52.1 doc refresh** (#753) - re-verified all 6 ROO-* rules against the upstream `CHANGELOG.md`. v3.52.0 added Poe AI provider, MiniMax model fixes, xAI Grok-4.20 + GPT-5.4 model catalog updates; v3.52.1 added the IDE-side JSON schema for `.roomodes` autocomplete + UI cleanup. None of these touch any on-disk file agnix validates: provider/model lists are not allowlisted, and agnix's `parse_roomodes` is permissive (only reads `slug`, `name`, `roleDefinition`, `groups` — ignores `whenToUse`, `description`, `customInstructions`, `source`, etc.). No code changes required. Bumped `verified_on` for all 6 ROO-* rules to 2026-04-23; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for Roo Code 2026-02-05 -> 2026-04-23; expanded the Config Format column to list all 6 file types Roo validates (was only listing `.roo/rules/*.md`); filled in Rules column (was `--`, now `ROO`).
- **amp (Sourcegraph) `amp-free-is-ad-free` doc refresh** (#744) - the news post is a pricing/business announcement (Amp Free no longer shows ads). Zero on-disk file schema impact. No code changes. Bumped `verified_on` to 2026-04-23 for all 5 amp rules (AMP-001..004 + AMP-SK-001); bumped `RESEARCH-TRACKING.md` "Last Reviewed" for amp 2026-02-05 -> 2026-04-23 and filled in the Rules column (was `--`, now `AMP, AMP-SK`).
- **Gemini CLI v0.36.0 -> v0.38.2 doc refresh** (#750) - re-verified all 9 GM-* rules. Many runtime/UX/sandbox/browser-agent changes in this cumulative window; only schema-relevant addition was `experimental.adk.agentSessionNoninteractiveEnabled` in v0.37.0. agnix's GM-* rules are permissive on settings.json (GM-004 validates hooks structure only, GM-009 catches parse errors only), so no false-positive risk. No code changes. Bumped `verified_on` for all 9 GM-* rules to 2026-04-23; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for gemini cli 2026-02-05 -> 2026-04-23, normalized Rules column from `GM-` to `GM`.
- **Windsurf Wave 13 -> Wave 14 doc refresh** (#754) - Wave 14 added Arena Mode (run two Cascade agents side-by-side), Plan Mode (`megaplan`), team-admin default-model setting. All runtime UI / cloud features. Zero on-disk schema impact. No code changes. Bumped `verified_on` for all 5 WS-* rules to 2026-04-23; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for Windsurf 2026-02-05 -> 2026-04-23, filled in Rules column (was `--`, now `WS, WS-SK`).

### Fixed
- **Codex CLI rust-v0.122.0 -> rust-v0.123.0 catch-up** (#765) - upstream `config-schema.json` (verified 2026-04-23) gained 1 new top-level key: `experimental_thread_store_endpoint` (per #18714 in v0.123.0). Without this fix, agnix would false-positive **CDX-004** (unknown TOML top-level key) for any v0.123.0+ config. Added to both `KNOWN_TOP_LEVEL_KEYS` (schemas/codex.rs, used by CDX-004) and `KNOWN_CONFIG_TOP_LEVEL_KEYS` (rules/codex.rs, used by CDX-CFG-006) plus regression tests for both the TOML and JSON paths. Bumped `verified_on` for all 58 CDX-* rules to 2026-04-23. Other v0.123.0 changes (amazon-bedrock model provider #18744, /mcp verbose #18610, plugin MCP loading dual format #18780, realtime handoffs #18597, `remote_sandbox_config` #18763, model metadata refresh) need no agnix changes — `remote_sandbox_config` does not appear as a top-level key in the published schema; model providers are not allowlisted by agnix; the rest are runtime/CLI/UI.
- **Claude Code v2.1.117 -> v2.1.118 catch-up** (#764) - upstream v2.1.118 added `type: "mcp_tool"` so hooks can invoke MCP tools directly. Without this fix, agnix would false-positive **CC-HK-016** (unknown hook type) on every v2.1.118+ user that follows the release notes. Added `"mcp_tool"` to both `valid_types` arrays AND `known_non_command` arrays in `crates/agnix-core/src/rules/hooks/helpers.rs` (4 sites total — two for the strict-fields pass, two for the async-on-non-command pass) plus a regression test asserting `mcp_tool` doesn't trigger CC-HK-016. Note: as of 2026-04-23 the docs at `code.claude.com/docs/en/hooks` only list 4 types; the v2.1.118 release notes are authoritative for the new `mcp_tool` type until the docs catch up. Bumped `verified_on` for all 25 CC-HK-* rules to 2026-04-23. Other v2.1.118 changes (vim visual mode, `/cost`+`/stats`->`/usage`, custom themes, plugin `themes/` directory, `DISABLE_UPDATES`, `wslInheritsWindowsSettings` policy key, `autoMode.*` `"$defaults"` token, `claude plugin tag`, OAuth and credential bug fixes) need no agnix changes — they're runtime/UI/CLI behavior or settings.json fields agnix doesn't validate directly.
- **GitHub Copilot v0.42.2 -> v0.43.0 catch-up** (#748) - upstream PR `microsoft/vscode-copilot-chat#4964` (in v0.43.0) makes the `description` frontmatter field on `.instructions.md` files a user-visible feature in the VS Code Chat Customizations UI. Without this fix, agnix would false-positive **COP-004** (unknown frontmatter key) and offer an auto-fix to delete the line on every v0.43.0+ user that follows the docs. Added `"description"` to `KNOWN_KEYS` and a typed `description: Option<String>` field on `CopilotScopedSchema` in `crates/agnix-core/src/schemas/copilot.rs` plus two regression tests (parse + unknown-key check). Documentation: bumped `verified_on` for all 25 COP-* rules to 2026-04-22; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for GitHub Copilot from 2026-02-05 to 2026-04-22. Verified other v0.43.0 changes (hooks/plugins UI wiring, AGENTS.md/CLAUDE.md multi-root discovery fix, internal NES/session/telemetry refactors) need no agnix changes - they're UI/runtime only with no schema impact.
- **OpenCode v1.3.13 -> v1.14.20 catch-up** (#752) - upstream PR `anomalyco/opencode#13748` (in v1.3.16) added the `tui.mouse: bool` config key to disable terminal mouse capture. Without this fix, agnix would false-positive **OC-TUI-001** (unknown TUI key) on any current OpenCode config that includes `{"tui": {"mouse": false}}`. Added `"mouse"` to `KNOWN_TUI_KEYS` in `crates/agnix-core/src/schemas/opencode.rs` plus two regression tests (`mouse: false` and `mouse: true`). Documentation: bumped `verified_on` for all 46 OC-* rules to 2026-04-22; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for OpenCode from 2026-02-05 to 2026-04-22. Verified other schema additions in the bump window (MCP `oauth_redirect_uri` in v1.4.3, `compaction.autocontinue` in v1.4.4, `compaction.preserve_recent_tokens` in v1.14.19, LLM Gateway provider in v1.4.9) need no agnix changes - they extend optional sub-fields agnix doesn't enforce. Note: as of v1.14.x, upstream `config.ts` deprecates the in-config `tui` block in favour of a separate `tui.json` file; agnix's TUI validator continues to help users on v1.3-v1.4 and users who keep the deprecated form. Migrating to validate `tui.json` is a future enhancement, not a blocker for this triage.
- **Codex CLI rust-v0.118.0 -> rust-v0.122.0 catch-up** (#747) - upstream `config-schema.json` (verified 2026-04-22) gained 8 new top-level keys (`experimental_realtime_start_instructions`, `experimental_realtime_ws_startup_context`, `include_apps_instructions`, `include_environment_context`, `include_permissions_instructions`, `marketplaces`, `realtime`, `tool_suggest`). Without this fix, agnix would false-positive **CDX-004** (unknown TOML top-level key, primary path for `.codex/config.toml`) and CDX-CFG-006 (its JSON/YAML equivalent) on any current Codex config that uses them. Added all 8 to `KNOWN_TOP_LEVEL_KEYS` in `crates/agnix-core/src/schemas/codex.rs` (the TOML path used by CDX-004) AND `KNOWN_CONFIG_TOP_LEVEL_KEYS` in `crates/agnix-core/src/rules/codex.rs` (the JSON/YAML path). Also added `realtime` and `marketplaces` to `KNOWN_TABLE_KEYS` since both can appear as TOML tables (`[realtime]`, `[[marketplaces]]`). Plus a regression test that runs an inline-table config and a section-table config and asserts zero CDX-004 diagnostics. Documentation: bumped `verified_on` for all 58 CDX-* rules to 2026-04-22; bumped `RESEARCH-TRACKING.md` "Last Reviewed" for Codex CLI from 2026-02-05 to 2026-04-22. Verified MCP server config (`env`, `env_vars`), AGENTS.md discovery refactor (#18035), filesystem deny-read globs (#15979), and PermissionRequest hooks (#17563) require no agnix changes - their upstream effects are runtime-only, additive, or already covered by existing validators.
- **Claude Code v2.1.90 -> v2.1.117 catch-up** (#745) - `Monitor` (the new built-in tool added in v2.1.98 for streaming events from background scripts) is now in `KNOWN_AGENT_TOOLS`, so `tools: [Monitor]` in agent frontmatter no longer false-positives CC-AG-009/CC-AG-010. `xhigh` (the new effort level for Opus 4.7, added in v2.1.111) is now in `schemas::skill::VALID_EFFORT_LEVELS` (the single source of truth shared by both agent CC-AG-014 and skill CC-SK-018 validation), so `effort: xhigh` no longer false-positives in either rule. The agent `color` field (display color for the task list and transcript) is now a typed field on `AgentSchema` and listed in `KNOWN_AGENT_FIELDS`, so `color: blue` no longer false-positives CC-AG-019. Documentation: bumped `verified_on` for CC-AG-009/010/011/014/019 and CC-SK-018 to 2026-04-22; added a single scope note at the top of the `CLAUDE CODE RULES (SUBAGENTS)` section in `VALIDATION-RULES.md` that agent-frontmatter `hooks` and `mcpServers` are loaded for both subagent spawning and `--agent` main-thread sessions (v2.1.116/v2.1.117); bumped `RESEARCH-TRACKING.md` "Last Reviewed" for Claude Code from 2026-02-05 to 2026-04-22.
- **Clippy errors under Rust 1.95** - collapsed nested `if` blocks into match guards in `kiro_steering.rs`, `roo.rs`, and `windsurf.rs`, and switched `fixes.rs` to `sort_by_key` with `Reverse`. Resolves `collapsible_match` and `unnecessary_sort_by` lints newly enforced on stable 1.95, unblocking CI on `main` and all open PRs.
- **`[files].exclude` silently half-worked** (#722) - previously this filter ran at `resolve_file_type`, which skipped per-file validators but left project-level rules (AGM-006, XP-004/005/006) collecting vendored paths by filename during the walk. A vendored `AGENTS.md` would still fire "Nested AGENTS.md" even when excluded. `[files].exclude` now joins the walker filter alongside top-level `exclude`, so both filters share one "don't look at this path" semantic and cross-file rules honour it too.
- **Pre-commit hook rescanned the whole repo** (#723) - `agnix` now accepts multiple positional paths, and `.pre-commit-hooks.yaml` no longer forces `pass_filenames: false` + trailing `.`. pre-commit's built-in optimisation works again: only the changed files get checked, not every eligible file in the repo.
- **Docs site versioning** - `/docs/` now serves the latest released version (0.18.0) instead of unreleased dev content, and dev docs moved to `/docs/next/` with an unreleased banner. Snapshotted `docs/` as `version-0.18.0` (lossless - no commits touched `docs/` after the v0.18.0 tag).
- **Release automation** - the `version-docs` job in `release.yml` now bumps `lastVersion` in `docusaurus.config.js` and includes the config change in the auto-opened docs PR, so `/docs/` automatically flips to point at the newly released version. Previously the snapshot was created but `lastVersion` stayed stale, which caused the v0.18.0 drift.

## [0.18.0] - 2026-04-02

### Added
- **Codex CLI plugin manifest validation** (CDX-PL-001 to CDX-PL-014) - 14 new rules for `.codex-plugin/plugin.json` manifests introduced in Codex CLI v0.117.0, covering manifest location, name validation, component paths, defaultPrompt constraints, interface URLs, asset paths, and unsupported fields
- **New FileType::CodexPlugin** variant with case-insensitive parent directory detection

## [0.17.0] - 2026-03-28

### Added
- **44 new validation rules** from March 2026 monthly spec drift review covering Claude Code hooks (CC-HK-020..025), skills (CC-SK-018..020), agents (CC-AG-014..017,019), plugins (CC-PL-011..014), memory (CC-MEM-014), Codex CLI (CDX-CFG-023..027), Cursor (CUR-017..019), Cline workflows/hooks/skills (CLN-005,006,009, CL-SK-002,003), Copilot CLI plugins/skills (COP-019..027), and OpenCode (OC-CFG-013, OC-AG-009, OC-DEP-005,006)
- **HTTP hook type support** for Claude Code hooks (`type: "http"` with url, headers, allowedEnvVars, timeout fields)
- **Full model ID support** - accept `claude-opus-4-6`, `claude-sonnet-4-6` etc. alongside short aliases in skill and agent frontmatter
- **Cline workflow/hook/skill detection** - file type detection now routes `.clinerules/workflows/`, `.clinerules/hooks/`, and `.clinerules/skills/` to the Cline validator
- **Copilot CLI plugin validation** - new rules for `plugin.json` manifests, CLI SKILL.md, and deprecated `infer` field

### Fixed
- **Spec-drift sentinel workflow** broken since Feb 25 (10+ consecutive failures) - multiline JSON output now uses heredoc syntax
- **CC-HK-001 false positives** - 11 new hook events added to allowlist (PostCompact, InstructionsLoaded, ConfigChange, CwdChanged, FileChanged, TaskCreated, WorktreeCreate, WorktreeRemove, Elicitation, ElicitationResult, StopFailure)
- **CC-HK-004 false positives** - matcher support expanded from 4 to 17 events (SessionStart, SessionEnd, Notification, SubagentStart/Stop, PreCompact, PostCompact, ConfigChange, FileChanged, StopFailure, InstructionsLoaded, Elicitation, ElicitationResult)
- **CC-SK-017 false positives** - `effort`, `paths`, `shell` added to known skill frontmatter fields
- **CC-AG false positives** - `maxTurns`, `effort`, `background`, `isolation`, `initialPrompt`, `mcpServers` added to agent schema
- **CDX-004/CDX-CFG-006 false positives** - 4 config keys added (approvals_reviewer, default_permissions, service_tier, openai_base_url)
- **CDX-CFG-011 false positives** - 3 feature flags added (fast_mode, codex_hooks, smart_approvals)
- **CUR-014 false positive** - subagent `name` and `description` changed from required to optional per Cursor docs
- **OpenCode false positive** - `codesearch` added to known permissions
- **Stale tracking data** - RESEARCH-TRACKING.md updated with current 386-rule inventory, fixed broken URLs (amp.dev, windsurf.com/docs), fixed rule prefix mismatches in spec-baselines.json

### Security
- Bump `picomatch` from 2.3.1 to 2.3.2 in editors/vscode and website (CVE-2026-33671, CVE-2026-33672) (#677).
- Override `serialize-javascript` to ^7.0.5 in website and vscode extension to fix CPU exhaustion DoS (GHSA-qj8w-gfj5-8c6v) (#693).

### Fixed
- Remove non-standard `version` field from SKILL.md frontmatter (XP-SK-001, code scanning alert #1062) (#693).
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- **Download URLs**: Updated hardcoded repository path from `avifenesh/agnix` to `agent-sh/agnix` across download scripts, editor extensions, and CI workflows (#676).

## [0.16.4] - 2026-03-23

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- **Release workflow**: Create GitHub release as draft before uploading assets, then publish - fixes immutable release protection blocking asset uploads (caused v0.16.3 to ship with zero binaries)

## [0.16.3] - 2026-03-19

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- **CC-MEM-006 false positive on bold positive before dash**: Fix `.trim()` stripping trailing space needed for ` - ` separator detection in `has_positive_before` check. Pattern `**Positive action** - Never negative` is now correctly recognized (#661).
- **XP-006 false positive for identical CLAUDE.md and AGENTS.md**: Skip "multiple instruction layers" warning when instruction files have identical content, since they are intentional copies for different tools (#660).
- **CDX-AG-002 false positive on prose words**: Require sensitive keywords like `token`, `secret`, `password` to appear in an assignment context (`=` or `:`) before flagging as a potential secret. Prose like "Token efficiency" no longer triggers (#659).

## [0.16.2] - 2026-03-15

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- **XML-001 false positives on Rust type references**: Wrap Rust type references in backticks to prevent XML tag misdetection (#646).
- **Self-validation build**: Use build-from-source for self-validation in CI to ensure agnix validates itself correctly (#646).

### Changed
- **CI self-validation**: Added self-validation step to the CI pipeline so agnix lints its own agent configuration files on every PR/push (#646).

## [0.16.1] - 2026-03-07

### Changed
- **MCP server compatibility**: Updated rmcp dependency from 0.16.0 to 1.1.0 and adapted code for non-exhaustive struct construction using `Default::default()` pattern (#636).

## [0.16.0] - 2026-03-06

### Added
- **Kiro and Codex S-tier alignment (38 new rules)**: Added 22 Kiro rules: `KIRO-010` through `KIRO-014` (missing inclusion mode, steering doc length, duplicate names, conflicting inclusion modes, markdown structure issues), `KR-AG-008` through `KR-AG-013` (agent missing name, agent missing prompt, duplicate tool entries, empty tools array, `toolAliases` references unknown tool, secrets in agent prompt), `KR-HK-007` through `KR-HK-010` (hook timeout out of range, duplicate event handlers, command uses absolute path, secrets in hook command), `KR-MCP-003` through `KR-MCP-005` (missing required args, invalid MCP URL, duplicate MCP server names), and `KR-PW-005` through `KR-PW-008` (step missing description, duplicate keywords, name invalid characters, secrets in power body). Added 16 Codex rules: `CDX-AG-004` through `CDX-AG-007` (AGENTS.md size limit, missing file references, missing project context, contradicts config.toml), `CDX-APP-002` through `CDX-APP-003` (invalid skills configuration, invalid profile configuration), and `CDX-CFG-013` through `CDX-CFG-022` (sandbox_workspace_write mode, model value, model_provider value, model_reasoning_summary value, history configuration, tui configuration, file_opener value, MCP OAuth config, model_context_window value, model_auto_compact_token_limit value). Brings total rule count to 342 (#603).
- **OpenCode expanded coverage (18 new rules)**: Added `OC-DEP-001` through `OC-DEP-004` (deprecation warnings for the `mode`, `tools`, `autoshare`, and `CONTEXT.md` fields), `OC-CFG-008` through `OC-CFG-012` (`logLevel` enum, `compaction.reserved` minimum, `skills` URL array, MCP server timeout, MCP OAuth config), `OC-AG-005` through `OC-AG-008` (`top_p` range, named color enum, redundant `steps`/`maxSteps` pair, `hidden` boolean type), `OC-LSP-001` through `OC-LSP-002` (LSP command requires `extensions` array, `extensions` must be non-empty), and `OC-TUI-001` through `OC-TUI-003` (unknown TUI keys, `scroll_speed` minimum value, `diff_style` enum). Brings total OpenCode rules to 43 and total rule count to 304 (#630).

## [0.15.0] - 2026-03-03

### Added
- **OpenCode validation rules**: Added validation rules for OpenCode configuration (#601).
- **OpenCode coverage follow-up**: Added `OC-CFG-002` (autoupdate value), `OC-CFG-003` (unknown top-level key), and `OC-PM-001` (invalid permission action), plus stricter MCP/agent type checks and localization keys for OpenCode diagnostics (#601).
- **Kiro target support**: Added `Kiro` to `TargetTool` and CLI `--target kiro` handling across CLI, core config, MCP, and LSP target parsing.
- **Kiro config validation parity**: `.agnix.toml` validation now accepts `tools = ["kiro"]` and Kiro-specific disabled rule prefixes (`KIRO-*`, `KR-SK-*`).
- **README supported tools update**: Added a Kiro row to the Supported Tools table with current rule coverage (`KIRO-*`, `KR-SK-*`) and current file surface (`.kiro/steering/**/*.md` and `.kiro/skills/**/SKILL.md`) (#596).
- **Kiro S-tier CI gate**: Added an explicit `Kiro S-tier Gate` step in the main CI test job that executes dedicated Kiro gate checks for target behavior, docs/rule parity integrity, and real-world manifest coverage on every PR/push (#602).
- **Kiro fixture expansion**: Added fixture packs for Kiro powers, agents, hooks, and MCP settings plus integration tests to keep the corpus present and CLI-runnable (#599).
- **Kiro real-world repo coverage**: Added/updated explicit Kiro-tagged real-world repos (`awsdataarchitect/kiro-best-practices`, `dereknguyen269/derek-power`, `cremich/promptz`, `Theadd/kiro-agents`) and tightened CI gating to require the expanded baseline in `tests/real-world/repos.yaml` (#598).
- **Kiro schema foundations**: Added dedicated schema modules for `.kiro/agents/*.json`, `.kiro/hooks/*.kiro.hook`, `POWER.md`, and Kiro MCP configs to support structured parsing with explicit error metadata (#595).
- **Kiro S-tier promotion**: Moved Kiro CLI from B tier to S tier in project memory docs (`CLAUDE.md`/`AGENTS.md`) and added Kiro CI gate coverage to prevent regression (#592).
- **Kiro file type detection expansion**: Added dedicated `KiroPower`, `KiroAgent`, `KiroHook`, and `KiroMcp` file type detection with registry coverage to route these surfaces through the validation pipeline (#594).

### Changed
- **Kiro docs and tests**: Expanded integration/contract tests for Kiro target paths and updated usage docs to clarify legacy `--target` behavior versus `tools = [...]` filtering.
- **Kiro authoring parity follow-up**: Kiro agent completions now emit JSON-formatted insert text (quoted values and JSON key syntax) and fixture docs now explicitly clarify that `KiroMcp` detection currently targets `.kiro/settings/mcp.json` only (#612, #613).

## [0.14.0] - 2026-02-27

### Added
- **`.clinerules/*.txt` file support**: agnix now detects and validates `.clinerules/*.txt` files as `ClineRulesFolder` file type. Rules CLN-001 through CLN-004 now apply to `.txt` files in addition to `.md` files, matching Cline's actual behavior.
- **CDX-006 rule**: Validates `project_doc_fallback_filenames` semantics in Codex CLI configuration (#569).

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- **OC-004 config key allowlist expanded**: Added 9 missing top-level keys (`autoshare`, `enterprise`, `layout`, `logLevel`, `lsp`, `mode`, `skills`, `snapshot`, `username`) to `KNOWN_TOP_LEVEL_KEYS` in the OpenCode schema, eliminating false-positive OC-004 warnings for valid opencode.json fields. All 9 OC rules re-verified against current OpenCode source on 2026-02-27.
- **CUR-016 environment.json validation rewritten**: Schema now matches the current Cursor Cloud Agent spec - `install` is required, `terminals` is optional (was previously required), and `build` (with `dockerfile` and `context`) and `update` fields are now validated. Snapshot-based approach replaced with field-level structural validation. Includes 12 new unit tests.
- **CUR-001 to CUR-016 verified_on dates updated**: All 16 Cursor rules re-verified against current Cursor documentation on 2026-02-26.
- **spec-baselines.json expanded**: Baseline entries added for CUR-007 through CUR-016 to enable cross-version regression detection.
- **Zed extension fixes**: Removed mdc language definition per upstream review (#559), added license files (#560), bumped extension version (#562).
- **Updated yanked wasm-bindgen and js-sys dependencies** (#561).

### Changed
- **Unified design system**: Import shared design tokens from agent-sh/design-system. Switch from Outfit to Inter font. Add font preconnect hints to Docusaurus config. Keeps teal accent and light/dark mode.
- **GitHub Copilot rule revalidation (COP-001 to COP-018)**: Refreshed evidence links and guidance for current custom-agent docs, added strict type checks for `infer` (boolean only), and aligned COP schema coverage for custom-agent keys (`name`, `disable-model-invocation`, `user-invocable`, `metadata`) with updated fixtures and generated rule docs (#567).
- **CI**: Added shared CI workflows, Claude Code review, and git hooks (#557).
- **Docs**: Updated Zed extension links to marketplace (#563).

## [0.13.0] - 2026-02-21

### Added
- **XP-008 rule**: New MEDIUM-severity cross-platform rule that warns when CLAUDE.md contains Claude-specific directives (context:fork, agent fields, allowed-tools, hooks, @import) outside a guarded `## Claude Code` section, helping users targeting Cursor avoid silently-ignored configuration

## [0.12.4] - 2026-02-21

### Security
- **Fix minimatch ReDoS vulnerability**: Added npm `overrides` in `website/package.json` to force `minimatch@^10.2.1`, resolving Dependabot alert #75 (ReDoS via repeated wildcards in `serve-handler`'s transitive `minimatch@3.1.2` dependency)
- **Update wasm-bindgen**: Bumped `wasm-bindgen` from 0.2.109 (yanked) to 0.2.110 along with related crates (`js-sys`, `web-sys`, `wasm-bindgen-test`, etc.)

### Performance
- **WASM conversion optimization**: Refactored `WasmDiagnostic::from_diagnostic` to take ownership of `Diagnostic` and its fields, eliminating unnecessary string cloning when converting diagnostics to the WASM-compatible representation in `agnix-wasm`

### Added
- **LSP `pub(crate)` testability refactor**: Made internal modules (`backend`, `code_actions`, `completion_provider`, `diagnostic_mapper`, `hover_provider`, `position`, `vscode_config`) and `Backend` struct fields/methods `pub(crate)` to enable crate-internal test access. Added `Backend::new_test()` constructor (gated behind `#[cfg(test)]`) and 18 new tests in `testability_tests.rs` verifying that all promoted `pub(crate)` items are accessible from the crate root. No public API changes.
- **Improved frontmatter parsing test coverage**: Added exhaustive unit tests for `frontmatter_value_byte_range`, `frontmatter_key_offset`, and `frontmatter_key_line_byte_range` in `agnix-core`. Covers unquoted/quoted values, comments, CRLF endings, indented keys, and malformed input.
- **`build_lenient()` on `LintConfigBuilder`**: New builder terminal that runs security-critical glob pattern validation (syntax, path traversal, absolute paths) while skipping semantic warnings such as unknown tool names and deprecated field warnings. Intended for embedders that accept future or unknown tool names without rebuilding. `ConfigError::AbsolutePathPattern` variant added for absolute-path glob patterns (#475)
- **Expanded autofix coverage**: Added `with_fix()` autofix support to 38 additional validation rules across AGM, AMP, AS, CC-AG, CC-HK, CC-PL, CC-SK, CDX, COP, CUR, GM, KIRO, MCP, OC, PE, and REF categories, bringing total fixable rules from 59 to 97 (42% of all rules)
- **Kiro steering file validation**: 4 new validation rules (KIRO-001 through KIRO-004) for `.kiro/steering/*.md` files - validates inclusion modes (`always`, `fileMatch`, `manual`, `auto`), required companion fields, glob pattern syntax, and empty file detection
- **Cross-platform and reference validation expansion**: 5 new rules - XP-007 (AGENTS.md exceeds Codex CLI 32KB byte limit), REF-003 (duplicate @import detection), REF-004 (non-markdown @import warning), PE-005 (redundant LLM instructions), PE-006 (negative instructions without positive alternatives)
- **Roo Code support**: 6 new validation rules (ROO-001 through ROO-006) for `.roorules`, `.roomodes`, `.rooignore`, `.roo/rules/*.md`, `.roo/rules-{slug}/*.md`, and `.roo/mcp.json` configuration files
- **Cursor expanded coverage**: Added 7 new validation rules (CUR-010 through CUR-016) for `.cursor/hooks.json`, `.cursor/agents/**/*.md`, and `.cursor/environment.json`, including stricter field validation and case-insensitive path detection.
- **Windsurf support**: Added 4 validation rules (WS-001 through WS-004) for `.windsurf/rules/*.md` and `.windsurf/workflows/*.md` directories, plus legacy `.windsurfrules` detection. Includes file type detection, character limit enforcement (12,000), and empty file warnings.
- **Gemini CLI expanded coverage**: Added 6 new validation rules (GM-004 through GM-009) for .gemini/settings.json hooks configuration, gemini-extension.json manifests, and .geminiignore files. Added 3 new file type detectors and validators.
- **Codex CLI expanded validation**: CDX-004 (unknown config keys), CDX-005 (`project_doc_max_bytes` exceeds 65536 limit); updated CDX source_urls to official docs
- **OpenCode expanded validation**: OC-004 (unknown config keys), OC-006 (remote instruction URL timeout warning), OC-007 (invalid agent definition), OC-008 (invalid permission configuration), OC-009 (variable substitution syntax validation)
- **`agnix-wasm` crate**: New WebAssembly bindings for the validation engine, enabling browser-based validation without a server
- **`validate_content()` API**: New pure function in `agnix-core` for validating content strings without filesystem I/O
- **`filesystem` feature flag**: `agnix-core` now gates filesystem-dependent code (`rayon`, `ignore`, `dirs`) behind a `filesystem` feature (enabled by default), allowing WASM compilation with `default-features = false`
- **`agnix-core` std requirement documentation**: Added crate-level documentation in `lib.rs`, `Cargo.toml`, and `README.md` clarifying that `agnix-core` requires `std` unconditionally and that the `filesystem` feature flag does not enable `no_std` support. Resolves downstream confusion for WASM consumers using `default-features = false` (#485)
- **Web playground UI polish**: Teal gradient background, staggered animations, panel shadows, focus glow, SVG icons, active preset state, empty state with checkmark, loading spinner, `prefers-reduced-motion` support
- **Inline editor diagnostics**: Red/yellow/teal wavy underlines via `@codemirror/lint`, gutter markers, hover tooltips with rule ID and message
- **Auto-fix in playground**: WASM now exposes `Fix` data; per-diagnostic "Fix" buttons and "Fix all" button apply replacements directly in the editor
- **New playground presets**: AGENTS.md, `.claude/agents/reviewer.md`, `plugin.json`; enriched `.claude/settings.json` hooks preset
- **Backend revalidation regression tests**: Added coverage for `did_save` project-trigger revalidation and stale generation guard behavior in `agnix-lsp` backend tests
- **Confidence-tiered autofix engine**: `Fix` metadata now supports confidence, alternative groups, and dependencies; CLI adds `--fix-unsafe` and `--show-fixes`; core exposes confidence-based `FixApplyMode`/`FixApplyOptions`
- **CI crate graph parity test**: New workspace-level test validates that all `Cargo.toml` workspace members are documented in CLAUDE.md, AGENTS.md, README.md, SPEC.md, and CONTRIBUTING.md - prevents architecture-doc drift
- **`resolve_validation_root` file-input tests**: 7 integration tests covering single-file validation mode - validates file-input path behavior, unknown file type handling, project-level rule scoping, and nonexistent file edge case (#450)
- **`ImportsValidator` concurrency and multi-file cycle tests**: 11 new tests covering thread-safety under concurrent validation, multi-file import cycles (3- and 4-file chains), depth boundary conditions at and below `MAX_IMPORT_DEPTH` (complementing existing above-boundary coverage), diamond dependency graphs, and mixed valid/invalid import scenarios (#456)
- **UTF-8 boundary `_checked` Fix constructors**: Added 6 new `Fix` constructor variants (`replace_checked`, `replace_with_confidence_checked`, `insert_checked`, `insert_with_confidence_checked`, `delete_checked`, `delete_with_confidence_checked`) that accept `content: &str` and validate UTF-8 char boundary alignment via `debug_assert!` in debug builds - no-ops in release builds (#463)
- **LSP concurrent revalidation stress tests**: 8 new stress tests covering concurrent document open/close cycles, rapid config changes dropping stale batches, concurrent changes to the same document, config change during active validation, concurrent project and per-file validation, high document count revalidation after a single config change, concurrent hover requests during active validation, and rapid project validation generation guard behavior (#458)
- **`MAX_REGEX_INPUT_SIZE` precise boundary tests**: 27 tests covering the exact 65536-byte limit for all 12 guarded regex functions across `markdown.rs`, `prompt.rs`, and `cross_platform.rs` - each function gets an at-limit (processed) and one-byte-over (rejected) test; also confirms `extract_imports` and `extract_markdown_links` are unrestricted (byte-scan/pulldown-cmark, not regex) (#457)

### Changed
- **API**: Removed `#[non_exhaustive]` from `ValidationResult` struct - all fields are public and the attribute was unnecessarily preventing struct literal construction and exhaustive destructuring outside the crate (#487)
- **`CoreResult` type alias removed** (breaking): `CoreResult<T>` has been removed from the public API. Use `LintResult<T>` (i.e., `Result<T, LintError>`) instead. `LintError` is a public alias for `CoreError`; both remain exported. (#477)
- **`__internal` module feature-gated**: The `__internal` module in `agnix-core` is now behind the `__internal` Cargo feature; it was previously unconditionally public which created semver obligations for internal items (#472)
- **`normalize_line_endings` promoted to stable public API**: Accessible at the crate root (`agnix_core::normalize_line_endings`) without requiring the `__internal` feature (#472)
- **Project-level validation extracted to `rules/project_level.rs`**: Extracted `run_project_level_checks`, `join_paths`, and associated unit tests from `pipeline.rs` into a new `rules/project_level.rs` module; adds 7 new unit tests for AGM-006, XP-004/005/006, and VER-001 behaviors (#474)
- **`build_unchecked()` scoped to test/internal use**: `LintConfigBuilder::build_unchecked()` is now gated behind `#[cfg(any(test, feature = "__internal_unchecked"))]` and marked `#[doc(hidden)]`. External embedders should migrate to `build_lenient()`. The `__internal_unchecked` feature in `agnix-core` is available for integration tests that construct intentionally-invalid configs (#475)
- **Core refactor**: Replaced the `DEFAULTS` const array in `registry.rs` with 8 private category `ValidatorProvider` structs. Public API (`ValidatorRegistry`, `ValidatorRegistryBuilder`, `with_defaults()`) is unchanged; this is an internal reorganization only.
- **`validate_file` / `validate_file_with_registry` return type** (breaking): Both functions now return `LintResult<ValidationOutcome>` instead of `LintResult<Vec<Diagnostic>>`. `ValidationOutcome` is a `#[non_exhaustive]` enum with three variants: `Success(Vec<Diagnostic>)` (validation ran), `IoError(FileError)` (`filesystem` feature only - file could not be read), and `Skipped` (unknown file type, no validation performed). The `Err` path is now reserved exclusively for config-level errors. Use `into_diagnostics()` for a quick migration path that matches the old flat `Vec<Diagnostic>` behavior (#466)
- **Docs**: Updated architecture references in README.md, SPEC.md, CLAUDE.md, and AGENTS.md to explicitly include the `agnix-wasm` workspace crate
- **Core refactor**: Split oversized `crates/agnix-core/src/config.rs` into focused submodules (`builder`, `rule_filter`, `schema`, `tests`) while preserving the stable `config` API
- **LSP refactor**: Split oversized `crates/agnix-lsp/src/backend.rs` into focused submodules (`events`, `helpers`, `revalidation`, `tests`) while preserving `Backend` behavior and public exports
- **`named_validators()` invariant documentation and debug guard**: Expanded `ValidatorProvider::named_validators()` doc comment to document the name/factory invariant - each `Some(name)` must equal `factory().name()` or the disabled-validator mechanism silently misbehaves. Added `debug_assert_eq!` inside `register_named()` to catch mismatches early in debug builds. Added 4 tests covering the debug panic, silent-skip, and slip-through failure modes (#501)
- **Targeted `#[allow(dead_code)]` in parsers and schemas**: Replaced blanket `#![allow(dead_code)]` module attributes in `agnix-core` parsers and schemas modules with per-item allows on the specific fields and variants that require them. Narrows lint suppression scope, making future dead-code regressions visible at the item level. No public API changes (#484)

### Performance
- **ValidatorRegistry instance caching**: Registry now stores pre-constructed `Box<dyn Validator>` instances instead of factories, eliminating per-file validator re-instantiation. `validators_for()` returns `&[Box<dyn Validator>]` (borrowed slice) instead of `Vec<Box<dyn Validator>>`. Added `total_validator_count()` method; `total_factory_count()` is deprecated and will be removed in a future release. The `Validator` trait now requires `Send + Sync + 'static` bounds to allow safe sharing via `Arc<ValidatorRegistry>` (#460)
- **REF-002 link validation**: Hoisted loop-invariant `canonicalize()` call out of per-link loop in `validate_markdown_links()` - eliminates N-1 redundant filesystem syscalls when validating N markdown links
- **ValidatorRegistry memory efficiency**: Replaced `String` with `&'static str` for validator names, eliminating per-validator heap allocations during registry construction. Added `disable_validator_owned()` variants for runtime string disabling with duplicate detection to prevent unnecessary memory leaks
- **Instruction file detection**: Rewrote `is_instruction_file()` to use allocation-free path component iteration and `eq_ignore_ascii_case`, eliminating 2 heap allocations per file during project validation walks
- **Parallel validation fold**: Eliminated PathBuf clone on error path in parallel fold by moving the owned value into the diagnostic
- **LSP lock-free config reads**: Replaced `Arc<RwLock<Arc<LintConfig>>>` with `Arc<ArcSwap<LintConfig>>` in LSP backend, eliminating read lock contention on every `did_change`/`did_open`/`did_save` event (#468)
- **Disabled-validator fast path**: Added `named_validators()` to `ValidatorProvider` trait (default impl wraps `validators()` with `None` names). Providers that override it with `Some(name)` allow `ValidatorRegistryBuilder` to skip the factory call entirely for disabled validators, avoiding the allocation. Built-in validators use the fast path automatically (#461)
- **`LintConfig` cheap cloning**: Introduced `Arc<ConfigData>` inner struct to hold all serializable fields. Cloning a `LintConfig` (e.g., in `validate_project` / `validate_project_with_registry` parallel dispatch) now bumps an `Arc` refcount instead of deep-copying `Vec<String>` fields and nested structs. Mutations use `Arc::make_mut` for copy-on-write semantics, so the allocation only occurs when the `Arc` is actually shared (#467)

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- **`resolve_validation_root` silent fallback removed**: Passing a nonexistent path to `validate_project()` or `validate_project_with_registry()` now returns `Err(CoreError::Validation(ValidationError::RootNotFound { path }))` immediately instead of silently falling back to the current working directory. The CLI exits with code 1 and prints `"Validation root not found: <path>"` to stderr. Added `ValidationError::RootNotFound` variant and extended `CoreError::path()` to cover it (#483)
- **LSP document version tracking**: The LSP backend now tracks document versions reported by the client (`did_open`, `did_change`) and includes them in all `publish_diagnostics` calls. Editors that inspect diagnostic version tags (e.g., for stale-result suppression) now receive accurate version numbers instead of `None`. Version and content updates are atomized under a single lock acquisition so readers never observe a state where content and version are out of sync. Empty `did_change` notifications (no content changes) also correctly advance the tracked version per the LSP spec (#478)
- **Frontmatter leading newline stripped**: `split_frontmatter()` no longer includes the newline that follows the opening `---` delimiter in the extracted frontmatter string. Downstream validators (`AgentValidator`, `AmpValidator`, `KiroSteeringValidator`) have been updated to compute correct 1-based line numbers; diagnostic line numbers for AMP-001, CC-AG-007, and KIRO-001 through KIRO-004 are now accurate (#482)
- **Empty-frontmatter panic guard**: `split_frontmatter()` now uses `str::get()` instead of direct slice indexing when extracting frontmatter content, preventing an index-out-of-bounds panic on files with an opening `---` delimiter but no content (#482)
- **Predictable UUID Generation for Telemetry**: Replaced the custom, insecure random number generator with a cryptographically secure pseudo-random number generator (CSPRNG) using the `uuid` crate. Ensures telemetry installation IDs are unpredictable and unique.
- **`ImportsValidator` poisoned-lock recovery**: `ImportsValidator` now emits a `lint::cache-poison` `Warning` diagnostic (with i18n message and suggestion in en/es/zh-CN) when the shared `ImportCache` `RwLock` is poisoned by a prior validator panic, rather than panicking or silently dropping data. Validation continues with the recovered cache state. Deduplicated with `push_unique_diagnostic` to avoid one diagnostic per import. Includes 4 new tests covering detection, deduplication, continued import validation, and recursive-tree deduplication (#481)
- **`Fix` constructor range assertions**: Added `debug_assert!(start <= end)` to `Fix::replace`, `Fix::replace_with_confidence`, `Fix::delete`, and `Fix::delete_with_confidence` to catch inverted byte ranges in debug builds (#463)
- **CRLF line ending normalization**: `normalize_line_endings()` is now applied at all pipeline entry points (`validate_file_with_type`, `validate_content`, `run_project_level_checks`) and in the fix engine (`apply_fixes_with_fs_options`). Windows files with CRLF endings produce identical diagnostics and byte-accurate auto-fixes as their LF equivalents. Files written by `--fix` use LF endings (#480)
- **`validate_file_with_registry` disabled-validator gap**: `config.rules().disabled_validators` was silently ignored in the `validate_file_with_type` path (used by `validate_file_with_registry` and `validate_project_with_registry`). Validators now respect `disabled_validators` at runtime in all code paths, consistent with `validate_content()` (#469)
- **REF-001**: Corrected metadata to reflect universal applicability across all tools (not claude-code specific), changed source_type to community, and added agentskills.io reference
- **CC-HK-001**: Added `TeammateIdle` and `TaskCompleted` as valid hook event names
- **CC-AG-004**: Added `delegate` as a valid permission mode for Claude Code agents
- **CC-HK-002**: Expanded PROMPT_EVENTS to include all 8 officially supported events (Stop, SubagentStop, PreToolUse, PostToolUse, PostToolUseFailure, PermissionRequest, UserPromptSubmit, TaskCompleted) per Claude Code documentation, fixing false positives for prompt/agent hooks on previously-valid events
- **Playground editor not initializing**: `loading` state was missing from CodeMirror `useEffect` dependency array, so the editor never mounted after WASM loaded
- **Blue flash on playground load**: Changed editor pane background from `--ag-code-bg` to neutral `--ag-surface-raised`
- **Autofix dependency/group edge cases**: Dependency checks now consider only structurally applicable fixes, and grouped alternatives now fall back correctly when an earlier candidate is eliminated
- **MCP-008**: Updated default MCP protocol version from `2025-06-18` to `2025-11-25` to align with the latest specification
- **CC-HK-003**: Downgraded from Error to Info level - matcher field is optional for tool events, not required; omitting it matches all tools (best practice hint, not an error)
- **SARIF artifact URIs**: Now uses git repository root as base path instead of current working directory, ensuring correct IDE file navigation for SARIF output. Falls back to CWD when scan path is not inside a git repository (#488)
- **CI**: Added `defaults.run.shell: bash` and `set -euo pipefail` to all 9 workflow files for consistent shell behavior and early error detection; `GITHUB_OUTPUT` redirects in `release.yml` are now consistently quoted (#465)
- **CI**: Moved `VSCE_PAT` from CLI argument to environment variable in VS Code extension publish step, preventing secret exposure in process list (#464)
- **MCP server error codes**: `validate_file` and `validate_project` tools now return `invalid_params` (JSON-RPC -32602) instead of `internal_error` (-32603) for user-supplied path validation failures, correctly distinguishing client errors from server faults. Renamed internal `make_error` helper to `make_internal_error` for clarity (#462)
- **MCP `tools` input schema**: `ToolsInput` now uses a manual `JsonSchema` impl that emits `anyOf` with the array variant first and `inline_schema = true`, so MCP clients see the array-preferred `anyOf` directly at each property site instead of a `$ref` to `$defs`. Removed the standalone `schemars` 0.8 dependency; tests now use `rmcp::schemars` (v1) directly (#479)
- **Invalid glob pattern diagnostics**: Invalid `[files]` glob patterns in `.agnix.toml` are now surfaced as `Warning` diagnostics (rule `config::glob`) in the validation output instead of writing to stderr. `markdown.rs` panic recovery paths also no longer write to stderr; they return empty results silently with a source comment (#459)

## [0.11.1] - 2026-02-11

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- **CI**: Release workflow now explicitly builds binary crates (`-p agnix-cli -p agnix-lsp -p agnix-mcp`) to prevent cache-related build skips
- **CI**: Release version check now reads from `[workspace.package]` instead of root `[package]` section

## [0.11.0] - 2026-02-11

### Added
- **Builder pattern for LintConfig**: `LintConfig::builder()` with validation on `build()`. All serializable fields are now private with getter/setter methods. `ConfigError` enum for build-time validation failures. Runtime state (`root_dir`, `import_cache`) moved into `RuntimeContext`
- **RUSTSEC advisory tracking** - Documented process for reviewing ignored security advisories with `docs/RUSTSEC-ADVISORIES.md` tracking document, monthly review checklist in `MONTHLY-REVIEW.md`, and pre-release checks in `RELEASING.md` (closes #346)
- **Structured rule metadata in diagnostics** - All diagnostic outputs (JSON, SARIF, MCP, LSP, CLI) now include optional metadata fields: category, rule_severity, and applies_to_tool. Metadata is automatically populated from rules.json at build time
- **Plugin architecture**: `ValidatorProvider` trait enables external validator registration
- **Builder pattern**: `ValidatorRegistry::builder()` for ergonomic registry construction with `with_defaults()`, `with_provider()`, `without_validator()`
- **Validator disabling**: `disabled_validators` config field in `[rules]` section to disable validators by name at runtime
- **Validator naming**: `Validator::name()` method for programmatic identification of validators
- **Validator introspection**: `Validator::metadata()` method returns rule IDs and descriptions for runtime validator inspection
- **Hierarchical error types** - New `CoreError` enum with `File(FileError)`, `Validation(ValidationError)`, `Config(ConfigError)` variants provides structured error information. Helper methods `path()` and `source_diagnostics()` enable better error introspection. `LintError` remains as type alias for backward compatibility
- **Backward-compatibility policy** documenting public vs. internal API surface with three stability tiers (CONTRIBUTING.md)
- **Cross-crate API contract tests** ensuring stable interfaces between agnix-core, agnix-rules, and downstream crates (CLI, LSP, MCP)
- **Feature flags policy** documenting when and how to use feature flags
- **Clickable rule links in IDEs** - LSP diagnostics now include `code_description` so rule codes (e.g. AS-001) link to per-rule website docs
- **Explicit code action kinds** - LSP advertises QUICKFIX capability for more reliable quick-fix surfacing
- **Per-rule examples for all 155 rules** - Each rule now has specific good/bad examples in `rules.json` and on the website, replacing generic category-level stubs
- **LSP project-level validation** - `validate_project_rules()` public API for workspace-wide rules (AGM-006, XP-004/005/006, VER-001)
- **LSP lifecycle integration** - project-level diagnostics on workspace open, file save, config change
- **VS Code `validateWorkspace`** - now triggers `agnix.validateProjectRules` executeCommand
- **Dependabot** config for automated cargo and GitHub Actions dependency updates
- **MSRV** defined as Rust 1.91 (latest stable), tested in CI matrix
- **70+ new tests** covering diagnostics, config versions, LSP backend, MCP errors, parsers, schemas, span_utils, eval edge cases

### Changed
- **Refactoring**: Extracted `file_types.rs` into extensible `file_types/` module directory with `FileTypeDetector` trait, `FileTypeDetectorChain`, named constants, `Display` impl, and `is_validatable()` method (#349)
- **Refactoring**: Split `crates/agnix-core/src/lib.rs` into focused modules: `file_types.rs`, `registry.rs`, `pipeline.rs`
- **Error handling**: Replaced flat `LintError` enum with hierarchical `CoreError` structure, preserving error context through conversion layers. Binary crates (CLI, LSP, MCP) gain automatic `anyhow::Error` conversion via thiserror
- All rule documentation links now point to website (`avifenesh.github.io/agnix`) instead of GitHub `VALIDATION-RULES.md`
- README overhauled to focused landing page with punchy value prop and website links
- **API (BREAKING)**: Made `parsers` module internal and moved `#[doc(hidden)]` re-exports to `__internal` module (closes #350)
- **API (BREAKING)**: Marked `ValidationResult` as `#[non_exhaustive]` - use `ValidationResult::new()` or `..` in patterns
- **API (BREAKING)**: Renamed `ValidationResult.rules_checked` to `validator_factories_registered` for accuracy
- **API**: Added stability tier documentation (Stable/Unstable/Internal) to all public modules
- **API**: Added metadata fields to `ValidationResult`: `validation_time_ms` and `validator_factories_registered`
- **API**: Use saturating cast for validation timing (prevents u128 truncation to u64)

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation
- i18n diagnostic messages now display properly translated text instead of raw key paths when installed via `cargo install` (fixes #341)
- CI locale-sync check prevents locale files from drifting across crates
- CC-AG-009, CC-AG-010, CC-SK-008 false positives for `Skill`, `StatusBarMessageTool`, `TaskOutput` tools and MCP server tools with `mcp__<server>__<tool>` format (fixes #342)
- **Performance**: Replaced Mutex-based path collection with rayon fold/reduce in parallel validation, eliminating lock contention
- **Performance**: Reduced string allocations in `normalize_rel_path`, `detect_file_type`, and project-level checks
- **Code quality**: Merged duplicate `resolve_config_path` functions in CLI
- **Code quality**: Improved regex error messages in hooks validator
- **Code quality**: Added panic-safe `EnvGuard` for telemetry test isolation
- **Code quality**: Added panic logging in markdown parser instead of silent failure
- **CI**: Pinned `huacnlee/zed-extension-action` to SHA, pinned cargo tool versions
- **CI**: Moved `CARGO_REGISTRY_TOKEN` from CLI args to env vars in release workflow

## [0.10.2] - 2026-02-08

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- VS Code extension version was out of sync with release binaries, causing download failures for agnix-lsp

## [0.10.1] - 2026-02-07

### Added

- **Per-client skill validation** - 10 new rules detect when SKILL.md files in client-specific directories use unsupported frontmatter fields: CR-SK-001 (Cursor), CL-SK-001 (Cline), CP-SK-001 (Copilot), CX-SK-001 (Codex), OC-SK-001 (OpenCode), WS-SK-001 (Windsurf), KR-SK-001 (Kiro), AMP-SK-001 (Amp), RC-SK-001 (Roo Code), XP-SK-001 (cross-platform portability)

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- Markdown structure validation now skips headers inside fenced code blocks
- Flaky telemetry env-dependent tests serialized with mutex
- Clippy warnings in span_utils test assertions

## [0.10.0] - 2026-02-07

### Performance

- **Auto-fix span finding** - Replaced 8 dynamic `Regex::new()` calls with byte-level scanning in auto-fix helpers, eliminating regex compilation overhead entirely (closes #325)

### Added

- **Website automation** - `generate-docs-rules.py` now generates `website/src/data/siteData.json` with dynamic stats (rule count, category count, autofix count, tool list); landing page and JSON-LD import generated data instead of hardcoding; `release.yml` `version-docs` job auto-cuts versioned docs on release
- **GEMINI.md categorization** - `categorize_layer()` now recognizes `GEMINI.md` and `GEMINI.local.md` files as `LayerType::GeminiMd` for accurate XP-006 layer categorization
- **Codex CLI support** - 3 new validation rules (CDX-001, CDX-002, CDX-003) for `.codex/config.toml` configuration files
- **Cline support** - 3 new validation rules (CLN-001, CLN-002, CLN-003) for `.clinerules` configuration
- **OpenCode support** - 3 new validation rules (OC-001, OC-002, OC-003) for `opencode.json` configuration
- **GEMINI.md support** - 3 new validation rules (GM-001, GM-002, GM-003) for `GEMINI.md` files
- CC-HK-013: `async` field only valid on command hooks (error)
- CC-HK-014: `once` field only meaningful in skill/agent frontmatter (warning)
- CC-HK-015: `model` field only valid on prompt/agent hooks (warning)
- CC-HK-016: Unknown hook type validation, recognizes `agent` type (error)
- CC-HK-017: Prompt/agent hooks missing `$ARGUMENTS` reference (warning)
- CC-HK-018: Matcher on `UserPromptSubmit`/`Stop` events silently ignored (info)
- CC-AG-008: Validate `memory` scope is `user`, `project`, or `local`
- CC-AG-009: Validate tool names in agent `tools` list
- CC-AG-010: Validate tool names in agent `disallowedTools` list
- CC-AG-011: Validate `hooks` object schema in agent frontmatter
- CC-AG-012: Warn on `permissionMode: bypassPermissions` usage
- CC-AG-013: Validate skill name format in agent `skills` array
- MCP-009: Validate `command` is present for stdio MCP servers (HIGH)
- MCP-010: Validate `url` is present for http/sse MCP servers (HIGH)
- MCP-011: Validate MCP server `type` is one of stdio, http, sse (HIGH)
- MCP-012: Warn when SSE transport is used (deprecated in favor of Streamable HTTP) with auto-fix (MEDIUM)
- CC-SK-010: Validate hooks in skill frontmatter follow settings.json schema
- CC-SK-011: Detect unreachable skills (user-invocable=false + disable-model-invocation=true)
- CC-SK-012: Warn when argument-hint is set but body never references $ARGUMENTS
- CC-SK-013: Warn when context=fork is used with reference-only content (no imperative verbs)
- CC-SK-014: Validate disable-model-invocation is boolean, not string "true"
- CC-SK-015: Validate user-invocable is boolean, not string "true"/"false"
- CC-PL-007: Validate component paths are relative (no absolute paths or `..` traversal) with safe auto-fix (HIGH)
- CC-PL-008: Detect component paths pointing inside `.claude-plugin/` directory (HIGH)
- CC-PL-009: Validate `author.name` is non-empty when author object present (MEDIUM)
- CC-PL-010: Validate `homepage` is a valid http/https URL when present (MEDIUM)
- COP-005: Validate `excludeAgent` field contains valid agent identifiers
- COP-006: Warn when global Copilot instruction file exceeds ~4000 characters
- CUR-007: Warn when `alwaysApply: true` is set alongside `globs` (redundant) with safe auto-fix
- CUR-008: Detect `alwaysApply` as quoted string instead of boolean (HIGH)
- CUR-009: Warn when agent-requested rule has no description
- CC-MEM-011: Validate `.claude/rules` frontmatter `description` field
- CC-MEM-012: Validate `.claude/rules` frontmatter `globs` field format
- Fix metadata (`autofix`, `fix_safety`) for all rules in rules.json
- Fix metadata schema validation parity test
- Autofix count parity test (rules.json vs VALIDATION-RULES.md)
- Context-aware completions documented in all editor READMEs
- `--fix-safe` flag documented in README.md usage section
- `[files]` configuration section for custom file inclusion/exclusion patterns
  - `include_as_memory` glob patterns validate files as CLAUDE.md-like instruction files
  - `include_as_generic` glob patterns validate files as generic markdown
  - `exclude` glob patterns skip files from validation entirely
  - Priority: exclude > include_as_memory > include_as_generic > built-in detection

### Changed

- **Actionable diagnostic suggestions** - All parse error diagnostics now include actionable suggestions (AS-016, CC-HK-012, MCP-007, CC-AG-007, CC-PL-006, CDX-000, file-level errors); improved 4 generic suggestions with concrete guidance (MCP-003 lists valid JSON Schema types, MCP-006 warns about self-reported annotations, AGM-001/GM-001 specify common markdown issues)
- **Website landing page** - Updated stats (145 rules, 2400+ tests, 10+ tools), added Cline/OpenCode/Gemini CLI/Roo Code/Kiro CLI to tools grid, visual redesign with Outfit font, syntax-highlighted terminal, scroll reveal animations, and open-ended "And many more" tool card
- Auto-fix implementations added for 8 rules: CC-SK-011 (unsafe), CC-HK-013 (safe), CC-HK-015 (safe), CC-HK-018 (safe), CUR-008 (safe), COP-005 (unsafe), CC-AG-008 (unsafe), MCP-011 (unsafe)
- Auto-fix pack 2: 8 additional rules with unsafe auto-fixes: CC-SK-005, CC-AG-012, CUR-002, COP-002, CDX-001, CDX-002, OC-001, CC-HK-016
- Auto-fix table in VALIDATION-RULES.md expanded from 7 to 48 rules with safety classification
- Auto-fixable count updated to 48 rules (33%)
- Generated website rule pages now include Auto-Fix metadata
- Website rules index table includes Auto-Fix column
- `generate-docs-rules.py` renders fix metadata with strict validation
- Collapsed nested `if` patterns using Rust let-chains (stable since 1.87), removing stale `#[allow(clippy::collapsible_if)]` annotations
- Moved `#[allow(dead_code)]` from module-level to method-level in telemetry stub for precision

## [0.9.3] - 2026-02-06

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- VS Code extension now probes PATH binaries with `--version` and prefers up-to-date downloaded binary over outdated system installations
- Version check handles pre-0.9.2 agnix-lsp binaries without `--version` support
- Reordered `findLspBinary()` to prefer the downloaded binary when its version marker matches, skipping the `--version` probe on subsequent restarts

## [0.9.2] - 2026-02-06

### Added

- `agnix-lsp --version`/`-V` flag for debugging

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- VS Code and JetBrains plugins now auto-update LSP binary when plugin version changes
- Plugin writes `.agnix-lsp-version` marker file to detect version mismatches
- GitHub release URLs use versioned paths instead of `/latest/` for reliable downloads

## [0.9.1] - 2026-02-06

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- CC-MEM-006: Detect positive alternatives after negatives ("NEVER X - always Y" no longer false positive)
- PE-004: Skip ambiguous terms inside parentheses (descriptive text no longer flagged)
- CC-AG-007: Humanize YAML parse errors ("expected a YAML list" instead of "expected a sequence")
- MCP-002: Suggest `parameters` -> `inputSchema` when field exists under wrong name
- VS Code marketplace image now bundled in extension package
- Exclude DEVELOPER.md and 11 other developer-focused files from validation

### Added

- JetBrains plugin auto-publish in release workflow
- Zed extension auto-publish via zed-extension-action
- All editor extension versions now auto-synced from Cargo.toml on release

## [0.9.0] - 2026-02-06

### Changed

- Validated against 1,200+ real-world repositories with 71 rules triggered
- Exclude non-agent markdown files (README.md, docs/, wiki/) from validation
- Restrict REF-002 broken link detection to agent config files only
- Skip HTML5 void elements and markdown-safe elements in XML balance checking
- Resolve @imports relative to project root when file-relative fails
- Apply prompt quality rules (CC-MEM-005/006, PE-\*) to Cursor rule files
- Detect .cursorrules.md as Cursor rules variant
- Flag `|| true` and `2>/dev/null` as error suppression in hooks (CC-HK-009)
- Broaden persona detection in CC-MEM-005 ("You're a senior...")
- Add PCRE assertions to AS-014 regex escape detection
- Fix %% formatting in diagnostic messages across all locales
- Reduce false positive rate from ~30% to <3% across XML, REF, and XP rules
- Skip type parameters and path template placeholders in XML validation
- Filter email domains, Java annotations, and social handles from @import detection

### Added

- `docs/RELEASING.md` - Release process guide with install target verification
- `docs/REAL-WORLD-TESTING.md` - Real-world validation and manual inspection guide
- `scripts/real-world-validate.py` - Batch validation harness
- `tests/real-world/repos.yaml` - Curated manifest of 1,236 repos
- Regression test fixtures for HTML5 void elements, type parameters, and absolute paths

## [0.8.1] - 2026-02-06

### Added

- Authoring metadata and completion system (`authoring` module) with context-aware suggestions and hover docs for all config file types
- LSP completion provider with intelligent key/value/snippet suggestions
- Auto-fix support across validators: skills (AS-005, AS-006, CC-SK-001, CC-SK-003, CC-SK-005), agents (CC-AG-003, CC-AG-004), hooks (CC-HK-011), plugins (CC-PL-005), MCP (MCP-001)
- Safety tagging for all auto-fixes (safe vs unsafe)

### Changed

- LSP hover provider simplified by delegating to `agnix_core::authoring` module
- Agent and skill validators now use `split_frontmatter()` directly for better error location and fix generation

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- CC-AG-007 parse error diagnostics now report the actual error line/column instead of always line 1

## [0.8.0] - 2026-02-06

### Added

- Real-world validation harness (`scripts/real-world-validate.py`) with 121 curated repos (`tests/real-world/repos.yaml`) (#184)
- XP-001: detect `@import` syntax in AGENTS.md files (Claude Code specific)
- XP-003: detect OS-specific absolute paths (`/Users/`, `/home/`, `~/Library/`, `~/.config/`)
- CC-MEM-005: detect role-play preambles and generic programming principles

### Changed

- Exclude non-agent markdown files from validation (README.md, CONTRIBUTING.md, docs/, wiki/, etc.) to reduce false positives by 57%
- Agent directory files (`agents/*.md`) take precedence over filename exclusions

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- Operator precedence bug in `@import` email filtering that incorrectly matched email addresses
- Zed editor extension with automatic LSP binary download and MDC file type support (#198)
- Documentation website pipeline (#195)
  - Added Docusaurus website under `website/` with versioned docs and local search
  - Added rule-doc generation from `knowledge-base/rules.json` via `scripts/generate-docs-rules.py`
  - Added docs parity test (`crates/agnix-cli/tests/docs_website_parity.rs`) and CI workflow (`.github/workflows/docs-site.yml`)
- CI: code coverage reporting with cargo-llvm-cov and Codecov integration (#238)
- JetBrains plugin: archive extraction tests for AgnixBinaryDownloader (#255)
  - 19 tests covering TAR.GZ/ZIP extraction, binary selection, path traversal protection
  - Refactored extraction methods to companion object for testability
  - Switched path verification to `java.nio.file.Path` API for robustness
- Internationalization (i18n) support with rust-i18n (#207)
  - Support for multiple languages: English (en), Spanish (es), Chinese Simplified (zh-CN)
  - CLI flag `--locale` to set output language
  - CLI flag `--list-locales` to display available locales
  - Environment variable `AGNIX_LOCALE` for system-wide locale setting
  - Config field `locale` in `.agnix.toml` for project-specific locale
  - Automatic locale detection from system settings (LANG/LC_ALL)
  - LSP server locale initialization for editor integration
  - JSON and SARIF output always in English for CI/CD consistency
  - Translation guide in docs/TRANSLATING.md for contributors
  - Comprehensive test suite for locale detection and fallback behavior
  - IDE locale setting: VS Code (`agnix.locale`), Neovim plugin, and LSP config bridge
    - Supports explicit null to revert to auto-detection

### Changed

- Documentation and website navigation now include direct install links for VS Code and JetBrains extensions, plus a prominent website link in the README.
- Core: introduce `static_regex!` macro for validated regex initialization (#246)
  - Replaces bare `.unwrap()` on `Regex::new()` with descriptive `.expect()` messages
  - Migrates 36 `OnceLock<Regex>` patterns across 7 files to use the macro
  - Converts `hooks.rs` from `once_cell::sync::Lazy` to `std::sync::OnceLock`
  - Removes `once_cell` direct dependency from agnix-core
  - Adds per-module `test_regex_patterns_compile` tests for all static patterns

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- CLI: harden telemetry queue timestamp parsing against malformed data (#231)
  - Replace panic-prone byte-index slicing with safe `str::get()` calls
  - Add ASCII guard, separator validation, and range checks (year, month-aware day bounds, hour, minute, second)
  - Use `checked_sub` for day arithmetic to prevent u32 underflow
- Config validation: accept VER-\* prefix in disabled_rules (#233)
- VS Code extension: harden `downloadFile()` cleanup for stream and HTTP failure paths (#240)
  - Closes file/request handles on failure
  - Removes temporary download artifacts on failed downloads
  - Adds regression tests for non-200, stream-error, and success branches
- CLI: gate telemetry module wiring behind `telemetry` feature while preserving command UX via a non-feature stub (#245)
  - `telemetry` module compiles only when feature-enabled
  - Non-feature builds route telemetry calls through `telemetry_stub` no-op facade
  - Added stub-path unit tests and validated both feature and non-feature builds
- LSP backend now uses shared `Arc<String>` document cache entries to avoid full-text cloning on `did_change`, `did_save`, `codeAction`, and `hover` paths (#244)
- LSP now revalidates open documents with bounded concurrency on config changes and drops stale diagnostics from outdated config/content snapshots (#243)

### Security

- ReDoS protection via regex input size limits (MAX_REGEX_INPUT_SIZE = 64KB)
  - Markdown XML tag extraction skips oversized content
  - Cross-platform and prompt engineering validators protected
- File count limits to prevent DoS attacks
  - Default limit of 10,000 files (configurable via max_files_to_validate)
  - CLI flag --max-files to override or disable (--max-files 0)
- Fuzz testing infrastructure with cargo-fuzz
  - Three fuzz targets: fuzz_frontmatter, fuzz_markdown, fuzz_json
  - CI runs 5-minute fuzzing on PRs, 30-minute weekly fuzzing
  - UTF-8 boundary validation for markdown parsing
- Enhanced symlink handling documentation and tests
  - Comprehensive tests for Unix and Windows symlink behavior
  - MAX_SYMLINK_DEPTH = 40 to prevent circular symlink loops
- Security integration test suite (crates/agnix-core/tests/security_integration.rs)
  - Symlink rejection, file size limits, path traversal, file count limits
  - ReDoS protection validation, concurrent validation safety
- Hardened dependency management
  - cargo-audit integration (pinned to v0.21.0) in CI
  - cargo-deny policy with multiple-versions = deny
  - audit.toml and deny.toml configuration files
- Security documentation
  - SECURITY.md with reporting policy and security configuration
  - knowledge-base/SECURITY-MODEL.md with threat model and implementation details
  - Audit history tracking and incident response procedures
- LSP workspace boundary check hardened (#232)
  - Added normalize_path() fallback when canonicalize() fails
  - Prevents path traversal via .. components in non-canonical paths

### Added

- Neovim plugin at `editors/neovim/` with full LSP integration (#187)
  - Automatic LSP attachment to agnix-relevant files
  - Commands: `:AgnixStart`, `:AgnixStop`, `:AgnixRestart`, `:AgnixInfo`, `:AgnixValidateFile`, `:AgnixShowRules`, `:AgnixFixAll`, `:AgnixFixSafe`, `:AgnixIgnoreRule`, `:AgnixShowRuleDoc`
  - Optional Telescope integration for rule browsing
  - `:checkhealth agnix` support
  - Installation via lazy.nvim, packer.nvim, vim-plug, or manual
- Research tracking document (`knowledge-base/RESEARCH-TRACKING.md`) with AI tool inventory and monitoring process (#191)
- Monthly review checklist (`knowledge-base/MONTHLY-REVIEW.md`) with February 2026 review completed (#191)
- Rule contribution and tool support request issue templates (#191)
- Expanded CONTRIBUTING.md with rule authoring guide, evidence requirements, and tier system (#191)
- JetBrains IDE plugin with LSP integration (#196)
  - Supports IntelliJ IDEA, WebStorm, PyCharm, and all JetBrains IDEs (2023.3+)
  - Real-time validation, quick fixes, hover documentation
  - Auto-download of agnix-lsp binary from GitHub releases
  - Settings UI with LSP path configuration, auto-download toggle, trace level
  - Context menu actions: Validate File, Restart Server, Settings
  - Uses LSP4IJ for standard LSP client support
- `agnix schema` command for JSON Schema generation (#206)
  - Outputs JSON Schema for `.agnix.toml` to stdout or file
  - Generated from Rust types using schemars
- Config validation with helpful warnings (#206)
  - Validates `disabled_rules` against known rule ID patterns
  - Validates `tools` array contains recognized tool names
  - Warns on deprecated fields (`mcp_protocol_version`)
- VS Code schema association for `.agnix.toml` autocomplete (#206)
- Opt-in telemetry module with privacy-first design (#209)
  - Disabled by default, requires explicit `agnix telemetry enable`
  - Tracks aggregate metrics: rule trigger counts, error/warning counts, duration
  - Never collects: file paths, contents, user identity
  - Respects DO_NOT_TRACK, CI, GITHUB_ACTIONS environment variables
  - Feature-gated HTTP client for minimal binary size impact
  - Local event queue for offline storage with automatic retry
- `agnix telemetry` subcommand with status/enable/disable commands
- Comprehensive telemetry documentation in SECURITY.md
- Rule ID validation at collection point (defense-in-depth)
- VS Code extension settings UI for configuring all validation options (#225)
  - Settings page accessible via "Open Settings (UI)" command
  - Live preview of all rules with descriptions
  - Changes apply immediately without server restart
  - Built with Svelte for reactive UI

### Changed

- Refactored SkillValidator internal structure for better maintainability (#211)
  - Extracted monolithic 660-line validate() method into ValidationContext struct
  - Grouped validation logic into 11 focused methods by concern
  - Reduced main validate() from ~660 lines to ~78 lines
  - All 128 tests pass without modification (zero behavior changes)
- Refactored HooksValidator into standalone validation functions (#212)
  - Extracted 12 validation rules (CC-HK-001 through CC-HK-012) into standalone functions
  - Reduced main validate() method from ~480 to ~210 lines
  - Organized validation into clear phases with documentation
  - Improved maintainability and testability without changing validation behavior
- Split Hook and Skill validator modules into focused files (#242)
  - Replaced monolithic `rules/hooks.rs` and `rules/skill.rs` with `rules/hooks/{mod,helpers,tests}.rs` and `rules/skill/{mod,helpers,tests}.rs`
  - No validation behavior changes; refactor is layout-only for maintainability

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- CLI `--fix` now exits with status `0` when all diagnostics are resolved by auto-fixes (#230)
  - Exit status now reflects post-fix diagnostics for non-dry-run fix modes
  - Added integration regression test for `--fix` success after full auto-fix
- Imports validation now recovers from poisoned shared `ImportCache` locks during project validation (#239)
- Import traversal now revisits files discovered at shallower depth and avoids duplicate REF-001 diagnostics (#239)

### Performance

- Benchmark infrastructure with iai-callgrind for deterministic CI testing (#202)
  - Instruction count benchmarks immune to system load variance
  - Helper script (./scripts/bench.sh) for iai/criterion/bloat workflows
  - Scale testing with 100 and 1000 file projects
  - Memory usage tracking with tracking-allocator
  - CI job blocks merge on performance regressions
  - Cross-platform support (Linux/macOS with Valgrind, Windows uses Criterion only)

## [0.7.2] - 2026-02-05

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- npm package wrapper script now preserved during binary installation
  - Fixes "command not found" error when running `agnix` from npm install
  - Postinstall script backs up and restores wrapper script

## [0.7.1] - 2026-02-05

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- VS Code extension LSP installation - now downloads LSP-specific archives (`agnix-lsp-*.tar.gz`)
  - Fixes "chmod: No such file or directory" error on macOS ARM64 and Linux ARM64
  - Added binary existence check before chmod for better error messages
- CC-MEM-006 rule now correctly recognizes positive alternatives before negatives
  - Pattern "DO X, don't do Y" now accepted (previously incorrectly flagged)
  - Example: "Fetch web resources fresh, don't rely on cached data" ✓

### Changed

- Release workflow now builds separate LSP archives for VS Code auto-download

## [0.7.0] - 2026-02-05

### Changed

- Refactored LintConfig internal structure for better maintainability (#214)
  - Introduced RuntimeContext struct to group non-serialized state
  - Introduced RuleFilter trait to encapsulate rule filtering logic
  - Public API remains fully backward compatible

### Added

- FileSystem trait for abstracting file system operations (#213)
  - Enables unit testing validators with MockFileSystem instead of requiring real temp files
  - RealFileSystem delegates to std::fs and file_utils for production use
  - MockFileSystem provides HashMap-based in-memory storage with RwLock for thread safety
  - Support for symlink handling and circular symlink detection
  - Integrated into LintConfig via fs() accessor for dependency injection
- Comprehensive test suite for validation rule coverage (#221)
  - Added exhaustive tests for all valid values in enums and constants
  - Improved test coverage for edge cases and error conditions
  - Fixed test logic to properly reflect tool event requirements

### Performance

- Shared import cache at project validation level reduces redundant parsing (#216)

## [0.3.0] - 2026-02-05

### Added

- Comprehensive config file tests (30+ new tests)
- Performance benchmarks for validation pipeline
- Support for partial config files (only specify fields you need)

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- Config now allows partial files - users can specify only `disabled_rules` without all other fields
- Windows path false positives - regex patterns (`\n`, `\s`, `\d`) no longer flagged as Windows paths
- Comma-separated tool parsing - both `Read, Grep` and `Read Write` formats now work
- Git ref depth check - `refs/remotes/origin/HEAD` no longer flagged as deep file paths
- Template placeholder links - `{url}`, `{repoUrl}` placeholders skipped in link validation
- Wiki-style links - single-word links like `[[brackets]]` no longer flagged
- CHANGELOG.md excluded from validation (not an agent config file)
- @import/reference false positives - requires file extension for paths with `/`

### Changed

- README updated for v0.3.0 with accurate config examples and benchmark numbers
- Installation now uses `cargo install agnix-cli` from crates.io

## [0.2.0] - 2026-02-05

### Added

- crates.io publishing support (#20)
  - New `agnix-rules` crate for independent rule updates without CLI republish
  - LICENSE-MIT and LICENSE-APACHE files for dual licensing
  - Crate-level READMEs for crates.io pages
  - Automatic crates.io publish on release tags via CI workflow
  - Parity test ensures rules.json stays in sync between knowledge-base and crate
  - Input validation in build.rs for secure code generation
- Language Server Protocol (LSP) implementation for real-time editor validation (#18)
  - New `agnix-lsp` crate with tower-lsp backend
  - Real-time diagnostics on document changes (textDocument/didChange)
  - Real-time diagnostics on file open and save events
  - Quick-fix code actions from Fix objects
  - Hover documentation for frontmatter fields
  - Document content caching for performance
  - Supports all 429 agnix validation rules with severity mapping

  - Workspace boundary validation for security (prevents path traversal)
  - Config caching optimization for performance
  - Editor support for VS Code, Neovim, Helix, and other LSP-compatible editors
  - Comprehensive test coverage with 36 unit and integration tests
  - Installation: `cargo install --path crates/agnix-lsp`
  - LSP now loads `.agnix.toml` from workspace root (#174)

- Multi-tool support via `tools` array in config (#175)
  - Specify `tools = ["claude-code", "cursor"]` to enable only relevant rules
  - Tool-specific rules (CC-_, COP-_, CUR-\*) filtered based on tools list
  - Generic rules (AS-_, XP-_, AGM-_, MCP-_, PE-\*) always apply
  - Case-insensitive tool name matching
  - Takes precedence over legacy `target` field for flexibility
- VS Code extension with full LSP integration (#22)
  - Real-time diagnostics for all 429 validation rules

  - Status bar indicator showing agnix validation status
  - Syntax highlighting for SKILL.md YAML frontmatter
  - Commands: 'Restart Language Server' and 'Show Output Channel'
  - Configuration: agnix.lspPath, agnix.enable, agnix.trace.server
  - Safe LSP binary detection (prevents command injection)
  - Documentation in editors/vscode/README.md

- Spec Drift Sentinel workflow for automated upstream specification monitoring (#107)
  - Weekly checks for S-tier sources (Agent Skills, MCP, Claude Code, Codex CLI, OpenCode)
  - Monthly checks for A-tier sources (Cursor, GitHub Copilot, Cline)
  - SHA256 content hashing with whitespace normalization for drift detection
  - Baseline storage in `.github/spec-baselines.json`
  - Auto-creates GitHub issues when drift detected with actionable review steps
  - Manual workflow dispatch for on-demand checks and baseline updates
  - Security hardened: HTTPS-only URL validation, SHA-pinned actions, minimal permissions
- Version-aware validation with configurable tool and spec versions
  - New VER-001 rule: Warns when no tool/spec versions are pinned in .agnix.toml
  - Added [tool_versions] section for pinning tool versions (claude_code, codex, cursor, copilot)
  - Added [spec_revisions] section for pinning spec versions (mcp_protocol, agent_skills_spec, agents_md_spec)
  - CC-HK-010 and MCP-008 now add assumption notes when versions are not pinned
  - Diagnostics include assumption field explaining version-dependent behavior
  - Documentation in README.md and VALIDATION-RULES.md
- Cross-layer contradiction detection with 3 new validation rules (XP-004 to XP-006)
  - XP-004: Conflicting build/test commands detection (npm vs pnpm vs yarn vs bun)
  - XP-005: Conflicting tool constraints detection (allow vs disallow across files)
  - XP-006: Multiple instruction layers without documented precedence warning
  - Detects contradictions across CLAUDE.md, AGENTS.md, .cursor/rules, and Copilot files
  - HashMap-based O(n\*m) algorithms for efficient conflict detection
  - Word boundary matching to prevent false positives
  - Backup file exclusion (.bak, .old, .tmp, .swp, ~)
- Evidence metadata schema for all 100 validation rules
  - Added `evidence` field to each rule in `knowledge-base/rules.json` with:
    - `source_type`: Classification (spec, vendor_docs, vendor_code, paper, community)
    - `source_urls`: Links to authoritative documentation or specifications
    - `verified_on`: ISO 8601 date of last verification
    - `applies_to`: Tool/version/spec applicability constraints
    - `normative_level`: RFC 2119 level (MUST, SHOULD, BEST_PRACTICE)
    - `tests`: Coverage tracking (unit, fixtures, e2e)
  - Build-time SARIF rule generation from rules.json (replaces hardcoded registry)
  - CI validation tests for evidence metadata completeness and validity
  - Documentation in VALIDATION-RULES.md with schema reference and examples
- Cursor Project Rules support with 6 new validation rules (CUR-001 to CUR-006)
  - CUR-001: Empty .mdc rule file detection
  - CUR-002: Missing frontmatter warning
  - CUR-003: Invalid YAML frontmatter validation
  - CUR-004: Invalid glob pattern in globs field
  - CUR-005: Unknown frontmatter keys warning
  - CUR-006: Legacy .cursorrules migration warning
  - New file type detection for `.cursor/rules/*.mdc` and `.cursorrules`
  - Comprehensive test coverage with 8 fixtures

### Performance

- LSP server now caches ValidatorRegistry in Backend struct (#171)
  - Registry wrapped in Arc and shared across spawn_blocking validation tasks
  - Eliminates redundant HashMap allocations and validator factory lookups per validation
- AS-015 directory size validation now short-circuits when limit exceeded, improving performance on large skill directories (#84)
- Stream file walk to reduce memory usage on large repositories (#172)
  - Replaced collect-then-validate pattern with streaming par_bridge()
  - Eliminated intermediate Vec<PathBuf> storage (O(n) to O(1) memory for file paths)
  - Use AtomicUsize and Arc<Mutex<Vec>> for concurrent metadata collection
  - Small synchronization overhead traded for significant memory reduction on large repos

### Tests

- Added validation pipeline tests for AGENTS.md path collection and files_checked counter (#83)

### Changed

- Tool mappings derived from rules.json at compile time (#176)
  - VALID_TOOLS and TOOL_RULE_PREFIXES now extracted from rules.json evidence metadata
  - New helper functions in agnix-rules: valid_tools(), get_tool_for_prefix(), get_prefixes_for_tool()
  - Config tools array validation uses derived mappings instead of hardcoded list
  - Backward compatibility maintained with "copilot" alias for "github-copilot"
  - Zero runtime cost - all mappings resolved at compile time
- Narrowed agnix-core public API surface (#85)
  - Made `parsers`, `rules`, `schemas`, and `file_utils` modules private
  - Re-exported `Validator` trait for custom validator implementations
  - No breaking changes for agnix-cli or external consumers using documented API

### Removed

- Removed unused config flags `tool_names` and `required_fields` from `.agnix.toml`
  - These flags were never referenced in the codebase
  - Backward compatibility maintained - old configs with these fields still parse correctly

### Fixed
- **Repo references**: Updated remaining hardcoded `avifenesh/agnix` references to `agent-sh/agnix` across all editors (Zed, Neovim), website, metadata files, and documentation

- Mutex locks in streaming validation now use unwrap() for consistent fail-fast on poisoning (#172)
- CLAUDE/AGENTS parity test now resilient to different directory structures (worktrees, symlinks)
  - Replaced brittle `.ancestors().nth(2)` with dynamic workspace root detection
  - New `workspace_root()` helper searches for `[workspace]` in ancestor Cargo.toml files
- JSON output `files_checked` now correctly reports total validated files, not just files with diagnostics
- CLI `--target` flag now validates values instead of silently falling back to "generic"
  - Invalid values rejected with helpful error message showing valid options
  - Prevents configuration typos from going unnoticed
- GitHub Action: Windows binary extension handling (.exe)
- GitHub Action: Missing verbose flag in SARIF output re-run
- GitHub Action: Document jq dependency and fail-on-error input in README
- Config parse errors now display a warning instead of silently falling back to defaults
  - Invalid `.agnix.toml` files show clear error message with parse location
  - Validation continues with default config after displaying warning
  - Warning goes to stderr, preserving JSON/SARIF output validity
- Pinned `cargo-machete` to version `0.9.1` in CI workflow to prevent nondeterministic build failures
- Exclude patterns now prune directories during traversal to reduce IO on large repos
- CLI init command output replaced checkmark emoji with plain text prefix
- Reject `--fix`, `--dry-run`, and `--fix-safe` when using JSON or SARIF output formats
- Exclude glob patterns now match correctly when validate_project() is called with absolute paths (#67)
  - Patterns like `target/**` previously failed to match when walker yielded absolute paths
  - Added path normalization by stripping base path prefix before glob matching
- PE-001 through PE-004 rules now properly dispatch on CLAUDE.md and AGENTS.md files (PromptValidator was implemented but not registered in ValidatorRegistry)
- `is_mcp_revision_pinned()` now correctly returns false when neither `spec_revisions.mcp_protocol` nor `mcp_protocol_version` are explicitly set
  - Previously always returned true due to `serde(default)` on `mcp_protocol_version`
  - This allows MCP-008 assumption notes to appear when no version is configured

### Security

- GitHub Action: Validate version input format to prevent path traversal attacks
- GitHub Action: Sanitize diagnostic messages in workflow commands to prevent injection
- GitHub Action: Use authenticated GitHub API requests when token available (avoids rate limits)
- Blocked @import paths that resolve outside the project root to prevent traversal
- Hardened file reading with symlink rejection and size limits:
  - Added `FileSymlink` error to reject symlinks (prevents path traversal)
  - Added `FileTooBig` error for files exceeding 1 MiB (prevents DoS)
  - New `file_utils` module with `safe_read_file()` using `symlink_metadata()`
  - Applied to validation, imports, fixes, and config loading
  - Cross-platform tests for Unix and Windows symlink handling
- Hardened GitHub Actions workflows with security best practices:
  - Added explicit permissions blocks to all workflows (principle of least privilege)
  - SHA-pinned all third-party actions to prevent supply chain attacks
  - Restricted cache saves to main branch only (prevents cache poisoning from PRs)
  - Documented SHA pin reference in .github/workflows/README.md for maintainability

### Added

- Evaluation harness with `agnix eval` command for measuring rule efficacy
  - Load test cases from YAML manifests with expected rule IDs
  - Calculate precision, recall, and F1 scores per rule and overall
  - Output formats: markdown (default), JSON, CSV
  - Filter by rule prefix (`--filter`)
  - Verbose mode for per-case details (`--verbose`)
  - 39 test cases covering AS-_, CC-SK-_, MCP-_, AGM-_, XP-_, XML-_, REF-\* rules
  - Path traversal protection (relative paths only)
  - Documentation in knowledge-base/EVALUATION.md
- MCP-008 rule for protocol version validation with configurable `mcp_protocol_version` option
- 5 new parse error rules with normalized IDs (AS-016, CC-HK-012, CC-AG-007, CC-PL-006, MCP-007)
- Auto-fix support for CC-MEM-005 and CC-MEM-007 memory rules
  - CC-MEM-005: Delete lines containing generic instructions
  - CC-MEM-007: Replace weak constraint language with stronger alternatives
  - CRLF line ending support for correct byte offsets on Windows
- Auto-fix implementations for five additional rules:
  - AS-004: Convert invalid skill names to kebab-case (case-only fixes marked safe)
  - AS-010: Prepend "Use when user wants to " to descriptions missing trigger phrase
  - XML-001: Automatically insert closing XML tags for unclosed elements
  - CC-HK-001: Replace invalid hook event names with closest valid match
  - CC-SK-007: Replace unrestricted Bash access with scoped alternatives (e.g., `Bash(git:*)`)
- Reusable GitHub Action for CI/CD integration:
  - Composite action using pre-built release binaries
  - Inputs for path, strict, target, config, format, verbose, version
  - Outputs for result, errors, warnings, sarif-file
  - GitHub annotations from validation diagnostics
  - Cross-platform support (Linux, macOS, Windows)
  - Test workflow for action validation
- Release workflow for automated binary distribution on version tags:
  - Builds for 5 targets (linux-gnu, linux-musl, macos-x86, macos-arm, windows)
  - Creates archives with SHA256 checksums
  - Extracts release notes from CHANGELOG.md
  - Uploads artifacts to GitHub Releases
- 52 CLI integration tests for comprehensive coverage of all output formats and flags:
  - 12 rule family coverage tests (AS, CC-SK, CC-HK, CC-AG, MCP, XML, CC-PL, COP, AGM, CC-MEM, REF, XP)
  - 5 SARIF output validation tests (schema, tool info, rules, locations, help URIs)
  - 6 text output formatting tests (location, levels, summary, verbose mode)
  - 5 fix/dry-run flag tests (--fix, --fix-safe, --dry-run)
  - 5 flag combination tests (--strict, --verbose, --target, --validate)

- Support for instruction filename variants:
  - CLAUDE.local.md - Claude Code local instructions (not synced to cloud)
  - AGENTS.local.md - Codex CLI/OpenCode local instructions
  - AGENTS.override.md - Codex CLI override file for workspace-specific rules
  - All variants are validated with the same rules as their base files
- Rule parity CI check to ensure documented rules stay in sync with implementation:
  - Added `knowledge-base/rules.json` as machine-readable source of truth for all 84 rules
  - Added `crates/agnix-cli/tests/rule_parity.rs` integration test suite
  - CI fails if rules drift between documentation, SARIF registry, and implementation
  - CLAUDE.md/AGENTS.md updated to document rules.json workflow
- GitHub Copilot instruction files validation with 4 rules (COP-001 to COP-004)
  - COP-001: Empty/missing global copilot-instructions.md
  - COP-002: Invalid YAML frontmatter in scoped instruction files
  - COP-003: Invalid applyTo glob pattern
  - COP-004: Unknown frontmatter keys
  - Supports .github/copilot-instructions.md (global instructions)
  - Supports .github/instructions/\*.instructions.md (path-scoped instructions)
  - Config-based copilot category toggle (rules.copilot)
- ValidatorRegistry API for custom validator registration in agnix-core
- AGENTS.md validation rules (AGM-001 to AGM-006)
  - AGM-001: Valid markdown structure
  - AGM-002: Missing section headers
  - AGM-003: Character limit (12000 for Windsurf)
  - AGM-004: Missing project context
  - AGM-005: Unguarded platform features
  - AGM-006: Nested AGENTS.md hierarchy
- AGENTS.md validator now runs via the default registry, with project-level AGM-006 detection
- Explicit HTML anchors in VALIDATION-RULES.md for SARIF help_uri links (#88)
  - Added 80 anchors (one per rule) to fix GitHub anchor mismatch
  - Added tests to validate help_uri format and anchor correctness
- Prompt Engineering validation with 4 rules (PE-001 to PE-004)
  - PE-001: Detects critical content in middle of document (lost in the middle effect)
  - PE-002: Warns when chain-of-thought markers used on simple tasks
  - PE-003: Detects weak imperative language (should, try, consider) in critical sections
  - PE-004: Flags ambiguous instructions (e.g., "be helpful", "as needed")
- PromptValidator implementation in agnix-core
- Config-based prompt_engineering category toggle (rules.prompt_engineering)
- 8 test fixtures in tests/fixtures/prompt/ directory
- 48 comprehensive unit tests for prompt engineering validation
- MCP (Model Context Protocol) validation with 6 rules (MCP-001 to MCP-006)
  - MCP-001: Validates JSON-RPC version is "2.0"
  - MCP-002: Validates required tool fields (name, description, inputSchema)
  - MCP-003: Validates inputSchema is valid JSON Schema
  - MCP-004: Warns when tool description is too short (<10 chars)
  - MCP-005: Warns when tool lacks consent mechanism (requiresApproval/confirmation)
  - MCP-006: Warns about untrusted annotations that should be validated
- McpValidator and McpToolSchema in agnix-core
- Config-based MCP category toggle (rules.mcp)
- 8 test fixtures in tests/fixtures/mcp/ directory
- 48 comprehensive unit tests for MCP validation
- Cross-platform validation rules XP-001, XP-002, XP-003
  - XP-001: Detects Claude-specific features (hooks, context:fork, agent, allowed-tools) in AGENTS.md (error)
    - Supports section guards: Features inside Claude-specific sections (e.g., `## Claude Code Specific`) are allowed
  - XP-002: Validates AGENTS.md markdown structure for cross-platform compatibility (warning)
  - XP-003: Detects hard-coded platform paths (.claude/, .opencode/, .cursor/, etc.) in configs (warning)
- New `cross_platform` config category toggle for XP-\* rules
- 5 test fixtures in tests/fixtures/cross_platform/ directory
- 30 comprehensive unit tests for cross-platform validation
- Hook timeout validation rules CC-HK-010 and CC-HK-011
  - CC-HK-010: Warns when hooks lack timeout specification (MEDIUM)
  - CC-HK-011: Errors when timeout value is invalid (negative, zero, or non-integer) (HIGH)
  - Two new test fixtures: no-timeout.json, invalid-timeout.json
- Claude Memory validation rules CC-MEM-004, CC-MEM-006 through CC-MEM-010
  - CC-MEM-004: Validates npm scripts referenced in CLAUDE.md exist in package.json
  - CC-MEM-006: Detects negative instructions ("don't", "never") without positive alternatives
  - CC-MEM-007: Warns about weak constraint language ("should", "try") in critical sections
  - CC-MEM-008: Detects critical content in middle of document (lost in the middle effect)
  - CC-MEM-009: Warns when file exceeds ~1500 tokens, suggests using @imports
  - CC-MEM-010: Detects significant overlap (>40%) between CLAUDE.md and README.md
- SARIF 2.1.0 output format with `--format sarif` CLI option for CI/CD integration
  - Full SARIF 2.1.0 specification compliance with JSON schema validation
  - Includes all 80 validation rules in driver.rules with help URIs
  - Supports GitHub Code Scanning and other SARIF-compatible tools
  - Proper exit codes for CI workflows (errors exit 1)
  - Path normalization for cross-platform compatibility
  - 8 comprehensive integration tests for SARIF output
- SkillValidator Claude Code rules (CC-SK-001 to CC-SK-005, CC-SK-008 to CC-SK-009)
  - CC-SK-001: Validates model field values (sonnet, opus, haiku, inherit)
  - CC-SK-002: Validates context field must be 'fork' or omitted
  - CC-SK-003: Requires 'agent' field when context is 'fork'
  - CC-SK-004: Requires 'context: fork' when agent field is present
  - CC-SK-005: Validates agent type values (Explore, Plan, general-purpose, or custom kebab-case names 1-64 chars)
  - CC-SK-006: Dangerous skills must set 'disable-model-invocation: true'
  - CC-SK-007: Warns on unrestricted Bash access (suggests scoped versions)
  - CC-SK-008: Validates tool names in allowed-tools against known Claude Code tools
  - CC-SK-009: Warns when too many dynamic injections (!`) detected (>3)
- 27 comprehensive unit tests for skill validation (244 total tests)
- 9 test fixtures in tests/fixtures/skills/ directory for CC-SK rules
- JSON output format with `--format json` CLI option for programmatic consumption
  - Simple, human-readable structure for easy parsing and integration
  - Includes version, files_checked, diagnostics array, and summary counts
  - Cross-platform path normalization (forward slashes)
  - Proper exit codes for CI workflows (errors exit 1)
  - 14 comprehensive unit tests for JSON output
- Comprehensive CI workflow with format check, clippy, machete, and test matrix (3 OS x 2 Rust versions)
- Security scanning workflow with CodeQL analysis and cargo-audit (runs on push, PR, and weekly schedule)
- Changelog validation workflow to ensure CHANGELOG.md is updated in PRs
- PluginValidator implementation with 5 validation rules (CC-PL-001 to CC-PL-005)
  - CC-PL-001: Validates plugin.json is in .claude-plugin/ directory
  - CC-PL-002: Detects misplaced components (skills/agents/hooks) inside .claude-plugin/
  - CC-PL-003: Validates version uses semver format (X.Y.Z)
  - CC-PL-004: Validates required field (name) and recommended fields (description, version)
  - CC-PL-005: Validates name field is not empty
- Path traversal protection with MAX_TRAVERSAL_DEPTH limit
- 47 comprehensive tests for plugin validation (234 total tests)
- 4 test fixtures in tests/fixtures/plugins/ directory
- Auto-fix infrastructure with CLI flags:
  - `--fix`: Apply automatic fixes to detected issues
  - `--dry-run`: Preview fixes without modifying files
  - `--fix-safe`: Only apply high-certainty (safe) fixes
- `Fix` struct with `FixKind` enum (Replace, Insert, Delete) in diagnostics
- `apply_fixes()` function to process and apply fixes to files
- Diagnostics now include `[fixable]` marker in output for issues with available fixes
- Hint message in CLI output when fixable issues are detected
- Config-based rule filtering with category toggles (skills, hooks, agents, memory, plugins, xml, imports)
- Target tool filtering - CC-\* rules automatically disabled for non-Claude Code targets (Cursor, Codex)
- Individual rule disabling via `disabled_rules` config list
- `is_rule_enabled()` method with category and target awareness
- AgentValidator implementation with 6 validation rules (CC-AG-001 to CC-AG-006)
  - CC-AG-001: Validates required 'name' field in agent frontmatter
  - CC-AG-002: Validates required 'description' field in agent frontmatter
  - CC-AG-003: Validates model values (sonnet, opus, haiku, inherit)
  - CC-AG-004: Validates permissionMode values (default, acceptEdits, dontAsk, bypassPermissions, plan)
  - CC-AG-005: Validates referenced skills exist at .claude/skills/[name]/SKILL.md
  - CC-AG-006: Detects conflicts between 'tools' and 'disallowedTools' arrays
- Path traversal security protection for skill name validation
- 44 comprehensive tests for agent validation (152 total tests)
- 7 test fixtures in tests/fixtures/agents/ directory
- Parallel file validation using rayon for improved performance on large projects
- Deterministic diagnostic output with sorting by severity and file path
- Comprehensive tests for parallel validation edge cases
- Reference validator rules REF-001 and REF-002
  - REF-001: @import references must point to existing files (error)
  - REF-002: Markdown links [text](path) should point to existing files (error)
  - Both rules are in the "imports" category
  - Supports fragment stripping (file.md#section validates file.md)
  - Skips external URLs (http://, https://, mailto:, etc.)
  - 4 test fixtures in tests/fixtures/refs/ directory
  - 31 comprehensive unit tests for reference validation

### Changed

- Removed miette dependency from agnix-core to reduce binary size and compile times
  - agnix-core is now a pure library without terminal output dependencies
  - CLI continues to use colored for output formatting
  - Removed 8 unused LintError variants that used miette-specific features
- Downgraded 5 rules from ERROR to WARNING severity based on RFC 2119 audit:
  - PE-001 (Lost in the middle): Research-based recommendation, not spec violation
  - PE-002 (Chain-of-thought on simple task): Best practice advice, not requirement
  - CC-MEM-004 (Invalid command reference): Helpful validation, not breaking error
  - AGM-003 (Character limit): Uses SHOULD in documentation (Windsurf-specific)
  - AGM-005 (Platform-specific features): Uses SHOULD in documentation
- Imports validator now routes diagnostics by file type:
  - CLAUDE.md files emit CC-MEM-001/002/003 (Claude Code memory rules)
  - Non-CLAUDE markdown files emit REF-001 (generic reference validation)
  - Improved security with path traversal protection (rejects absolute paths)
  - Fixed critical bug: file type now determined per-file during recursion
- XML validator now emits specific rule IDs for each error type:
  - XML-001: Unclosed XML tag
  - XML-002: Mismatched closing tag
  - XML-003: Unmatched closing tag
- Individual XML rules can now be disabled via `disabled_rules` config
- Test fixtures restructured for improved validator integration:
  - Skills: Moved to subdirectory pattern (deep-reference/SKILL.md, missing-frontmatter/SKILL.md, windows-path/SKILL.md)
  - MCP: Renamed with .mcp.json suffix for proper FileType detection
  - Ensures validate_project() correctly identifies fixture types during integration tests
- `validate_project()` now processes files in parallel while maintaining deterministic output
- Directory walking remains sequential, only validation is parallelized
- All validators now respect config-based category toggles and disabled rules
- Config structure enhanced with category-based toggles (legacy flags still supported)
- Knowledge base docs refreshed (rule counts, AGENTS.md support tiers, Cursor rules)
- Fixture layout aligned with detector paths to ensure validators exercise fixtures directly
- CC-HK-010 timeout thresholds now align with official Claude Code documentation
  - Command hooks: warn when timeout > 600s (10-minute default)
  - Prompt hooks: warn when timeout > 30s (30-second default)

### Performance

- Significant speed improvements on projects with many files
- Maintains correctness with deterministic sorting of results
