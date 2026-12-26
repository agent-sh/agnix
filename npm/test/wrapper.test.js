#!/usr/bin/env node

/**
 * Tests for how the npm wrapper reports a binary that fails.
 *
 * Each test copies the wrapper into a temp directory and puts a stub in place
 * of the agnix binary, so no download or build is needed.
 */

const assert = require('assert');
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

const packageDir = path.join(__dirname, '..');

let passed = 0;
let failed = 0;

async function test(name, fn) {
  try {
    await fn();
    console.log(`  PASS: ${name}`);
    passed++;
  } catch (err) {
    console.log(`  FAIL: ${name}`);
    console.log(`        ${err.message}`);
    failed++;
  }
}

/** Run fn with the path of a wrapper copy whose binary is the shell script. */
async function withStub(script, fn) {
  const tempDir = fs.mkdtempSync(path.join(os.tmpdir(), 'agnix-wrapper-test-'));
  try {
    fs.mkdirSync(path.join(tempDir, 'bin'));
    for (const file of ['index.js', 'bin/agnix']) {
      fs.copyFileSync(path.join(packageDir, file), path.join(tempDir, file));
    }
    const stub = path.join(tempDir, 'bin', 'agnix-binary');
    fs.writeFileSync(stub, `#!/bin/sh\n${script}\n`, { mode: 0o755 });
    await fn(tempDir);
  } finally {
    fs.rmSync(tempDir, { recursive: true, force: true });
  }
}

(async () => {
  console.log('agnix npm wrapper tests\n');

  if (os.platform() === 'win32') {
    console.log('  SKIP: the stub binary is a shell script');
    return;
  }

  await test('lint() returns the report of a run that found errors', async () => {
    const report = { files_checked: 1, diagnostics: [], summary: { errors: 2, warnings: 0 } };
    await withStub(`echo '${JSON.stringify(report)}'; exit 1`, async (dir) => {
      assert.deepStrictEqual(await require(dir).lint('CLAUDE.md'), report);
    });
  });

  for (const [options, expected] of [
    [{}, 'json'],
    [{ format: 'json' }, 'json'],
    [{ format: 'sarif' }, 'sarif'],
  ]) {
    await test(`lint() with ${JSON.stringify(options)} asks agnix for ${expected}`, async () => {
      // The stub reports the arguments it was called with.
      await withStub(`printf '{"args":"%s"}' "$*"`, async (dir) => {
        const { args } = await require(dir).lint('CLAUDE.md', options);
        assert.strictEqual(args, `--format ${expected} CLAUDE.md`);
      });
    });
  }

  // agnix exits 2 with an empty stdout when it rejects an argument, and 1 when
  // the path does not exist. The Python package raises AgnixError for both.
  for (const [exitCode, message] of [
    [2, "error: invalid value 'ClaudeCode' for '--target <TARGET>'"],
    [1, 'Error: Validation root not found: missing.md'],
  ]) {
    await test(`lint() fails when agnix exits ${exitCode} without a report`, async () => {
      await withStub(`echo "${message}" >&2; exit ${exitCode}`, async (dir) => {
        const outcome = await require(dir)
          .lint('missing.md', { target: 'ClaudeCode' })
          .catch((err) => err);
        assert.ok(
          outcome instanceof Error,
          `nothing was linted, but lint() returned ${JSON.stringify(outcome)}`
        );
        assert.ok(
          outcome.message.includes(message),
          `the error must carry the reason, got: ${outcome.message}`
        );
        assert.strictEqual(outcome.exitCode, exitCode, 'the error must carry the exit code');
      });
    });
  }

  // An exit status is null when a signal ended the process: out of memory, an
  // abort, a cancelled job. Nothing was checked, so that is not a success.
  for (const [ending, script, ok] of [
    ['exits 0', 'exit 0', (code) => code === 0],
    ['exits 1', 'exit 1', (code) => code === 1],
    ['is killed', 'kill -9 $$', (code) => Boolean(code)],
  ]) {
    await test(`the agnix command and run() agree when the binary ${ending}`, async () => {
      await withStub(script, async (dir) => {
        const command = spawnSync(process.execPath, [path.join(dir, 'bin', 'agnix'), '.']);
        const codes = {
          command: command.signal || command.status,
          runSync: require(dir).runSync(['.']).exitCode,
          run: (await require(dir).run(['.'])).exitCode,
        };
        const wrong = Object.entries(codes).filter(([, code]) => !ok(code));
        assert.deepStrictEqual(wrong, [], `the binary ${ending}, exit codes: ${JSON.stringify(codes)}`);
      });
    });
  }

  console.log(`\nResults: ${passed} passed, ${failed} failed`);
  process.exitCode = failed > 0 ? 1 : 0;
})();
