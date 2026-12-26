--- Tests for agnix.util module.
local util = require('agnix.util')

--- Example paths for every non-generic FileType of
--- crates/agnix-core/src/file_types/detection.rs, as in the VS Code
--- extension's filePatterns.test.ts.
local DETECTED_PATHS = {
  Skill = { 'SKILL.md', '.claude/skills/review/SKILL.md', '.devin/skills/deploy/SKILL.md' },
  ClaudeMd = {
    'CLAUDE.md',
    'CLAUDE.local.md',
    'AGENTS.md',
    'AGENTS.local.md',
    'pkg/AGENTS.override.md',
  },
  Agent = { '.claude/agents/reviewer.md', 'agents/team/reviewer.md' },
  AmpCheck = {
    '.agents/checks/security.md',
    '/home/me/.config/amp/checks/perf.md',
    '/home/me/.config/agents/checks/a/b.md',
  },
  Hooks = {
    '.claude/settings.json',
    '.claude/settings.local.json',
    '.claude/managed-settings.json',
    '/Library/Application Support/ClaudeCode/managed-settings.json',
    '/etc/claude-code/managed-settings.d/10-base.json',
    'C:\\Program Files\\ClaudeCode\\managed-settings.json',
    'my-plugin/hooks/hooks.json',
  },
  Plugin = { '.claude-plugin/plugin.json' },
  ClaudeMarketplace = { '.claude-plugin/marketplace.json' },
  Mcp = { '.mcp.json', 'tools.mcp.json', 'mcp.json', '.cursor/mcp.json', 'mcp-servers.json' },
  Copilot = { '.github/copilot-instructions.md' },
  CopilotScoped = {
    '.github/instructions/coding.instructions.md',
    '.github/instructions/web/react.instructions.md',
  },
  CopilotAgent = {
    '.github/agents/reviewer.md',
    '.github/agents/team/lead.agent.md',
    '/home/me/.copilot/agents/a.md',
    'reviewer.agent.md',
    'legacy.chatmode.md',
  },
  CopilotPrompt = { '.github/prompts/release.prompt.md' },
  CopilotHooks = {
    '.github/hooks/lint.json',
    '/home/me/.copilot/hooks/audit.json',
    '.github/copilot/settings.json',
    '.github/copilot/settings.local.json',
    '/home/me/.copilot/settings.json',
    '.github/workflows/copilot-setup-steps.yml',
    '.github/workflows/copilot-setup-steps.yaml',
  },
  CopilotPlugin = { '.github/plugin/plugin.json', '.plugin/plugin.json' },
  ClaudeRule = { '.claude/rules/style.md', '.claude/rules/frontend/react.md' },
  ClaudeOutputStyle = { '.claude/output-styles/terse.md' },
  ClaudeMemoryIndex = {
    '.claude/agent-memory/reviewer/MEMORY.md',
    '.claude/agent-memory-local/reviewer/MEMORY.md',
    '/home/me/.claude/projects/app/memory/MEMORY.md',
  },
  ClaudeIgnore = { '.claudeignore' },
  ReviewMd = { 'REVIEW.md', 'services/billing/REVIEW.md' },
  ClaudeCommand = { '.claude/commands/deploy.md', '.claude/commands/frontend/component.md' },
  CursorRule = { '.cursor/rules/typescript.mdc', '.cursor/rules/web/react.md' },
  CursorHooks = { '.cursor/hooks.json' },
  CursorAgent = { '.cursor/agents/reviewer.md', '.cursor/agents/team/AGENTS.md' },
  CursorEnvironment = { '.cursor/environment.json' },
  CursorRulesLegacy = { '.cursorrules', '.cursorrules.md' },
  CursorCliConfig = { '.cursor/cli.json', '/home/me/.cursor/cli-config.json' },
  CursorPermissions = { '.cursor/permissions.json', '/home/me/.cursor/permissions.json' },
  CursorPlugin = { '.cursor-plugin/plugin.json', '.cursor-plugin/marketplace.json' },
  CursorIgnore = { '.cursorignore' },
  ClineRules = { '.clinerules' },
  ClineRulesFolder = {
    '.clinerules/style.md',
    '.clinerules/notes.txt',
    '.clinerules/workflows/release.md',
    '.clinerules/hooks/TaskStart',
    '.cline/hooks/PreToolUse.sh',
    '.cline/rules/style.md',
    '.cline/workflows/release.md',
  },
  ClineIgnore = { '.clineignore' },
  ClineMcpSettings = { '/home/me/.cline/data/settings/cline_mcp_settings.json' },
  OpenCodeConfig = { 'opencode.json', 'opencode.jsonc' },
  OpenCodeAgent = {
    '.opencode/agents/review.md',
    '.opencode/agent/review.md',
    '.opencode/modes/plan.md',
    '.opencode/mode/plan.md',
    '/home/me/.config/opencode/agents/team/lead.md',
    '/etc/opencode/agents/ops.md',
  },
  OpenCodeCommand = {
    '.opencode/commands/test.md',
    '.opencode/command/nested/test.md',
    '/home/me/.config/opencode/commands/x.md',
  },
  OpenCodeTool = {
    '.opencode/tools/search.ts',
    '.opencode/tool/search.js',
    '/home/me/.config/opencode/tools/db.mts',
    'C:\\ProgramData\\opencode\\tools\\x.cjs',
  },
  OpenCodePlugin = {
    '.opencode/plugins/notify.ts',
    '.opencode/plugin/notify.mjs',
    '/Library/Application Support/opencode/plugins/p.js',
  },
  GeminiMd = { 'GEMINI.md', 'GEMINI.local.md' },
  GeminiSettings = {
    '.gemini/settings.json',
    '/home/me/.gemini/settings.json',
    '.gemini/settings.local.json',
  },
  AmpSettings = {
    '.amp/settings.json',
    '.amp/settings.jsonc',
    '/home/me/.config/amp/settings.jsonc',
    '/etc/ampcode/managed-settings.json',
  },
  AmpSkillMcp = { '.agents/skills/browser/mcp.json', '/home/me/.config/amp/skills/db/mcp.json' },
  GeminiExtension = { 'gemini-extension.json', '.gemini/extensions/tools/gemini-extension.json' },
  GeminiIgnore = { '.geminiignore' },
  GeminiHooks = { '.gemini/extensions/tools/hooks/hooks.json' },
  GeminiCommand = {
    '.gemini/commands/review.toml',
    '.gemini/commands/git/commit.toml',
    '/home/me/.gemini/commands/x.toml',
    '.gemini/extensions/tools/commands/deploy.toml',
    '.gemini/extensions/tools/commands/a/b.toml',
  },
  GeminiPolicy = {
    '.gemini/policies/base.toml',
    '/home/me/.gemini/policies/user.toml',
    '.gemini/extensions/tools/policies/ext.toml',
    '/etc/gemini-cli/policies/admin.toml',
    '/Library/Application Support/GeminiCli/policies/admin.toml',
    'C:\\ProgramData\\gemini-cli\\policies\\admin.toml',
  },
  GeminiAgent = { '.gemini/agents/researcher.md', '.gemini/extensions/tools/agents/helper.md' },
  CodexConfig = {
    '.codex/config.toml',
    '.codex/config.json',
    '.codex/config.yaml',
    '.codex/config.yml',
  },
  CodexPlugin = { '.codex-plugin/plugin.json' },
  CodexRequirements = {
    '/etc/codex/requirements.toml',
    'C:\\ProgramData\\OpenAI\\Codex\\requirements.toml',
  },
  CodexHooks = { '.codex/hooks.json', '/home/me/.codex/hooks.json' },
  CodexAgent = { '.codex/agents/reviewer.toml' },
  CodexRules = {
    '.codex/rules/default.rules',
    '/home/me/.codex/rules/git.rules',
    '/etc/codex/rules/admin.rules',
  },
  CodexPrompt = { '/home/me/.codex/prompts/review.md' },
  CodexSkillMetadata = {
    '.agents/skills/review/agents/openai.yaml',
    'plugin/skills/deploy/agents/openai.yaml',
  },
  WindsurfRule = { '.devin/rules/style.md', '.windsurf/rules/web/react.md' },
  WindsurfWorkflow = {
    '.devin/workflows/release.md',
    '.windsurf/workflows/deploy.md',
    '/home/me/.codeium/windsurf/global_workflows/triage.md',
  },
  WindsurfRulesLegacy = { '.windsurfrules' },
  WindsurfGlobalRules = { '/home/me/.codeium/windsurf/memories/global_rules.md' },
  WindsurfHooks = {
    '.devin/hooks.json',
    '.windsurf/hooks.json',
    '/home/me/.codeium/windsurf/hooks.json',
    '/home/me/.codeium/hooks.json',
    '/Library/Application Support/Devin/hooks.json',
    '/etc/windsurf/hooks.json',
    'C:\\ProgramData\\Devin\\hooks.json',
  },
  KiroSteering = { '.kiro/steering/product.md', '.kiro/steering/web/react.md' },
  KiroPower = { 'POWER.md', '.kiro/powers/installed/stripe/POWER.md' },
  KiroPowerPlugin = { '.kiro/powers/stripe/plugin.json', 'powers/stripe/plugin.json' },
  KiroPowerSteering = {
    '.kiro/powers/stripe/steering/setup.md',
    '.kiro/powers/installed/stripe/steering/setup.md',
    'power/steering/setup.md',
    'stripe/dev.kiro/steering/setup.md',
    'stripe/dev.kiro/INSTRUCTIONS.md',
  },
  KiroAgent = {
    '.kiro/agents/reviewer.json',
    '.kiro/agents/team/reviewer.md',
    '.amazonq/cli-agents/dev.json',
  },
  KiroHook = { '.kiro/hooks/lint.kiro.hook' },
  KiroHookV3 = { '.kiro/hooks/lint.json' },
  KiroMcp = { '.kiro/settings/mcp.json', '.kiro/powers/stripe/mcp.json' },
  KiroSettings = { '.kiro/settings/cli.json', '/home/me/.kiro/settings/cli.json' },
  KiroPermissions = {
    '/home/me/.kiro/settings/permissions.yaml',
    '/home/me/.kiro/settings/permissions.json',
    '/home/me/.kiro/workspace-roots/abc123/permissions.yaml',
    '/etc/kiro/managed-settings.json',
    '/Library/Application Support/Kiro/managed-settings.json',
  },
  KiroWorkflow = {
    '.kiro/workflows/plan.workflow.json',
    '.kiro/workflows/plan.workflow.yaml',
    '/home/me/.kiro/workflows/ship.workflow.yml',
  },
  KiroIgnore = { '.kiroignore', 'packages/api/.kiroignore', '/home/me/.kiro/settings/kiroignore' },
  KiroReviewRules = { 'REVIEW_RULES.yaml', '/home/me/project/REVIEW_RULES.yaml' },
  PiConfig = {
    '.pi/settings.json',
    '/home/me/.pi/agent/models.json',
    '.pi/agent/keybindings.json',
    '.pi/agent/themes/dark.json',
  },
  PiPrompt = { '.pi/prompts/review.md', '.pi/agent/SYSTEM.md', '.pi/APPEND_SYSTEM.md' },
  AntigravityConfig = {
    '.agents/mcp_config.json',
    '.agent/rules.json',
    '_agents/hooks.json',
    '_agent/mcp_config.json',
    '/home/me/.gemini/antigravity-cli/settings.json',
    '/home/me/.gemini/config/hooks.json',
  },
  AntigravityRule = {
    '.agents/rules/review.md',
    '_agents/rules/review.md',
    '_agent/rules/review.md',
    '/home/me/.gemini/config/rules/review.md',
  },
  AntigravityAgent = { '.agents/agents/review.md' },
  GrokConfig = {
    '.grok/config.toml',
    '/etc/grok/requirements.toml',
    '.grok/sandbox.toml',
    '.grok/roles/review.toml',
    '/etc/grok/personas/ops.toml',
    '.grok/hooks/start.json',
    '.grok/lsp.json',
    '.grok-plugin/marketplace.json',
  },
  GrokRule = { '.grok/rules/review.md' },
  GrokAgent = { '.grok/agents/review.md' },
  GrokWorkflow = {
    '.grok/workflows/survey.js',
    '/home/me/.grok/workflows/review-pr.js',
    '/etc/grok/workflows/audit.js',
  },
  KiroNotLoaded = {
    '.kiro/agents/reviewer.jsonc',
    '.kiro/hooks/lint.yaml',
    '.kiro/hooks/nested/lint.json',
    '.kiro/settings/permissions.yml',
    '.kiro/settings/mcp.jsonc',
    '.kiro/workflows/plan.json',
    '.kiro/workflows/nested/plan.workflow.json',
    '.kiro/settings.json',
    '.kiro/mcp.json',
  },
}

