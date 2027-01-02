--- Utility functions for the agnix Neovim plugin.
-- @module agnix.util
local M = {}

local is_windows = vim.loop.os_uname().sysname:find('Windows') ~= nil

--- Separator used in file system paths.
M.path_sep = is_windows and '\\' or '/'

--- Normalize path separators to forward slashes for matching.
--- @param path string
--- @return string
local function normalize(path)
  return path:gsub('\\', '/')
end

--- Return the file name component of a path.
--- @param path string
--- @return string
local function basename(path)
  local p = normalize(path)
  return p:match('[^/]+$') or p
end

--- Search for the agnix-lsp binary.
--- Priority: opts.cmd > PATH > ~/.cargo/bin/agnix-lsp
--- @param opts table|nil Options with optional `cmd` field
--- @return string|nil path The resolved binary path, or nil if not found
function M.find_binary(opts)
  opts = opts or {}

  -- 1. Explicit path from user config
  if opts.cmd and type(opts.cmd) == 'string' then
    if vim.fn.executable(opts.cmd) == 1 then
      return opts.cmd
    end
  end

  -- 2. On PATH
  local name = is_windows and 'agnix-lsp.exe' or 'agnix-lsp'
  if vim.fn.executable(name) == 1 then
    return name
  end

  -- 3. Cargo install location
  local home = vim.loop.os_homedir()
  if home then
    local cargo_bin = home .. M.path_sep .. '.cargo' .. M.path_sep .. 'bin' .. M.path_sep .. name
    if vim.fn.executable(cargo_bin) == 1 then
      return cargo_bin
    end
  end

  return nil
end

--- Tool directories whose Markdown, JSON and TOML files are all agnix files:
--- Pi, Grok Build and Antigravity CLI keep skills, agents, rules, prompts and
--- plugin files below them at any depth. Compared in lower case, as the server
--- lowers every path component for these three tools.
local NATIVE_DIRECTORIES = {
  '/.pi/',
  '/.grok/',
  '/.agents/',
  '/.agent/',
  '/_agents/',
  '/_agent/',
  '/.gemini/config/',
  '/.gemini/antigravity-cli/',
  '/etc/grok/',
  '/.grok-plugin/',
  '/.antigravity-plugin/',
  '/.omp/',
  '/.omp-plugin/',
}

--- Directories below which OpenCode loads agents, commands, tools and plugins.
local OPENCODE_ROOTS =
  '{.opencode,.config/opencode,etc/opencode,Application Support/opencode,ProgramData/opencode}'

--- Module extensions OpenCode loads as custom tools and plugins.
local JS_MODULE_EXTENSIONS = '{ts,js,mts,mjs,cts,cjs}'

