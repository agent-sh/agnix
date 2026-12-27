--- Tests for :AgnixFixAll and :AgnixFixSafe against a server that runs inside
--- Neovim.
local commands = require('agnix.commands')
local lsp = require('agnix.lsp')

local safe_kind = 'source.agnix.fixAllSafe'
local all_kind = 'source.agnix.fixAllUnsafe'

--- Start a server that publishes one diagnostic per fix and offers the fixes as
--- agnix-lsp does: each one as a quick fix, the safe ones and all of them as
--- one edit for the version of the buffer it has. It refuses a malformed
--- request and has no fix for version 0, as agnix-lsp does. An `old` server has
--- quick fixes only. A `behind` server did not see the last change yet.
local function start_server(fixes, old, behind)
  local uri = vim.uri_from_bufnr(0)
  local closing = false
  local version
  local function code_actions(params)
    for _, diagnostic in ipairs(params.context.diagnostics) do
      if not diagnostic.range then
        return { code = -32602, message = 'missing field `range`' }
      end
    end
    local actions = {}
    local function offer(kind, title, safe, review, edits)
      if #edits > 0 and vim.tbl_contains(params.context.only or { 'quickfix' }, kind) then
        actions[#actions + 1] = {
          title = title,
          kind = kind,
          edit = {
            documentChanges = {
              {
                textDocument = { uri = uri, version = behind and version - 1 or version },
                edits = edits,
              },
            },
          },
          data = { safe = safe, review = review },
        }
      end
    end
    local safe, all = {}, {}
    for _, fix in ipairs(fixes) do
      local edit = { range = fix.range, newText = '' }
      offer('quickfix', fix.title, 0, 0, { edit })
      all[#all + 1] = edit
      if not fix.review then
        safe[#safe + 1] = edit
      end
    end
    if not old and version > 0 then
      offer(safe_kind, 'Fix all safe agnix issues', #safe, 0, safe)
      offer(all_kind, 'Fix all agnix issues', #safe, #all - #safe, all)
    end
    return nil, actions
  end
  return vim.lsp.start({
    name = 'agnix',
    root_dir = vim.fn.getcwd(),
    cmd = function(dispatchers)
      return {
        request = function(method, params, callback)
          vim.schedule(function()
            if method == 'initialize' then
              local kinds = old and { 'quickfix' } or { 'quickfix', safe_kind, all_kind }
              callback(nil, {
                capabilities = {
                  codeActionProvider = { codeActionKinds = kinds },
                  textDocumentSync = 1,
                },
              })
            elseif method == 'textDocument/codeAction' then
              callback(code_actions(params))
            else
              callback(nil, nil)
            end
          end)
          return true, 1
        end,
        notify = function(method, params)
          if method == 'textDocument/didOpen' or method == 'textDocument/didChange' then
            version = params.textDocument.version
          elseif method == 'initialized' then
            local diagnostics = {}
            for i, fix in ipairs(fixes) do
              diagnostics[i] = { range = fix.range, message = fix.title, source = 'agnix', code = 'CUR-005' }
            end
            vim.schedule(function()
              dispatchers.notification(
                'textDocument/publishDiagnostics',
                { uri = uri, diagnostics = diagnostics }
              )
            end)
          end
          return true
        end,
        is_closing = function()
          return closing
        end,
        terminate = function()
          closing = true
          dispatchers.on_exit(0, 0)
        end,
      }
    end,
  }, {
    reuse_client = function()
      return false
    end,
  })
end

--- Delete `text` from `line` (1-based). Columns are UTF-16 code units, the
--- default of the protocol. `whole` takes the line break too.
local function deletion(lines, line, text, whole)
  local from, to = lines[line]:find(text, 1, true)
  local function units(bytes)
    local _, utf16 = vim.str_utfindex(lines[line]:sub(1, bytes))
    return utf16
  end
  return {
    title = 'Remove ' .. text,
    range = {
      start = { line = line - 1, character = units(from - 1) },
      ['end'] = whole and { line = line, character = 0 }
        or { line = line - 1, character = units(to) },
    },
  }
end

--- Put the cursor on the first line of a buffer with `lines`, run the command
--- behind :AgnixFixSafe, or :AgnixFixAll with `opts.all`, and return the buffer
--- and the last notification or error.
local function run_fix(lines, fixes, opts)
  opts = opts or {}
  vim.cmd('enew!')
  local buf = vim.api.nvim_get_current_buf()
  vim.api.nvim_buf_set_name(buf, vim.fn.tempname() .. '.md')
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
  vim.api.nvim_win_set_cursor(0, { 1, 0 })

  local id = start_server(fixes, opts.old, opts.behind)
  assert(vim.wait(2000, function()
    return #vim.diagnostic.get(buf) == #fixes
  end, 10), 'the test server should publish its diagnostics')

  local message
  local orig_notify = vim.notify
  vim.notify = function(text)
    -- Neovim warns through vim.notify too.
    if text:find('[agnix]', 1, true) then
      message = text
    end
  end
  local orig_client_id = lsp.client_id
  lsp.client_id = id
  local other
  if opts.second_project then
    vim.cmd('new')
    other = vim.api.nvim_get_current_buf()
    vim.api.nvim_buf_set_name(other, vim.fn.tempname() .. '.md')
    lsp.client_id = start_server({})
    assert(vim.wait(2000, function()
      return vim.lsp.buf_is_attached(other, lsp.client_id)
    end, 10), 'the second server should attach')
    vim.cmd('wincmd p')
  end
  local ok, err = pcall(commands._apply_code_actions, not opts.all)
  if ok and opts.meanwhile then
    opts.meanwhile(buf)
  end
  if ok then
    vim.wait(2000, function()
      return message ~= nil
    end, 10)
  else
    message = err
  end
  if other then
    vim.lsp.get_client_by_id(lsp.client_id).rpc.terminate()
    vim.api.nvim_buf_delete(other, { force = true })
  end
  lsp.client_id = orig_client_id
  vim.notify = orig_notify

  local result = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  vim.lsp.get_client_by_id(id).rpc.terminate()
  vim.api.nvim_buf_delete(buf, { force = true })
  return result, message
end

local function expect(got, wanted, message)
  assert(vim.deep_equal(got, wanted),
    'got:\n' .. table.concat(got, '\n') .. '\nmessage: ' .. tostring(message))
end

local rule = { 'description: TS rules', 'foo: 1', 'bar: 2', 'globs: "**/*.ts"' }

local function test_a_fix_away_from_the_cursor_is_applied()
  local result, message = run_fix(rule, { deletion(rule, 3, 'bar: 2', true) })
  expect(result, { rule[1], rule[2], rule[4] }, message)
  assert(message == '[agnix] Applied 1 safe fix', message)
end

local function test_two_fixes_do_not_shift_each_other()
  local fixes = { deletion(rule, 2, 'foo: 1', true), deletion(rule, 3, 'bar: 2', true) }
  local result, message = run_fix(rule, fixes)
  expect(result, { rule[1], rule[4] }, message)

  local lines = { 'foo: 1 bar: 2 globs: "**/*.ts"' }
  fixes = { deletion(lines, 1, 'foo: 1 '), deletion(lines, 1, 'bar: 2 ') }
  result, message = run_fix(lines, fixes)
  expect(result, { 'globs: "**/*.ts"' }, message)
end

local function test_a_fix_after_hebrew_text_hits_its_own_range()
  local lines = { 'דגש Be helpful and accurate. ok' }
  local result, message = run_fix(lines, { deletion(lines, 1, 'Be helpful and accurate. ') })
  expect(result, { 'דגש ok' }, message)
end

local function test_only_fix_all_applies_a_fix_to_review()
  local review = deletion(rule, 3, 'bar: 2', true)
  review.review = true
  local fixes = { deletion(rule, 2, 'foo: 1', true), review }
  local result, message = run_fix(rule, fixes)
  expect(result, { rule[1], rule[3], rule[4] }, message)
  result, message = run_fix(rule, fixes, { all = true })
  expect(result, { rule[1], rule[4] }, message)
  assert(message == '[agnix] Applied 2 fixes', message)

  result, message = run_fix(rule, { review })
  expect(result, rule, message)
  assert(message == '[agnix] No safe fixes available', message)
end

local function test_a_buffer_that_changed_meanwhile_stays_as_it_is()
  local result, message = run_fix(rule, { deletion(rule, 2, 'foo: 1', true) }, {
    meanwhile = function(buf)
      vim.api.nvim_buf_set_lines(buf, 0, 0, false, { 'new line' })
    end,
  })
  expect(result, { 'new line', unpack(rule) }, message)
  assert(message:find('No fix was applied', 1, true), message)
end

local function test_an_edit_for_an_older_version_is_not_applied()
  local result, message = run_fix(rule, { deletion(rule, 2, 'foo: 1', true) }, { behind = true })
  expect(result, rule, message)
  assert(message:find('No fix was applied', 1, true), message)
end

local function test_the_first_of_two_projects_is_fixed()
  local fixes = { deletion(rule, 2, 'foo: 1', true) }
  local result, message = run_fix(rule, fixes, { second_project = true })
  expect(result, { rule[1], rule[3], rule[4] }, message)
end

local function test_a_server_without_fix_all_is_named_as_the_reason()
  local result, message = run_fix(rule, { deletion(rule, 2, 'foo: 1', true) }, { old = true })
  expect(result, rule, message)
  assert(message:find('Update agnix-lsp', 1, true), message)
end

-- Run all tests. They fail for different reasons, so report each one.
local failures = {}
for name, test in pairs({
  test_a_fix_away_from_the_cursor_is_applied = test_a_fix_away_from_the_cursor_is_applied,
  test_two_fixes_do_not_shift_each_other = test_two_fixes_do_not_shift_each_other,
  test_a_fix_after_hebrew_text_hits_its_own_range = test_a_fix_after_hebrew_text_hits_its_own_range,
  test_only_fix_all_applies_a_fix_to_review = test_only_fix_all_applies_a_fix_to_review,
  test_a_buffer_that_changed_meanwhile_stays_as_it_is = test_a_buffer_that_changed_meanwhile_stays_as_it_is,
  test_an_edit_for_an_older_version_is_not_applied = test_an_edit_for_an_older_version_is_not_applied,
  test_the_first_of_two_projects_is_fixed = test_the_first_of_two_projects_is_fixed,
  test_a_server_without_fix_all_is_named_as_the_reason = test_a_server_without_fix_all_is_named_as_the_reason,
}) do
  local ok, err = pcall(test)
  if not ok then
    failures[#failures + 1] = name .. ': ' .. tostring(err)
  end
end
table.sort(failures)
assert(#failures == 0, table.concat(failures, '\n'))