--- Paths agnix does not lint as agent files, or lints only after a
--- sibling-file lookup (Gemini CLI extension commands and policies outside
--- .gemini/, a Pi package.json).
local NOT_DETECTED_PATHS = {
  'README.md',
  'docs/guide.md',
  'tsconfig.json',
  'config.json',
  '.vscode/settings.json',
  'Cargo.toml',
  'pyproject.toml',
  '.gitignore',
  'src/index.ts',
  'rules/test.mdc',
  'skill.md',
  '.opencode/node_modules/lib/index.js',
  '.kiro/specs/feature/requirements.md',
  '.devin/config.json',
  '.devin/hooks.v1.json',
  '.amp/settings.local.json',
  '.github/workflows/ci.yml',
  'skills/agents/openai.yaml',
  'commands/deploy.toml',
  'my-ext/policies/ext.toml',
  'package.json',
  'data/notes.txt',
  'config/app.yaml',
  '.grok/workflows/nested/survey.js',
  '.grok/workflows/survey.ts',
  'workflows/survey.js',
  'REVIEW_RULES.yml',
  'review.md',
  'hooks.json',
  'rules/default.rules',
  'permissions.yaml',
  '.cline/hooks',
  'notes/MEMORY.md',
}

--- Paths the detection tests of agnix-core type as agent files although their
--- directories, file names or extensions differ in case from the usual
--- spelling. The server compares these without regard to case.
local CASE_VARIANT_PATHS = {
  '.GITHUB/copilot-instructions.md',
  '.GITHUB/PROMPTS/refactor.prompt.md',
  '.GITHUB/HOOKS/hooks.json',
  '.GITHUB/WORKFLOWS/copilot-setup-steps.yml',
  '.cursor/rules/custom.MD',
  '.cursor/rules/custom.MDC',
  'project/.CURSOR/HOOKS.JSON',
  'project/.CURSOR/ENVIRONMENT.JSON',
  'project/.cursor/agents/reviewer.MD',
  '.GEMINI/settings.json',
  '.GeMiNi/settings.local.json',
  '.AGENTS/CHECKS/security.md',
  'home/.kiro/agents/reviewer.JSON',
  'home/.KIRO/AGENTS/reviewer.json',
  'home/.KIRO/AGENTS/team/reviewer.md',
  'home/.KIRO/AGENTS/team/reviewer.MD',
  '.KIRO/HOOKS/on-save.kiro.hook',
  '.KIRO/HOOKS/global-audit.json',
  '.KIRO/HOOKS/global-audit.JSON',
  '.KIRO/SETTINGS/MCP.JSON',
  -- Names the server compares without case in any directory or in a power
  -- or plugin directory (FOLDED_NAME_PATTERNS, NATIVE_DIRECTORIES).
  'src/Reviewer.AGENT.md',
  'prompts/Legacy.ChatMode.MD',
  '.kiro/powers/stripe/power.md',
  '.kiro/powers/installed/stripe/Plugin.JSON',
  '.KIRO/powers/stripe/MCP.json',
  '.grok-plugin/Plugin.JSON',
  'my-plugin/.Antigravity-Plugin/plugin.JSON',
  '.Grok/Config.TOML',
  '/home/me/.PI/agent/Models.JSON',
  'C:\\Project\\.Claude\\Rules\\Style.MD',
}

