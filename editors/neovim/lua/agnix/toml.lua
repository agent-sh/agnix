--- Edit the text of an .agnix.toml.
-- @module agnix.toml
local M = {}

--- Return the last position of the token that starts at `i`. A string or a
--- comment is one token.
--- @return integer|nil last nil when a string has no end
local function token_end(s, i)
  local c = s:sub(i, i)
  if c == '#' then
    return (s:find('\n', i, true) or #s + 1) - 1
  elseif c ~= '"' and c ~= "'" then
    return i
  end
  local long = s:sub(i, i + 2) == c:rep(3)
  local close = long and c:rep(3) or c
  local at = i + #close
  while at <= #s do
    local char = s:sub(at, at)
    if char == '\\' and c == '"' then
      at = at + 2
    elseif char == '\n' and not long then
      return nil
    elseif s:sub(at, at + #close - 1) == close then
      at = at + #close - 1
      -- A long string can end with one or two quotes of its own.
      while long and s:sub(at + 1, at + 1) == c do
        at = at + 1
      end
      return at
    else
      at = at + 1
    end
  end
  return nil
end

--- Split TOML into statements: a table header or one `key = value`.
--- `name` is `[rules]`, `[[overrides]]` or a dotted key, without quotes and
--- spaces. `value` is where the value starts, nil for a header.
--- Raises an error on text that cannot be TOML.
--- @return table[] statements
local function statements_of(s)
  local invalid = 'it is not valid TOML'
  local statements, open, depth = {}, nil, 0
  local i = s:sub(1, 3) == '\239\187\191' and 4 or 1
  while i <= #s do
    local last = token_end(s, i) or error(invalid, 0)
    local token = s:sub(i, last)
    if token == '\n' and depth == 0 then
      open = nil
    end
    if not token:find('^[%s#]') then
      if not open then
        open = { name = '', first = i }
        statements[#statements + 1] = open
      end
      open.last = last
      if not open.value then
        if token == '=' then
          open.value = i + 1
        else
          open.name = open.name .. token:gsub('["\']', '')
        end
      end
      if token == '[' or token == '{' then
        depth = depth + 1
      elseif token == ']' or token == '}' then
        depth = depth - 1
      end
      if depth < 0 then
        error(invalid, 0)
      end
    end
    i = last + 1
  end
  for _, statement in ipairs(statements) do
    if not statement.value and statement.name:sub(1, 1) ~= '[' then
      error(invalid, 0)
    end
  end
  return depth == 0 and statements or error(invalid, 0)
end

--- Add a rule to `disabled_rules` of the `[rules]` table in the text of an
--- .agnix.toml. Raises an error when it cannot add the rule to this text.
--- @param content string
--- @param rule_id string
--- @return string|nil new_content nil when the project already disables the rule
function M.add_disabled_rule(content, rule_id)
  local eol = content:find('\r\n', 1, true) and '\r\n' or '\n'
  local function insert(at, text)
    return content:sub(1, at - 1) .. text .. content:sub(at)
  end

  -- `list` is the global list. The one of an [[overrides]] table is not.
  local header, list, dotted, inline
  local current = ''
  for _, statement in ipairs(statements_of(content)) do
    local name = statement.name
    if name:sub(1, 1) == '[' then
      current = name
      header = header or (name == '[rules]' and statement or nil)
    elseif current == '[rules]' and name == 'disabled_rules' then
      list = statement
    elseif current == '' and name == 'rules' then
      inline = true
    elseif current == '' and name:sub(1, 6) == 'rules.' then
      dotted = dotted or statement
      list = name == 'rules.disabled_rules' and statement or list
    end
  end

  if list then
    local tokens = {}
    local i = list.value
    while i <= list.last do
      local last = token_end(content, i)
      local token = content:sub(i, last)
      if not token:find('^[%s#]') then
        tokens[#tokens + 1] = { text = token, last = last }
      end
      i = last + 1
    end
    if not tokens[1] or tokens[1].text ~= '[' then
      error('disabled_rules is not a list', 0)
    end
    for _, token in ipairs(tokens) do
      if token.text == '"' .. rule_id .. '"' or token.text == "'" .. rule_id .. "'" then
        return nil
      end
    end
    -- At the front no comma and no comment can be in the way. A list with one
    -- rule on a line gets a line of its own.
    local front = tokens[1].last + 1
    local lead = content:match('^[ \t]*\r?\n[ \t]*()["\']', front)
    lead = lead and content:sub(front, lead - 1) or ''
    local comma = tokens[2].text == ']' and '' or lead ~= '' and ',' or ', '
    return insert(front, lead .. '"' .. rule_id .. '"' .. comma)
  end

  local entry = 'disabled_rules = ["' .. rule_id .. '"]' .. eol
  if header then
    local newline = content:find('\n', header.last, true)
    return newline and insert(newline + 1, entry) or content .. eol .. entry
  elseif inline then
    error('it has no [rules] table', 0)
  elseif dotted then
    return insert(dotted.first, 'rules.' .. entry)
  end
  local gap = content == '' and '' or content:sub(-1) == '\n' and eol or eol .. eol
  return content .. gap .. '[rules]' .. eol .. entry
end

return M
