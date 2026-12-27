import * as assert from 'assert';
import * as fs from 'fs';
import * as path from 'path';
import { FakeEditor, type FixEdit, type ServerFix } from './fakeEditor';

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

  it('sends null when a workspace clears a pin of the user', async () => {
    const pins = { locale: 'es', 'versions.cursor': '1.7.0', 'specs.mcpProtocol': '2025-06-18' };
    Object.assign(editor.settings, pins);
    for (const key of Object.keys(pins)) {
      editor.workspaceSettings[key] = null;
    }
    editor.installDownloadedServer();
    await editor.activate();
    assert.deepStrictEqual(editor.sentSettings, {
      locale: null,
      versions: { cursor: null },
      specs: { mcp_protocol: null },
    });
  });

  it('Validate Current File asks the server to validate', async () => {
    editor.installDownloadedServer();
    await editor.activate();
    editor.text = '# Rules\n';
    editor.sent.length = 0;
    await editor.run('agnix.validateFile');
    assert.notDeepStrictEqual(
      editor.sent,
      [],
      `the server gets nothing, and the user is told: ${editor.shown.join(' | ')}`
    );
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

    it('Ignore Rule in Project says that the list replaces the one of an extended config', async () => {
      const config = path.join(editor.workspace, '.agnix.toml');
      for (const [content, told] of [
        ['[rules]\n', false],
        ['extend = "../base.agnix.toml"\n', true],
      ] as const) {
        fs.writeFileSync(config, content);
        editor.shown.length = 0;
        await editor.run('agnix.ignoreRule');
        const shown = editor.shown.join(' | ');
        assert.ok(shown.includes('XML-001 disabled'), shown);
        assert.strictEqual(shown.includes('of the config it extends'), told, shown);
      }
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

  describe('agnix.lspPath', () => {
    it('wins over the downloaded server', async () => {
      editor.installDownloadedServer();
      const own = editor.installServer(path.join(editor.root, 'own'), editor.version);
      editor.settings.lspPath = own;
      await editor.activate();
      assert.deepStrictEqual(editor.started, [own]);
    });

    it('is used when no server can be downloaded', async () => {
      const own = editor.installServer(path.join(editor.root, 'own'), '1.2.2');
      editor.settings.lspPath = own;
      await editor.activate();
      assert.deepStrictEqual(
        editor.started,
        [own],
        `the user is told: ${editor.shown.join(' | ')}`
      );
    });

    it('comes with a message when its version differs', async () => {
      editor.installDownloadedServer();
      const own = editor.installServer(path.join(editor.root, 'own'), editor.version);
      editor.settings.lspPath = own;
      await editor.activate();
      assert.strictEqual(editor.shown.join(' | '), '');

      editor.installServer(path.join(editor.root, 'own'), '1.2.2');
      await editor.run('agnix.restart');
      await editor.run('agnix.restart');
      assert.deepStrictEqual(editor.started, [own, own, own]);
      assert.strictEqual(editor.shown.length, 1, editor.shown.join(' | '));
      for (const part of [own, '1.2.2', editor.version]) {
        assert.ok(editor.shown[0].includes(part), editor.shown[0]);
      }
    });

    it('starts the program it checked when the path is relative', async () => {
      const own = editor.installServer(path.join(editor.root, 'own'), editor.version);
      // The language client starts a server in the workspace folder, where a
      // relative path can name another program.
      editor.settings.lspPath = path.relative(process.cwd(), own);
      await editor.activate();
      assert.deepStrictEqual(editor.started, [own]);
    });

    it('gives way to the downloaded server when there is no such program', async () => {
      const downloaded = editor.installDownloadedServer();
      editor.settings.lspPath = path.join(editor.root, 'missing', 'agnix-lsp');
      await editor.activate();
      assert.deepStrictEqual(editor.started, [downloaded]);
      assert.ok(editor.shown.join().includes('missing'), editor.shown.join(' | '));
    });

    it('gives way to the downloaded server when it is a folder', async () => {
      const downloaded = editor.installDownloadedServer();
      editor.settings.lspPath = path.join(editor.root, 'project');
      await editor.activate();
      assert.deepStrictEqual(editor.started, [downloaded]);
      assert.ok(editor.shown.join().includes('not a program'), editor.shown.join(' | '));
    });
  });

  // VS Code hands an extension code actions without their diagnostics, so a
  // command that looks for agnix diagnostics on them finds none.
  describe('fixes', () => {
    const removeLine = (line: number): FixEdit => ({
      range: { start: { line, character: 0 }, end: { line: line + 1, character: 0 } },
      newText: '',
    });
    const quickFix = (title: string, line: number): ServerFix => ({
      title,
      rule: 'CUR-005',
      edit: removeLine(line),
    });
    const rule = '---\ndescription: TS rules\nfoo: 1\nbar: 2\nglobs: "**/*.ts"\n---\n';

    beforeEach(async () => {
      editor.installDownloadedServer();
      await editor.activate();
      editor.text = rule;
      editor.fixes = [quickFix('Remove foo', 2), quickFix('Remove bar', 3)];
      // One edit for the text above. Applied one after the other, the second
      // fix would remove `globs`.
      editor.fixAll = [
        { kind: 'source.agnix.fixAllSafe', edits: [removeLine(2)], data: { safe: 1, review: 0 } },
        {
          kind: 'source.agnix.fixAllUnsafe',
          edits: [removeLine(2), removeLine(3)],
          data: { safe: 1, review: 1 },
        },
      ];
    });

    const lastMessage = () => editor.shown[editor.shown.length - 1];

    it('applies the edit of the server for all fixes', async () => {
      await editor.run('agnix.fixAll');
      assert.strictEqual(editor.text, rule.replace('foo: 1\nbar: 2\n', ''));
      assert.strictEqual(lastMessage(), 'Applied 2 agnix fixes (1 safe, 1 review)');
    });

    it('applies the edit of the server for the safe fixes', async () => {
      await editor.run('agnix.fixAllSafe');
      assert.strictEqual(editor.text, rule.replace('foo: 1\n', ''));
      assert.strictEqual(lastMessage(), 'Applied 1 safe agnix fix (1 review fix skipped)');
    });

    it('says so when there are only fixes to review', async () => {
      editor.fixAll = [
        { kind: 'source.agnix.fixAllUnsafe', edits: [removeLine(2)], data: { safe: 0, review: 1 } },
      ];
      await editor.run('agnix.fixAllSafe');
      assert.strictEqual(editor.text, rule);
      assert.match(lastMessage(), /^No safe fixes available \(1 review fix available\)/);
    });

    it('applies all fixes from the preview', async () => {
      editor.pick = /Apply All Fixes/;
      await editor.run('agnix.previewFixes');
      assert.strictEqual(editor.text, rule.replace('foo: 1\nbar: 2\n', ''));
      editor.text = rule;
      editor.pick = /Apply All Safe Fixes/;
      await editor.run('agnix.previewFixes');
      assert.strictEqual(editor.text, rule.replace('foo: 1\n', ''));
    });

    it('applies one fix from the preview', async () => {
      editor.pick = /Remove bar/;
      editor.press = 'Apply Fix';
      await editor.run('agnix.previewFixes');
      assert.strictEqual(editor.text, rule.replace('bar: 2\n', ''));
      assert.strictEqual(lastMessage(), 'Fix applied');
    });

    it('never says a fix was applied when VS Code refused the edit', async () => {
      editor.readOnly = true;
      editor.press = 'Apply Fix';
      for (const command of ['agnix.fixAll', 'agnix.fixAllSafe', 'agnix.previewFixes']) {
        editor.pick = /Remove bar/;
        await editor.run(command);
        assert.strictEqual(lastMessage(), 'No agnix fix was applied: VS Code refused the edit.', command);
      }
      assert.strictEqual(editor.text, rule);
    });

    it('applies nothing to a text the server did not see', async () => {
      editor.whileWaiting = () => {
        editor.text = `new line\n${rule}`;
      };
      await editor.run('agnix.fixAll');
      assert.strictEqual(editor.text, `new line\n${rule}`);
      assert.match(lastMessage(), /^No agnix fix was applied, because the file changed/);
    });

    // The server handles a request while the last change is still on its way.
    it('applies nothing that is for an older version of the file', async () => {
      editor.serverVersion = 1;
      editor.press = 'Apply Fix';
      for (const command of ['agnix.fixAll', 'agnix.fixAllSafe', 'agnix.previewFixes']) {
        editor.pick = /Remove bar/;
        editor.text = `new line\n${rule}`;
        await editor.run(command);
        assert.strictEqual(editor.text, `new line\n${rule}`, command);
        assert.match(lastMessage(), /^No agnix fix was applied, because the file changed/, command);
      }
    });

    // VS Code applies these itself, from the light bulb and on save.
    it('applies a provided quick fix only to the version it is for', async () => {
      const [action] = await editor.provideActions();
      editor.text = `new line\n${rule}`;
      await editor.apply(action);
      assert.strictEqual(editor.text, `new line\n${rule}`);
    });

    it('fixes on save what another linter left', async () => {
      const kind = 'source.fixAll.agnix';
      const fix = (line: number) => [{ kind, edits: [removeLine(line)], data: { safe: 1, review: 0 } }];
      editor.fixAll = fix(2);
      const [action] = await editor.provideActions(kind);
      editor.text = `new line\n${rule}`;
      editor.fixAll = fix(3);
      await editor.apply(action);
      assert.strictEqual(editor.text, `new line\n${rule.replace('foo: 1\n', '')}`);
    });

    it('applies nothing on save when the user types meanwhile', async () => {
      const kind = 'source.fixAll.agnix';
      editor.fixAll = [{ kind, edits: [removeLine(2)], data: { safe: 1, review: 0 } }];
      const [action] = await editor.provideActions(kind);
      editor.text = `one\n${rule}`;
      editor.whileWaiting = () => (editor.text = `two\n${rule}`);
      await editor.apply(action);
      assert.strictEqual(editor.text, `two\n${rule}`);
    });

    it('applies nothing from a preview of a file that was closed and changed', async () => {
      editor.pick = /Remove bar/;
      editor.press = 'Apply Fix';
      editor.reopenedAs = `new line\n${rule}`;
      await editor.run('agnix.previewFixes');
      assert.strictEqual(editor.text, rule);
      assert.match(lastMessage(), /^No agnix fix was applied, because the file changed/);
    });

    it('applies a provided quick fix', async () => {
      const actions = await editor.provideActions();
      await editor.apply(actions[editor.fixes.findIndex((fix) => /bar/.test(fix.title))]);
      assert.strictEqual(editor.text, rule.replace('bar: 2\n', ''));
    });

    it('asks for a newer server when this one has single fixes only', async () => {
      editor.oldServer = true;
      await editor.run('agnix.fixAll');
      assert.strictEqual(editor.text, rule);
      assert.match(lastMessage(), /^This version of agnix-lsp cannot fix a whole file/);
      editor.pick = /Remove bar/;
      editor.press = 'Apply Fix';
      await editor.run('agnix.previewFixes');
      assert.strictEqual(editor.text, rule.replace('bar: 2\n', ''));
    });
  });
});
