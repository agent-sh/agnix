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
});