--- Case variants of names the server matches exactly; they are not agent files.
local EXACT_CASE_ONLY_PATHS = {
  'skill.md',
  'Skill.md',
  'claude.md',
  'agents.md',
  'review.md',
  'gemini.md',
  'Plugin.json',
  'MCP.json',
  'review_rules.yaml',
  'OpenCode.json',
  'power.md',
  'powers/stripe/Plugin.JSON',
}

local function test_is_agnix_file()
  for _, path in ipairs({ '.pi/settings.json', '/home/me/.pi/agent/models.json', '.pi/prompts/review.md', '.gemini/antigravity-cli/settings.json', '.agents/mcp_config.json', '.grok/config.toml', '.grok/agents/review.md' }) do
    assert(util.is_agnix_file(path), path .. ' should attach to native validation')
  end
  -- SKILL.md
  assert(util.is_agnix_file('SKILL.md'), 'SKILL.md should match')
  assert(util.is_agnix_file('/home/user/project/SKILL.md'), 'absolute SKILL.md should match')

  -- Memory files
  assert(util.is_agnix_file('CLAUDE.md'), 'CLAUDE.md should match')
  assert(util.is_agnix_file('CLAUDE.local.md'), 'CLAUDE.local.md should match')
  assert(util.is_agnix_file('AGENTS.md'), 'AGENTS.md should match')
  assert(util.is_agnix_file('AGENTS.local.md'), 'AGENTS.local.md should match')
  assert(util.is_agnix_file('AGENTS.override.md'), 'AGENTS.override.md should match')

  -- Hook settings
  assert(
    util.is_agnix_file('/project/.claude/settings.json'),
    '.claude/settings.json should match'
  )
  assert(
    util.is_agnix_file('/project/.claude/settings.local.json'),
    '.claude/settings.local.json should match'
  )
  -- settings.json NOT under .claude should NOT match
  assert(
    not util.is_agnix_file('/project/other/settings.json'),
    'settings.json outside .claude should not match'
  )

  -- Plugin manifest
  assert(util.is_agnix_file('plugin.json'), 'plugin.json should match')
  assert(util.is_agnix_file('/project/plugin.json'), 'absolute plugin.json should match')

  -- MCP files
  assert(util.is_agnix_file('mcp.json'), 'mcp.json should match')
  assert(util.is_agnix_file('server.mcp.json'), '*.mcp.json should match')
  assert(util.is_agnix_file('tools.mcp.json'), 'tools.mcp.json should match')
  assert(util.is_agnix_file('mcp-server.json'), 'mcp-*.json should match')
  assert(util.is_agnix_file('mcp-tools.json'), 'mcp-tools.json should match')

  -- Copilot instructions
  assert(
    util.is_agnix_file('/project/.github/copilot-instructions.md'),
    '.github/copilot-instructions.md should match'
  )
  assert(
    not util.is_agnix_file('/project/copilot-instructions.md'),
    'copilot-instructions.md outside .github should not match'
  )

  -- Copilot scoped instructions
  assert(
    util.is_agnix_file('/project/.github/instructions/typescript.instructions.md'),
    '.github/instructions/*.instructions.md should match'
  )
  assert(
    not util.is_agnix_file('/project/instructions/typescript.instructions.md'),
    'instructions/*.instructions.md outside .github should not match'
  )

  -- Cursor rules
  assert(
    util.is_agnix_file('/project/.cursor/rules/typescript.mdc'),
    '.cursor/rules/*.mdc should match'
  )
  assert(
    not util.is_agnix_file('/project/rules/typescript.mdc'),
    '*.mdc outside .cursor/rules should not match'
  )

  -- Legacy .cursorrules
  assert(util.is_agnix_file('.cursorrules'), '.cursorrules should match')
  assert(util.is_agnix_file('/project/.cursorrules'), 'absolute .cursorrules should match')

  -- Agent files
  assert(
    util.is_agnix_file('/project/.claude/agents/researcher.md'),
    '.claude/agents/*.md should match'
  )
  assert(
    util.is_agnix_file('/project/agents/helper.md'),
    'agents/*.md should match'
  )

  -- Non-matching files
  assert(not util.is_agnix_file('README.md'), 'README.md should not match')
  assert(not util.is_agnix_file('package.json'), 'package.json should not match')
  assert(not util.is_agnix_file('src/main.rs'), 'main.rs should not match')
  assert(not util.is_agnix_file(''), 'empty string should not match')
  assert(not util.is_agnix_file(nil), 'nil should not match')
