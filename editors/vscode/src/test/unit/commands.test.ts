import * as assert from 'assert';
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
});
