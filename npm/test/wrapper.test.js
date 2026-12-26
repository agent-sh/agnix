#!/usr/bin/env node

/**
 * Tests for how the npm wrapper reports a binary that fails.
 *
 * Each test copies the wrapper into a temp directory and puts a stub in place
 * of the agnix binary, so no download or build is needed.
 */

const assert = require('assert');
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
      });
    });
  }

  console.log(`\nResults: ${passed} passed, ${failed} failed`);
  process.exitCode = failed > 0 ? 1 : 0;
})();