end

local function test_is_agnix_file_windows_paths()
  -- Windows-style paths with backslashes
  assert(
    util.is_agnix_file('C:\\Users\\user\\project\\SKILL.md'),
    'Windows SKILL.md path should match'
  )
  assert(
    util.is_agnix_file('C:\\project\\.claude\\settings.json'),
    'Windows .claude\\settings.json should match'
  )
  assert(
    util.is_agnix_file('C:\\project\\.github\\copilot-instructions.md'),
    'Windows .github\\copilot-instructions.md should match'
  )
  assert(
    util.is_agnix_file('C:\\project\\.cursor\\rules\\test.mdc'),
    'Windows .cursor\\rules\\*.mdc should match'
  )
  assert(
    util.is_agnix_file('C:\\project\\.github\\instructions\\ts.instructions.md'),
    'Windows .github\\instructions\\*.instructions.md should match'
  )
end

local function test_is_agnix_file_every_detected_type()
  for file_type, paths in pairs(DETECTED_PATHS) do
    for _, path in ipairs(paths) do
      assert(util.is_agnix_file(path), path .. ' (' .. file_type .. ') should match')
      if not path:match('^/') and not path:match('^%a:') then
        local absolute = '/home/user/project/' .. path
        assert(util.is_agnix_file(absolute), absolute .. ' (' .. file_type .. ') should match')
      end
    end
  end
