--- User commands for the agnix Neovim plugin.
-- @module agnix.commands
local M = {}

local lsp = require('agnix.lsp')
local toml = require('agnix.toml')
local util = require('agnix.util')

--- The agnix client of a buffer. Tells the user when there is none.
local function buffer_client(bufnr)
  local client = lsp.buffer_client(bufnr)
  if not client then
    vim.notify('[agnix] No running LSP server checks this buffer', vim.log.levels.WARN)
  end
  return client
end

--- Neovim before 0.13 can open a buffer as version 0, and applies an edit for
--- version 0 whatever was typed since. agnix-lsp has no fixes for that version,
--- so send the same text once more with a version that counts.
local function ensure_version(client, bufnr)
  local versions = vim.lsp.util.buf_versions
  if (versions[bufnr] or 0) > 0 then
    return
  end
  versions[bufnr] = vim.api.nvim_buf_get_changedtick(bufnr)
  local text = table.concat(vim.api.nvim_buf_get_lines(bufnr, 0, -1, true), '\n')
  if vim.bo[bufnr].endofline then
    text = text .. '\n'
  end
  lsp.notify(client, 'textDocument/didChange', {
    textDocument = { uri = vim.uri_from_bufnr(bufnr), version = versions[bufnr] },
    contentChanges = { { text = text } },
  })
end

