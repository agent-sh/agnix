/**
 * agnix - Node.js API
 *
 * Programmatic access to the agnix linter.
 */

const { spawn, spawnSync } = require('child_process');
const path = require('path');
const os = require('os');

const binDir = path.join(__dirname, 'bin');
const binaryName = os.platform() === 'win32' ? 'agnix-binary.exe' : 'agnix-binary';
const binaryPath = path.join(binDir, binaryName);

/**
 * Exit code of a finished process. A process ended by a signal has none, so
 * report 128 plus the signal number, as shells do.
 */
function exitCodeOf(code, signal) {
  return code === null ? 128 + os.constants.signals[signal] : code;
}

/**
 * Run agnix synchronously and return the result.
 *
 * @param {string[]} args - Command line arguments
 * @param {object} options - Options passed to spawnSync
 * @returns {{ stdout: string, stderr: string, exitCode: number }}
 */
function runSync(args = [], options = {}) {
  const result = spawnSync(binaryPath, args, {
    encoding: 'utf-8',
    ...options,
  });

  if (result.error) {
    throw result.error;
  }

  return {
    stdout: result.stdout || '',
    stderr: result.stderr || '',
    exitCode: exitCodeOf(result.status, result.signal),
  };
}

/**
 * Run agnix asynchronously and return a promise.
 *
 * @param {string[]} args - Command line arguments
 * @param {object} options - Options passed to spawn
 * @returns {Promise<{ stdout: string, stderr: string, exitCode: number }>}
 */
function run(args = [], options = {}) {
  return new Promise((resolve, reject) => {
    const child = spawn(binaryPath, args, options);
    let stdout = '';
    let stderr = '';

    if (child.stdout) {
      child.stdout.on('data', (data) => {
        stdout += data.toString();
      });
    }

    if (child.stderr) {
      child.stderr.on('data', (data) => {
        stderr += data.toString();
      });
    }

    child.on('error', reject);

    child.on('close', (code, signal) => {
      resolve({
        stdout,
        stderr,
        exitCode: exitCodeOf(code, signal),
      });
    });
  });
}

/**
 * Lint files and return the parsed report.
 *
 * Rejects when agnix printed no report, which is what a rejected argument, a
 * missing path or a broken config looks like. An empty report there would read
 * as a clean lint. The error has agnix's exit code in `exitCode`. Findings do
 * not reject: read them from the result.
 *
 * @param {string} target - Path to file or directory to lint
 * @param {object} options - Lint options
 * @param {string} options.target - Target tool (claude-code, cursor, etc.)
 * @param {string} options.format - Report format: json (default) or sarif
 * @returns {Promise<object>} - Parsed JSON or SARIF report
 */
async function lint(target, options = {}) {
  const args = ['--format', options.format || 'json'];

  if (options.target) {
    args.push('--target', options.target);
  }

  args.push(target);

  const result = await run(args);

  try {
    return JSON.parse(result.stdout);
  } catch {
    const reason = result.stderr.trim();
    const error = new Error(
      `agnix exited ${result.exitCode} without JSON output${reason ? `: ${reason}` : ''}`
    );
    error.exitCode = result.exitCode;
    throw error;
  }
}

/**
 * Get agnix version.
 *
 * @returns {string} - Version string
 */
function version() {
  const result = runSync(['--version']);
  return result.stdout.trim();
}

module.exports = {
  run,
  runSync,
  lint,
  version,
  binaryPath,
};