end

local function test_is_agnix_file_not_detected()
  for _, path in ipairs(NOT_DETECTED_PATHS) do
    assert(not util.is_agnix_file(path), path .. ' should not match')
    local absolute = '/home/user/project/' .. path
    assert(not util.is_agnix_file(absolute), absolute .. ' should not match')
  end
end

local function test_is_agnix_file_case()
  for _, path in ipairs(CASE_VARIANT_PATHS) do
    assert(util.is_agnix_file(path), path .. ' should match: the server ignores case here')
  end
  for _, path in ipairs(EXACT_CASE_ONLY_PATHS) do
    assert(not util.is_agnix_file(path), path .. ' should not match: the server needs the exact case')
    local absolute = '/home/user/project/' .. path
    assert(not util.is_agnix_file(absolute), absolute .. ' should not match')
  end
end

local function test_is_agnix_file_review_and_grok_workflows()
  assert(util.is_agnix_file('/project/REVIEW.md'), 'root REVIEW.md should match')
  assert(util.is_agnix_file('/project/services/billing/REVIEW.md'), 'nested REVIEW.md should match')
  assert(util.is_agnix_file('/project/REVIEW_RULES.yaml'), 'REVIEW_RULES.yaml should match')
  assert(
    util.is_agnix_file('/project/.grok/workflows/survey.js'),
    '.grok/workflows/*.js should match'
  )
  assert(
    util.is_agnix_file('C:\\Users\\me\\.grok\\workflows\\survey.js'),
    'Windows .grok/workflows/*.js should match'
  )
  assert(
    not util.is_agnix_file('/project/.grok/workflows/nested/survey.js'),
    'nested workflow modules should not match'
  )
  assert(not util.is_agnix_file('/project/src/index.js'), 'unrelated JavaScript should not match')
  assert(not util.is_agnix_file('/project/config/app.yaml'), 'unrelated YAML should not match')