--- Glob patterns for the files agnix recognises from their path alone.
---
--- The list is AGNIX_FILE_PATTERNS of editors/vscode/src/filePatterns.ts, which
--- follows the path detection in crates/agnix-core/src/file_types/detection.rs:
--- keep the two in step. A common name is matched only in the directory that
--- makes it an agent file (.claude/settings.json, not every settings.json).
--- A unit test of the VS Code extension compares the three editors' lists.
---
--- Case: a pattern that names a directory is matched without regard to ASCII
--- case, because the server compares most directory names, and the file names
--- and extensions it looks up in them, that way (.KIRO/HOOKS/audit.JSON,
--- .GITHUB/copilot-instructions.md). A bare file name that is an agent file
--- anywhere (SKILL.md, REVIEW.md) keeps its exact case, as on the server; the
--- few bare names the server does compare without case are in
--- FOLDED_NAME_PATTERNS. Where the server is stricter than this, the file is
--- sent and the server skips it.
---
--- Syntax: `**` as a whole path segment matches any number of segments, `*`
--- stays within one segment, and `{a,b}` groups are not nested.
local FILE_PATTERNS = {
  -- Agent Skills (any tool) and Claude Code / AGENTS.md memory files
  '**/SKILL.md',
  '**/CLAUDE.md',
  '**/CLAUDE.local.md',
  '**/AGENTS.md',
  '**/AGENTS.local.md',
  '**/AGENTS.override.md',

  -- Claude Code
  '**/.claude/settings.json',
  '**/.claude/settings.local.json',
  '**/.claude/managed-settings.json',
  '**/{Library/Application Support/ClaudeCode,etc/claude-code,Program Files/ClaudeCode}/managed-settings.json',
  '**/{Library/Application Support/ClaudeCode,etc/claude-code,Program Files/ClaudeCode}/managed-settings.d/*.json',
  -- Plugin hooks; also Gemini CLI extension hooks
  '**/hooks/hooks.json',
  -- Claude Code, Codex, Copilot, Cursor and Kiro power plugin manifests
  '**/plugin.json',
  '**/.claude-plugin/marketplace.json',
  -- Claude Code subagents; also Gemini CLI agents (.gemini/agents/,
  -- .gemini/extensions/<name>/agents/)
  '**/agents/*.md',
  '**/agents/*/*.md',
  '**/.claude/rules/**/*.md',
  '**/.claude/commands/**/*.md',
  '**/.claude/output-styles/*.md',
  '**/.claude/{agent-memory,agent-memory-local}/*/MEMORY.md',
  '**/.claude/projects/*/memory/MEMORY.md',
  '**/.claudeignore',
  -- Review instructions (Claude Code's Code Review service, Kiro reviewer).
  -- agnix gives the file its own type only where the repository shows one of
  -- those tools; elsewhere it is generic Markdown, which the LSP skips.
  '**/REVIEW.md',

  -- MCP: any mcp.json (.cursor/mcp.json, .kiro/settings/mcp.json, Amp skill
  -- mcp.json), *.mcp.json (.mcp.json) and mcp-*.json
  '**/mcp.json',
  '**/*.mcp.json',
  '**/mcp-*.json',

  -- GitHub Copilot
  '**/.github/copilot-instructions.md',
  '**/.github/instructions/**/*.instructions.md',
  '**/{.github,.copilot}/agents/**/*.md',
  '**/*.agent.md',
  '**/*.chatmode.md',
  '**/.github/prompts/*.prompt.md',
  '**/{.github,.copilot}/hooks/*.json',
  '**/{.github/copilot,.copilot}/{settings.json,settings.local.json}',
  '**/.github/workflows/copilot-setup-steps.{yml,yaml}',

  -- Cursor
  '**/.cursor/rules/**/*.{md,mdc}',
  '**/.cursor/agents/**/*.md',
  '**/.cursor/{hooks.json,environment.json,cli.json,cli-config.json,permissions.json}',
  '**/.cursor-plugin/marketplace.json',
  '**/.cursorignore',
  '**/{.cursorrules,.cursorrules.md}',

  -- Cline
  '**/.clinerules',
  '**/.clinerules/**/*.{md,txt}',
  '**/.cline/{rules,workflows}/**/*.md',
  '**/{.clinerules,.cline}/hooks/**',
  '**/.clineignore',
  '**/cline_mcp_settings.json',

  -- OpenCode
  '**/opencode.{json,jsonc}',
  '**/' .. OPENCODE_ROOTS .. '/{agents,agent,modes,mode}/**/*.md',
  '**/' .. OPENCODE_ROOTS .. '/{commands,command}/**/*.md',
  '**/' .. OPENCODE_ROOTS .. '/{tools,tool,plugins,plugin}/**/*.' .. JS_MODULE_EXTENSIONS,

  -- Gemini CLI
  '**/{GEMINI.md,GEMINI.local.md}',
  '**/.gemini/{settings.json,settings.local.json}',
  '**/gemini-extension.json',
  '**/.geminiignore',
  '**/.gemini/commands/**/*.toml',
  '**/.gemini/extensions/*/commands/**/*.toml',
  '**/.gemini/policies/*.toml',
  '**/.gemini/extensions/*/policies/*.toml',
  '**/{etc/gemini-cli,Library/Application Support/GeminiCli,ProgramData/gemini-cli}/policies/*.toml',

  -- Amp (skill mcp.json is covered by **/mcp.json)
  '**/.agents/checks/**/*.md',
  '**/.config/{agents,amp}/checks/**/*.md',
  '**/{.amp,.config/amp}/settings.{json,jsonc}',
  '**/ampcode/managed-settings.json',

  -- Codex CLI (.codex-plugin/plugin.json is covered by **/plugin.json)
  '**/.codex/config.{toml,json,yaml,yml}',
  '**/.codex/hooks.json',
  '**/.codex/agents/*.toml',
  '**/{.codex,codex,Codex}/rules/*.rules',
  '**/{codex,Codex}/requirements.toml',
  '**/.codex/prompts/**/*.md',
  '**/skills/**/*/agents/openai.yaml',

  -- Windsurf (Devin Desktop)
  '**/{.devin,.windsurf}/rules/**/*.md',
  '**/{.devin,.windsurf}/workflows/**/*.md',
  '**/.codeium/windsurf/global_workflows/*.md',
  '**/.codeium/windsurf/memories/global_rules.md',
  '**/.windsurfrules',
  '**/{.devin,.windsurf}/hooks.json',
  '**/.codeium/{hooks.json,windsurf/hooks.json}',
  '**/{Library/Application Support/Devin,Library/Application Support/Windsurf,etc/devin,etc/windsurf,ProgramData/Devin,ProgramData/Windsurf}/hooks.json',

  -- Kiro, including the near misses Kiro never loads (KIRO-026)
  '**/.kiro/steering/**/*.md',
  '**/.kiro/agents/**/*.{json,md,jsonc,json5}',
  '**/.amazonq/cli-agents/*.json',
  '**/.kiro/hooks/**/*.{json,kiro.hook,jsonc,json5,yaml,yml}',
  '**/.kiro/settings/{mcp.json,cli.json,permissions.yaml,permissions.json,kiroignore,permissions.yml,mcp.jsonc,cli.jsonc}',
  '**/.kiro/workspace-roots/*/{permissions.yaml,permissions.json,permissions.yml}',
  '**/.kiro/{settings.json,cli.json,permissions.yaml,permissions.yml,permissions.json}',
  '**/{Library/Application Support/Kiro,etc/kiro,ProgramData/Kiro}/managed-settings.json',
  '**/.kiro/workflows/**/*.{json,yaml,yml}',
  '**/.kiroignore',
  '**/REVIEW_RULES.yaml',
  '**/POWER.md',
  '**/{power,powers/*,powers/installed/*}/steering/*.md',
  '**/dev.kiro/steering/*.md',
  '**/dev.kiro/INSTRUCTIONS.md',

  -- Pi user/project configuration, resource packages and prompt/theme files.
  '**/.pi/{settings.json,models.json,keybindings.json}',
  '**/.pi/agent/{settings.json,models.json,keybindings.json}',
  '**/.pi/prompts/**/*.md',
  '**/.pi/agent/prompts/**/*.md',
  '**/.pi/themes/**/*.json',
  '**/.pi/agent/themes/**/*.json',
  '**/.pi/{SYSTEM.md,APPEND_SYSTEM.md}',
  '**/.pi/agent/{SYSTEM.md,APPEND_SYSTEM.md}',

  -- Antigravity CLI uses a separate layout from legacy Gemini CLI. Its project
  -- folder is .agents/, or one of the other names it recognises.
  '**/{.agents,.agent,_agents,_agent}/{mcp_config.json,hooks.json,rules.json}',
  '**/{.agents,.agent,_agents,_agent}/rules/**/*.md',
  '**/.gemini/config/{config.json,mcp_config.json,hooks.json,rules.json}',
  '**/.gemini/antigravity-cli/{settings.json,keybindings.json,mcp_config.json,hooks.json,rules.json}',
  '**/.gemini/{config,antigravity-cli}/rules/**/*.md',
  '**/.gemini/{config,antigravity-cli}/plugins/**/*.json',

  -- Grok Build CLI.
  '**/{.grok,etc/grok}/{config.toml,managed_config.toml,requirements.toml,sandbox.toml,lsp.json}',
  '**/.grok-plugin/marketplace.json',
  '**/{.grok,etc/grok}/{personas,roles}/**/*.toml',
  '**/.grok/hooks/**/*.json',
  '**/.grok/rules/**/*.md',
  '**/.grok/plugins/**/*.json',
  '**/{.grok,etc/grok}/workflows/*.js',

  -- Oh My Pi (YAML-first, Pi lineage).
  '**/.omp/{config,models,keybindings}.{yml,yaml}',
  '**/.omp/agent/{config,models,keybindings}.{yml,yaml}',
  '**/.omp/profiles/*/agent/{config,models,keybindings}.{yml,yaml}',
  '**/.omp/mcp.json',
  '**/.omp/agent/mcp.json',
  '**/.omp/skills/**/*.md',
  '**/.omp/agent/skills/**/*.md',
  '**/.omp/profiles/*/agent/skills/**/*.md',
  '**/.omp/plugins/**/*.json',
  '**/.omp-plugin/{plugin,marketplace}.json',
}

--- Names the server compares without regard to case that FILE_PATTERNS
--- reaches only through a bare, exact-case name: the Copilot agent suffixes in
--- any directory (Reviewer.AGENT.md), and the manifest names Kiro looks up in
--- a power directory under .kiro/powers (power.md, Plugin.json). Matched
--- without regard to case. This list is not part of the VS Code extension's
--- list.
local FOLDED_NAME_PATTERNS = {
  '**/*.agent.md',
  '**/*.chatmode.md',
  '**/.kiro/powers/*/{POWER.md,plugin.json,mcp.json}',
  '**/.kiro/powers/installed/*/{POWER.md,plugin.json,mcp.json}',
}

--- Expand the `{a,b}` groups of a glob into globs without groups.
--- @param glob string
--- @return string[]
local function expand_groups(glob)
  local open = glob:find('{', 1, true)
  if not open then
    return { glob }
  end
  local close = glob:find('}', open, true)
  local head = glob:sub(1, open - 1)
  local tails = expand_groups(glob:sub(close + 1))
  local out = {}
  for choice in (glob:sub(open + 1, close - 1) .. ','):gmatch('([^,]*),') do
    for _, tail in ipairs(tails) do
      out[#out + 1] = head .. choice .. tail
    end
  end
  return out
end

--- Turn one path segment of a glob into an anchored Lua pattern.
--- @param segment string
--- @return string
local function segment_pattern(segment)
  local pattern = segment:gsub('[^%w]', function(ch)
    if ch == '*' then
      return '[^/]*'
    end
    return '%' .. ch
  end)
  return '^' .. pattern .. '$'
end

--- Whether a glob is a bare file name that counts anywhere ('**/SKILL.md'):
--- one path separator outside its groups.
--- @param glob string
--- @return boolean
local function is_bare_name(glob)
  local _, separators = glob:gsub('%b{}', ''):gsub('/', '')
  return separators == 1
end

--- Compiled FILE_PATTERNS: a list of { segments, fold }, where a segment is
--- '**' or a Lua pattern and fold says the pattern is matched in lower case.
--- Built on first use.
--- @type table[]|nil
local compiled_patterns = nil

--- @return table[]
local function file_patterns()
  if compiled_patterns then
    return compiled_patterns
  end
  compiled_patterns = {}
  local function add(glob, fold)
    for _, plain in ipairs(expand_groups(fold and glob:lower() or glob)) do
      local segments = {}
      for segment in plain:gmatch('[^/]+') do
        segments[#segments + 1] = segment == '**' and segment or segment_pattern(segment)
      end
      compiled_patterns[#compiled_patterns + 1] = { segments = segments, fold = fold }
    end
  end
  for _, glob in ipairs(FILE_PATTERNS) do
    add(glob, not is_bare_name(glob))
  end
  for _, glob in ipairs(FOLDED_NAME_PATTERNS) do
    add(glob, true)
  end
  return compiled_patterns
end

--- Match path parts against glob segments, from the given positions.
--- @param segments string[]
--- @param si integer
--- @param parts string[]
--- @param pi integer
--- @return boolean
local function match_segments(segments, si, parts, pi)
  if si > #segments then
    return pi > #parts
  end
  local segment = segments[si]
  if segment == '**' then
    if si == #segments then
      return pi <= #parts
    end
    for start = pi, #parts do
      if match_segments(segments, si + 1, parts, start) then
        return true
      end
    end
    return false
  end
  return pi <= #parts
    and parts[pi]:find(segment) ~= nil
    and match_segments(segments, si + 1, parts, pi + 1)
end

--- Check whether a file path corresponds to a file type supported by agnix.
--- This follows detect_file_type in
--- crates/agnix-core/src/file_types/detection.rs, with one name kept narrower
--- to avoid attaching the LSP to unrelated files: settings.json and
--- settings.local.json match only in a tool's own directory (.claude/,
--- .gemini/, .amp/, ...), where agnix-core takes any settings.json.
--- @param path string Absolute or relative file path
--- @return boolean
function M.is_agnix_file(path)
  if not path or path == '' then
    return false
  end

  local p = normalize(path)
  local lower = p:lower()
  local name = basename(lower)
  local rooted = '/' .. lower
  if name:match('%.md$') or name:match('%.json$') or name:match('%.toml$') then
    for _, dir in ipairs(NATIVE_DIRECTORIES) do
      if rooted:find(dir, 1, true) then
        return true
      end
    end
  end

  local parts, lower_parts = {}, {}
  for part in p:gmatch('[^/]+') do
    parts[#parts + 1] = part
    lower_parts[#lower_parts + 1] = part:lower()
  end
  for _, pattern in ipairs(file_patterns()) do
    if match_segments(pattern.segments, 1, pattern.fold and lower_parts or parts, 1) then
      return true
    end
  end
  return false
end

--- Find the project root directory: the nearest one above the given path that
--- holds a marker, a file or a folder such as `.git`.
--- Uses config.root_markers if available, else defaults.
--- @param path string Starting file path
--- @return string|nil root The project root directory, or nil
function M.get_root_dir(path)
  local cfg = package.loaded['agnix.config']
  local markers = (cfg and cfg.current and cfg.current.root_markers)
    or { '.git', '.agnix.toml', 'CLAUDE.md', 'AGENTS.md' }
  local found = vim.fs.find(markers, {
    path = path,
    upward = true,
    stop = vim.loop.os_homedir(),
  })

  if #found > 0 then
    return vim.fn.fnamemodify(found[1], ':h')
  end

  return nil
end

return M
