import * as assert from 'assert';
import { addDisabledRule } from '../../agnixToml';

/**
 * Read `disabled_rules` of the `[rules]` table. It knows only the TOML the
 * configs below use, and throws where a TOML parser would.
 */
function projectDisabledRules(toml: string): string[] | undefined {
  let rest = toml.replace(/("[^"\n]*")|#[^\n]*/g, (_match, text) => text ?? '').trim();
  let table: Record<string, string> = {};
  let rules = table;
  while (rest !== '') {
    const header = /^\[{1,2}(\w+)\]{1,2}[ \t]*(?:\n\s*|$)/.exec(rest);
    const entry = /^(\w+)\s*=\s*(\[[^\]]*\]|"[^"\n]*"|\w+)[ \t]*(?:\n\s*|$)/.exec(rest);
    if (header) {
      table = {};
      rules = header[1] === 'rules' ? table : rules;
    } else if (entry) {
      assert.ok(!(entry[1] in table), `duplicate key: ${entry[1]}`);
      table[entry[1]] = entry[2];
    } else {
      throw new Error(`not valid TOML: ${rest.split('\n')[0]}`);
    }
    rest = rest.slice((header ?? entry)![0].length);
  }
  const list = rules.disabled_rules;
  if (list === undefined) {
    return undefined;
  }
  assert.ok(/^\[\s*("[^"]*"\s*(,\s*"[^"]*"\s*)*,?\s*)?\]$/.test(list), `not a list: ${list}`);
  return Array.from(list.matchAll(/"([^"]*)"/g), (match) => match[1]);
}

describe('addDisabledRule', () => {
  const override = '\n[[overrides]]\npaths = ["docs/**"]\n';
  const cases: [string, string, string[]][] = [
    ['nothing in it', '', []],
    ['an empty list', '[rules]\ndisabled_rules = []\n', []],
    ['a list on one line', '[rules]\ndisabled_rules = ["AS-001"]\n', ['AS-001']],
    ['a [rules] table without the list', '[rules]\nskills = true\n\n[files]\nexclude = []\n', []],
    [
      'a list over several lines',
      '[rules]\ndisabled_rules = [\n  "AS-001",\n  "AS-002",\n]\n',
      ['AS-001', 'AS-002'],
    ],
    [
      'a comment after the last entry',
      '[rules]\ndisabled_rules = [\n  "AS-001",  # not needed here\n  "AS-002"   # same\n]\n',
      ['AS-001', 'AS-002'],
    ],
    ['no spaces around the equals sign', '[rules]\ndisabled_rules=["AS-001"]\n', ['AS-001']],
    ['a commented-out list', '[rules]\n# disabled_rules = ["AS-001"]\nskills = true\n', []],
    [
      'another rule disabled for some paths',
      `[rules]\nskills = true\n${override}disabled_rules = ["AS-001"]\n`,
      [],
    ],
    [
      'the same rule disabled for some paths',
      `[rules]\nskills = true\n${override}disabled_rules = ["XP-004"]\n`,
      [],
    ],
  ];
  for (const [name, before, kept] of cases) {
    it(`disables the rule in a file with ${name}`, () => {
      assert.deepStrictEqual(projectDisabledRules(before) ?? [], kept, 'the reader is wrong');
      const after = addDisabledRule(before, 'XP-004');
      assert.ok(after !== null, 'reported as already disabled');
      let disabled: string[] | undefined;
      try {
        disabled = projectDisabledRules(after);
      } catch (error) {
        assert.fail(`${(error as Error).message}\nin:\n${after}`);
      }
      assert.deepStrictEqual([...(disabled ?? [])].sort(), [...kept, 'XP-004'], `in:\n${after}`);
    });
  }

  it('says when the project already disables the rule', () => {
    assert.strictEqual(addDisabledRule('[rules]\ndisabled_rules = ["XP-004"]\n', 'XP-004'), null);
  });

  // Shapes the reader above does not know.
  const texts: [string, string, string][] = [
    [
      'keeps one rule on a line',
      '[rules]\ndisabled_rules = [\n  "AS-001", # why\n]\n',
      '[rules]\ndisabled_rules = [\n  "XP-004",\n  "AS-001", # why\n]\n',
    ],
    ['keeps Windows line ends', '[rules]\r\n', '[rules]\r\ndisabled_rules = ["XP-004"]\r\n'],
    ['reads a header with spaces', '[ "rules" ]', '[ "rules" ]\ndisabled_rules = ["XP-004"]\n'],
    [
      'reads dotted keys',
      'rules.skills = true\n[files]\n',
      'rules.disabled_rules = ["XP-004"]\nrules.skills = true\n[files]\n',
    ],
    [
      'does not take a string for a header',
      '[files]\nexclude = [\n  \'[rules]\',\n]\n',
      '[files]\nexclude = [\n  \'[rules]\',\n]\n\n[rules]\ndisabled_rules = ["XP-004"]\n',
    ],
  ];
  for (const [name, before, after] of texts) {
    it(name, () => assert.strictEqual(addDisabledRule(before, 'XP-004'), after));
  }

  it('refuses a file it cannot edit', () => {
    for (const before of [
      'rules = { skills = true }\n',
      '[rules]\ndisabled_rules = "AS-001"\n',
      '[rules]\ndisabled_rules = ["AS-001"\n',
      '[rules]\nskills = "true\n',
      'skills\n',
    ]) {
      assert.throws(() => addDisabledRule(before, 'XP-004'), before);
    }
  });
});
