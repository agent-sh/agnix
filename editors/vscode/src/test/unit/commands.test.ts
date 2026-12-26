import * as assert from 'assert';
import * as fs from 'fs';
import * as path from 'path';
import { FakeEditor } from './fakeEditor';

describe('extension commands', function () {
  let editor: FakeEditor;

  beforeEach(function () {
    if (process.platform === 'win32') {
      this.skip(); // The fake server is a shell script.
    }
    editor = new FakeEditor();
  });

  afterEach(() => editor?.dispose());

  it('starts the downloaded server and opens the documentation of a rule', async () => {
    const binary = editor.installDownloadedServer();
    await editor.activate();
    assert.deepStrictEqual(editor.started, [binary]);
    await editor.run('agnix.showRuleDoc', 'XML-001');
    assert.deepStrictEqual(editor.openedUrls, [
      'https://agent-sh.github.io/agnix/docs/rules/generated/xml-001',
    ]);
  });

  // The command palette passes no rule.
  describe('from the command palette', () => {
    beforeEach(async () => {
      editor.installDownloadedServer();
      await editor.activate();
      editor.fixes = [
        {
          title: 'Unclosed tag',
          rule: 'XML-001',
          edit: {
            range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } },
            newText: '',
          },
        },
      ];
    });

    it('Ignore Rule in Project never disables "undefined"', async () => {
      await editor.run('agnix.ignoreRule');
      const config = path.join(editor.workspace, '.agnix.toml');
      const written = fs.existsSync(config) ? fs.readFileSync(config, 'utf-8') : '';
      assert.ok(!written.includes('undefined'), `.agnix.toml is now:\n${written}`);
      assert.ok(!editor.shown.join().includes('undefined'), editor.shown.join(' | '));
      assert.ok(written.includes('disabled_rules = ["XML-001"]'), written);
    });

    it('Show Rule Documentation does not fail', async () => {
      await editor.run('agnix.showRuleDoc');
      assert.deepStrictEqual(editor.openedUrls, [
        'https://agent-sh.github.io/agnix/docs/rules/generated/xml-001',
      ]);
    });

    it('says so when the open file has no rule to pick', async () => {
      editor.fixes = [];
      await editor.run('agnix.ignoreRule');
      await editor.run('agnix.showRuleDoc');
      assert.strictEqual(editor.shown.length, 2, editor.shown.join(' | '));
      assert.ok(!fs.existsSync(path.join(editor.workspace, '.agnix.toml')));
      assert.deepStrictEqual(editor.openedUrls, []);
    });
  });
});