--- Register all :Agnix* user commands.
function M.setup()
  vim.api.nvim_create_user_command('AgnixStart', function()
    lsp.start()
  end, { desc = 'Start the agnix LSP server' })

  vim.api.nvim_create_user_command('AgnixStop', function()
    lsp.stop()
    vim.notify('[agnix] LSP server stopped', vim.log.levels.INFO)
  end, { desc = 'Stop the agnix LSP server' })

  vim.api.nvim_create_user_command('AgnixRestart', function()
    lsp.restart()
    vim.notify('[agnix] LSP server restarting...', vim.log.levels.INFO)
  end, { desc = 'Restart the agnix LSP server' })

  vim.api.nvim_create_user_command('AgnixInfo', function()
    local cfg = require('agnix.config').current or require('agnix.config').defaults
    local binary = util.find_binary({ cmd = cfg.cmd }) or '(not found)'
    local lines = { 'agnix info', '  binary: ' .. binary }

    if lsp.client_id then
      local client = vim.lsp.get_client_by_id(lsp.client_id)
      if client then
        lines[#lines + 1] = '  status: running (id=' .. lsp.client_id .. ')'
        if client.server_capabilities then
          lines[#lines + 1] = '  server: ' .. (client.name or 'agnix')
        end
        -- List attached buffers
        local attached = vim.lsp.get_buffers_by_client_id(lsp.client_id)
        if attached and #attached > 0 then
          lines[#lines + 1] = '  attached buffers:'
          for _, bufnr in ipairs(attached) do
            local name = vim.api.nvim_buf_get_name(bufnr)
            lines[#lines + 1] = '    [' .. bufnr .. '] ' .. (name ~= '' and name or '(unnamed)')
          end
        end
      else
        lines[#lines + 1] = '  status: stopped'
      end
    else
      lines[#lines + 1] = '  status: not started'
    end

    vim.notify(table.concat(lines, '\n'), vim.log.levels.INFO)
  end, { desc = 'Show agnix LSP server info' })

  vim.api.nvim_create_user_command('AgnixValidateFile', function()
    local bufnr = vim.api.nvim_get_current_buf()
    local client = buffer_client(bufnr)
    if not client then
      return
    end
    local uri = vim.uri_from_bufnr(bufnr)
    lsp.notify(client, 'textDocument/didSave', {
      textDocument = { uri = uri },
    })
    vim.notify('[agnix] Validation triggered for ' .. vim.fn.expand('%:t'), vim.log.levels.INFO)
  end, { desc = 'Trigger agnix validation for the current file' })

  vim.api.nvim_create_user_command('AgnixShowRules', function()
    local ok, telescope = pcall(require, 'agnix.telescope')
    if ok and telescope.pick_rules then
      telescope.pick_rules()
    else
      M._show_rules_fallback()
    end
  end, { desc = 'Browse agnix rule categories' })

  vim.api.nvim_create_user_command('AgnixFixAll', function()
    M._apply_code_actions(false)
  end, { desc = 'Apply all agnix fixes for the current buffer' })

  vim.api.nvim_create_user_command('AgnixFixSafe', function()
    M._apply_code_actions(true)
  end, { desc = 'Apply only the safe agnix fixes for the current buffer' })

  vim.api.nvim_create_user_command('AgnixIgnoreRule', function(args)
    local rule_id = args.args
    if not rule_id or rule_id == '' then
      vim.notify('[agnix] Usage: AgnixIgnoreRule <rule_id>', vim.log.levels.WARN)
      return
    end
    if not (rule_id:match('^[A-Z]+%-%d+$') or rule_id:match('^[A-Z]+%-[A-Z]+%-%d+$')) then
      vim.notify('[agnix] Invalid rule ID format: ' .. rule_id, vim.log.levels.ERROR)
      return
    end
    M._ignore_rule(rule_id)
  end, { nargs = 1, desc = 'Add a rule to disabled_rules in .agnix.toml' })

  vim.api.nvim_create_user_command('AgnixShowRuleDoc', function(args)
    local rule_id = args.args
    if not rule_id or rule_id == '' then
      vim.notify('[agnix] Usage: AgnixShowRuleDoc <rule_id>', vim.log.levels.WARN)
      return
    end
    if not (rule_id:match('^[A-Z]+%-%d+$') or rule_id:match('^[A-Z]+%-[A-Z]+%-%d+$')) then
      vim.notify('[agnix] Invalid rule ID format: ' .. rule_id, vim.log.levels.ERROR)
      return
    end
    local url = 'https://agent-sh.github.io/agnix/docs/rules/generated/'
      .. rule_id:lower()
    if vim.ui.open then
      vim.ui.open(url)
    else
      local sysname = vim.loop.os_uname().sysname
      local cmd
      if sysname == 'Darwin' then
        cmd = { 'open', url }
      elseif sysname:find('Windows') then
        cmd = { 'cmd', '/c', 'start', '""', url }
      else
        cmd = { 'xdg-open', url }
      end
      vim.fn.jobstart(cmd, { detach = true })
    end
  end, { nargs = 1, desc = 'Open documentation for an agnix rule in the browser' })
end

--- Rule categories used by the rules picker and fallback UI.
M.rule_categories = {
  { prefix = 'AS-', name = 'Agent Skills' },
  { prefix = 'CC-SK-', name = 'Claude Code Skills' },
  { prefix = 'CC-HK-', name = 'Claude Code Hooks' },
  { prefix = 'CC-AG-', name = 'Claude Code Agents' },
  { prefix = 'CC-PL-', name = 'Claude Code Plugins' },
  { prefix = 'PE-', name = 'Prompt Engineering' },
  { prefix = 'MCP-', name = 'MCP' },
  { prefix = 'AGM-', name = 'Memory Files' },
  { prefix = 'COP-', name = 'GitHub Copilot' },
  { prefix = 'CUR-', name = 'Cursor' },
  { prefix = 'XML-', name = 'XML' },
  { prefix = 'XP-', name = 'Cross-Platform' },
}

--- Fallback rule browser when Telescope is not available.
function M._show_rules_fallback()
  local items = {}
  for _, cat in ipairs(M.rule_categories) do
    items[#items + 1] = cat.prefix .. '* - ' .. cat.name
  end
  vim.ui.select(items, { prompt = 'agnix rule categories:' }, function(choice)
    if choice then
      local url = 'https://agent-sh.github.io/agnix/docs/rules'
      vim.notify('[agnix] See: ' .. url, vim.log.levels.INFO)
    end
  end)
end

--- Ask agnix-lsp for the edit that fixes the current buffer and apply it. The
--- server computes one edit for the current text, so no fix can move the lines
--- of another one.
--- @param preferred_only boolean When true, only apply the safe fixes
function M._apply_code_actions(preferred_only)
  local bufnr = vim.api.nvim_get_current_buf()
  local client = buffer_client(bufnr)
  if not client then
    return
  end

  -- Not `source.fixAll.agnix`: that one runs on save and deletes nothing.
  local kind = preferred_only and 'source.agnix.fixAllSafe' or 'source.agnix.fixAllUnsafe'
  local provider = client.server_capabilities.codeActionProvider
  if type(provider) ~= 'table' or not vim.tbl_contains(provider.codeActionKinds or {}, kind) then
    vim.notify(
      '[agnix] This version of agnix-lsp cannot fix a whole buffer. '
        .. 'Update agnix-lsp, or apply single fixes with vim.lsp.buf.code_action()',
      vim.log.levels.ERROR
    )
    return
  end

  ensure_version(client, bufnr)
  local label = preferred_only and 'safe fix' or 'fix'
  local changedtick = vim.api.nvim_buf_get_changedtick(bufnr)
  local params = {
    textDocument = vim.lsp.util.make_text_document_params(bufnr),
    range = {
      start = { line = 0, character = 0 },
      ['end'] = { line = vim.api.nvim_buf_line_count(bufnr), character = 0 },
    },
    context = { diagnostics = {}, only = { kind } },
  }

  vim.lsp.buf_request(bufnr, 'textDocument/codeAction', params, function(err, result, ctx)
    if ctx.client_id ~= client.id then
      return -- Another server of this buffer.
    end
    if err then
      vim.notify(
        '[agnix] Code action request failed: ' .. (err.message or vim.inspect(err)),
        vim.log.levels.ERROR
      )
      return
    end

    local action
    for _, candidate in ipairs(result or {}) do
      if candidate.kind == kind and candidate.edit then
        action = candidate
      end
    end
    if not action then
      vim.notify('[agnix] No ' .. label .. 'es available', vim.log.levels.INFO)
      return
    end
    -- The server handles requests in parallel, so its text can be older than
    -- the request.
    local version = action.edit.documentChanges[1].textDocument.version
    if
      vim.api.nvim_buf_get_changedtick(bufnr) ~= changedtick
      or version ~= vim.lsp.util.buf_versions[bufnr]
    then
      vim.notify(
        '[agnix] No fix was applied, because the buffer changed in the meantime. Run the command again',
        vim.log.levels.WARN
      )
      return
    end

    vim.lsp.util.apply_workspace_edit(action.edit, client.offset_encoding)
    local count = action.data.safe + action.data.review
    vim.notify(
      '[agnix] Applied ' .. count .. ' ' .. label .. (count == 1 and '' or 'es'),
      vim.log.levels.INFO
    )
  end)
end

--- Add a rule to the disabled_rules list in .agnix.toml.
--- Creates the file if it does not exist.
--- @param rule_id string Rule identifier (e.g. "AS-004")
function M._ignore_rule(rule_id)
  local root = util.get_root_dir(vim.fn.expand('%:p')) or vim.fn.getcwd()
  local toml_path = root .. util.path_sep .. '.agnix.toml'

  local note = ''
  local ok, result = pcall(function()
    local content = ''
    if vim.loop.fs_stat(toml_path) then
      local f = assert(io.open(toml_path, 'rb'))
      content = f:read('*a')
      f:close()
    end
    local updated = toml.add_disabled_rule(content, rule_id)
    if updated then
      local out = assert(io.open(toml_path, 'wb'))
      out:write(updated)
      out:close()
      if ('\n' .. content):find('\n%s*extend%s*=') then
        note = '. The list there replaces disabled_rules of the config it extends'
      end
    end
    return updated ~= nil
  end)

  if not ok then
    vim.notify(
      '[agnix] Could not add ' .. rule_id .. ' to disabled_rules in ' .. toml_path .. ': ' .. result,
      vim.log.levels.ERROR
    )
  elseif result then
    lsp.config_file_changed(toml_path)
    vim.notify('[agnix] Disabled rule ' .. rule_id .. ' in .agnix.toml' .. note, vim.log.levels.INFO)
  else
    vim.notify('[agnix] Rule ' .. rule_id .. ' is already disabled', vim.log.levels.INFO)
  end
end

return M
