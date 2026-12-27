import * as assert from 'assert';
import * as fs from 'fs';
import * as path from 'path';

// Compiled to out/src/test/unit/, four levels below editors/vscode/.
const PACKAGE_ROOT = path.resolve(__dirname, '..', '..', '..', '..');

interface Keybinding {
  command: string;
  key: string;
  mac?: string;
}

const keybindings: Keybinding[] = JSON.parse(
  fs.readFileSync(path.join(PACKAGE_ROOT, 'package.json'), 'utf8')
).contributes.keybindings;

describe('Contributed keybindings', () => {
  // A chord takes its first stroke from every command bound to that stroke
  // alone, so "ctrl+shift+p ctrl+shift+f" left the Command Palette dead.
  it('leaves the Command Palette shortcut alone, also as the start of a chord', () => {
    for (const { command, key, mac } of keybindings) {
      for (const binding of [key, mac ?? key]) {
        const firstStroke = binding.split(' ')[0];
        assert.ok(
          !['ctrl+shift+p', 'cmd+shift+p', 'f1'].includes(firstStroke),
          `${command} is bound to ${binding}`
        );
      }
    }
  });
});
