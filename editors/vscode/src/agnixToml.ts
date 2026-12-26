/** One table header or one `key = value` of a TOML file. */
interface Statement {
  /** `[rules]`, `[[overrides]]` or a dotted key, without quotes and spaces. */
  name: string;
  start: number;
  end: number;
  /** Where the value starts, or -1 for a table header. */
  value: number;
}

const TOKEN =
  /"""(?:\\[\s\S]|[^\\])*?"{3,5}|'''[\s\S]*?'{3,5}|"(?:\\.|[^"\\\n])*"|'[^'\n]*'|#[^\n]*|\s|[^\s"'#[\]{}=]+|[\s\S]/g;

const isBlank = (token: string) => /^(?:\s|#)/.test(token);

/** Split TOML into statements. Throws on text that cannot be TOML. */
function statementsOf(content: string): Statement[] {
  const statements: Statement[] = [];
  let open: Statement | undefined;
  let depth = 0;
  for (const match of content.matchAll(TOKEN)) {
    const token = match[0];
    if (token === '\n' && depth === 0) {
      open = undefined;
    }
    if (isBlank(token)) {
      continue;
    }
    if (!open) {
      open = { name: '', start: match.index, end: 0, value: -1 };
      statements.push(open);
    }
    open.end = match.index + token.length;
    if (open.value < 0) {
      if (token === '=') {
        open.value = open.end;
      } else {
        open.name += token.replace(/["']/g, '');
      }
    }
    depth += '[{'.includes(token) ? 1 : ']}'.includes(token) ? -1 : 0;
    if (depth < 0 || token === '"' || token === "'") {
      depth = -1;
      break;
    }
  }
  if (depth !== 0 || statements.some((s) => s.value < 0 && !s.name.startsWith('['))) {
    throw new Error('it is not valid TOML');
  }
  return statements;
}

/**
 * Add a rule to `disabled_rules` of the `[rules]` table in the text of an
 * `.agnix.toml`. Returns the new text, or `null` when the project already
 * disables the rule. Throws when it cannot add the rule to this text.
 */
export function addDisabledRule(content: string, ruleId: string): string | null {
  const eol = content.includes('\r\n') ? '\r\n' : '\n';
  const insert = (at: number, text: string) => content.slice(0, at) + text + content.slice(at);

  const statements = statementsOf(content);
  const isHeader = (statement: Statement) => statement.name.startsWith('[');
  /** The keys up to the next table header. */
  const keysFrom = (from: number) => {
    const next = statements.findIndex((s, i) => i >= from && isHeader(s));
    return statements.slice(from, next < 0 ? undefined : next);
  };
  const root = keysFrom(0);
  const table = statements.findIndex((s) => s.name === '[rules]');
  const list =
    root.find((s) => s.name === 'rules.disabled_rules') ??
    (table < 0 ? [] : keysFrom(table + 1)).find((s) => s.name === 'disabled_rules');

  if (list) {
    const tokens = (content.slice(list.value, list.end).match(TOKEN) ?? []).filter(
      (token) => !isBlank(token)
    );
    if (tokens[0] !== '[') {
      throw new Error('disabled_rules is not a list');
    }
    if (tokens.some((token) => /^["']/.test(token) && token.slice(1, -1) === ruleId)) {
      return null;
    }
    // At the front no comma and no comment can be in the way. A list with one
    // rule on a line gets a line of its own.
    const front = content.indexOf('[', list.value) + 1;
    const lead = /^[ \t]*\r?\n[ \t]*(?=["'])/.exec(content.slice(front))?.[0] ?? '';
    const comma = tokens[1] === ']' ? '' : lead ? ',' : ', ';
    return insert(front, `${lead}"${ruleId}"${comma}`);
  }

  const entry = `disabled_rules = ["${ruleId}"]${eol}`;
  if (table >= 0) {
    const newline = content.indexOf('\n', statements[table].end);
    return newline < 0 ? `${content}${eol}${entry}` : insert(newline + 1, entry);
  }
  if (root.some((s) => s.name === 'rules')) {
    throw new Error('it has no [rules] table');
  }
  const dotted = root.find((s) => s.name.startsWith('rules.'));
  if (dotted) {
    return insert(dotted.start, `rules.${entry}`);
  }
  const gap = content === '' ? '' : content.endsWith('\n') ? eol : eol + eol;
  return `${content}${gap}[rules]${eol}${entry}`;
}