end

local function test_find_binary_explicit_valid()
  -- When an explicit cmd is executable, it should be returned directly
  -- We test with a known executable (nvim itself)
  local nvim_path = vim.v.progpath
  local result = util.find_binary({ cmd = nvim_path })
  assert(result == nvim_path, 'valid explicit cmd should be returned as-is')
end

local function test_find_binary_explicit_invalid_falls_through()
  -- When an explicit cmd is NOT executable, the function falls through to
  -- PATH and cargo bin searches. The result depends on environment.
  local result = util.find_binary({ cmd = '/nonexistent/path/to/agnix-lsp' })
  assert(result == nil or type(result) == 'string',
    'invalid explicit cmd should fall through gracefully')
end

local function test_find_binary_no_opts()
  -- Should not error with nil opts
  local result = util.find_binary(nil)
  -- Result may or may not be nil depending on environment, but should not error
  assert(result == nil or type(result) == 'string', 'find_binary(nil) should return string or nil')
end

local function test_get_root_dir_exists_and_callable()
  -- get_root_dir should be a function exposed on the module
  assert(type(util.get_root_dir) == 'function', 'get_root_dir should be a function')
end

local function test_get_root_dir_returns_nil_for_path_with_no_markers()
  -- When vim.fs.find returns nothing for both file and directory searches,
  -- get_root_dir should return nil.
  -- We mock vim.fs.find because real temp paths may sit under a directory
  -- tree that contains .git (e.g. the user home).
  local orig_find = vim.fs.find
  vim.fs.find = function()
    return {}
  end

  local result = util.get_root_dir('/some/isolated/path/with/no/markers')
  assert(result == nil, 'get_root_dir should return nil when no markers exist, got: ' .. tostring(result))

  -- Restore
  vim.fs.find = orig_find
end

local function test_get_root_dir_finds_git_marker()
  -- When vim.fs.find returns a .git directory, get_root_dir should return
  -- its parent (the project root). We mock vim.fs.find to avoid interference
  -- from .git directories elsewhere in the filesystem.
  local orig_find = vim.fs.find
  vim.fs.find = function()
    return { '/mock/project/.git' }
  end

  local result = util.get_root_dir('/mock/project/src/deep')

  vim.fs.find = orig_find

  assert(result ~= nil, 'get_root_dir should find .git marker')
  local normalized = result:gsub('\\', '/')
  assert(
    normalized == '/mock/project',
    'get_root_dir should return parent of .git, got: ' .. tostring(result)
  )
end

local function test_get_root_dir_finds_file_marker()
  -- When vim.fs.find returns a file marker (e.g. .agnix.toml), get_root_dir
  -- should return its parent directory.
  local orig_find = vim.fs.find
  vim.fs.find = function()
    return { '/mock/project/.agnix.toml' }
  end

  local result = util.get_root_dir('/mock/project/nested')

  vim.fs.find = orig_find

  assert(result ~= nil, 'get_root_dir should find .agnix.toml marker')
  local normalized = result:gsub('\\', '/')
  assert(
    normalized == '/mock/project',
    'get_root_dir should return parent of .agnix.toml, got: ' .. tostring(result)
  )
end

local function test_get_root_dir_finds_claude_md_marker()
  -- When vim.fs.find returns a CLAUDE.md file, get_root_dir should return
  -- its parent directory.
  local orig_find = vim.fs.find
  vim.fs.find = function()
    return { '/mock/project/CLAUDE.md' }
  end

  local result = util.get_root_dir('/mock/project/lib')

  vim.fs.find = orig_find

  assert(result ~= nil, 'get_root_dir should find CLAUDE.md marker')
  local normalized = result:gsub('\\', '/')
  assert(
    normalized == '/mock/project',
    'get_root_dir should return parent of CLAUDE.md, got: ' .. tostring(result)
  )
end

local function test_get_root_dir_searches_files_and_folders_together()
  -- One search for every marker finds the nearest. A search for files and a
  -- second one for folders would take a farther file over a nearer folder.
  local orig_find = vim.fs.find
  local calls = {}
  vim.fs.find = function(_, opts)
    calls[#calls + 1] = opts.type or 'any'
    return { '/mock/project/AGENTS.md' }
  end

  local result = util.get_root_dir('/mock/project/src')

  vim.fs.find = orig_find

  assert(vim.deep_equal(calls, { 'any' }), 'searched for: ' .. table.concat(calls, ', '))
  assert(result ~= nil, 'get_root_dir should find AGENTS.md marker')
  local normalized = result:gsub('\\', '/')
  assert(
    normalized == '/mock/project',
    'get_root_dir should return parent of AGENTS.md, got: ' .. tostring(result)
  )
end

local function test_get_root_dir_is_the_nearest_marker()
  -- The README promises the nearest directory that holds a marker, whether
  -- the marker is a file or a folder such as .git.
  local outer = vim.fn.tempname()
  local repo = outer .. '/repo'
  vim.fn.mkdir(repo .. '/.git', 'p')
  vim.fn.mkdir(repo .. '/docs', 'p')

  local alone = util.get_root_dir(repo .. '/docs/SKILL.md')
  vim.fn.writefile({ '# Outer' }, outer .. '/AGENTS.md')
  local below_outer = util.get_root_dir(repo .. '/docs/SKILL.md')
  vim.fn.delete(outer, 'rf')

  assert(alone == repo, 'expected ' .. repo .. ', got: ' .. tostring(alone))
  assert(below_outer == repo,
    'with an AGENTS.md above the repository, expected ' .. repo .. ', got: ' .. tostring(below_outer))
end

-- Run all tests
test_is_agnix_file()
test_is_agnix_file_windows_paths()
test_is_agnix_file_every_detected_type()
test_is_agnix_file_not_detected()
test_is_agnix_file_case()
test_is_agnix_file_review_and_grok_workflows()
test_find_binary_explicit_valid()
test_find_binary_explicit_invalid_falls_through()
test_find_binary_no_opts()
test_get_root_dir_exists_and_callable()
test_get_root_dir_returns_nil_for_path_with_no_markers()
test_get_root_dir_finds_git_marker()
test_get_root_dir_finds_file_marker()
test_get_root_dir_finds_claude_md_marker()
test_get_root_dir_searches_files_and_folders_together()
test_get_root_dir_is_the_nearest_marker()
