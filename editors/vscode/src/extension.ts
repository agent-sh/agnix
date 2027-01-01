import * as vscode from 'vscode';
import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';
import { exec, spawn } from 'child_process';
import { promisify } from 'util';
import type { CodeAction, Command } from 'vscode-languageclient/node';
import {
  LanguageClient,
  LanguageClientOptions,
  ServerOptions,
  TransportKind,
} from 'vscode-languageclient/node';
import { downloadFile } from './download-file';
import { ClientLifecycleController } from './clientLifecycle';
import {
  readVersionMarker,
  writeVersionMarker,
  isDownloadedBinary,
  buildReleaseUrl,
  parseLspVersionOutput,
} from './version-check';
import { verifySha256File } from './checksum';
import { getPlatformInfo } from './platform';
import { AGNIX_DOCUMENT_SELECTOR, AGNIX_WATCH_PATTERNS } from './filePatterns';
import { addDisabledRule } from './agnixToml';

const execAsync = promisify(exec);

/**
 * Run a command with explicit argv (no shell), returning a promise that
 * resolves on exit code 0 and rejects with stderr/exit code otherwise.
 *
 * This avoids shell-injection risks from interpolated paths (e.g. a single
 * quote in the user's home directory path would break shell quoting).
 */
function spawnAsync(
  command: string,
  args: string[],
  options: { timeout?: number; env?: NodeJS.ProcessEnv } = {}
): Promise<{ stdout: string; stderr: string }> {
  return new Promise((resolve, reject) => {
    const child = spawn(command, args, {
      shell: false,
      env: options.env ?? process.env,
    });
    let stdout = '';
    let stderr = '';
    let timedOut = false;

    const timer = options.timeout
      ? setTimeout(() => {
          timedOut = true;
          child.kill();
        }, options.timeout)
      : null;

    child.stdout?.on('data', (d) => {
      stdout += d.toString();
    });
    child.stderr?.on('data', (d) => {
      stderr += d.toString();
    });
    child.on('error', (err) => {
      if (timer) {
        clearTimeout(timer);
      }
      reject(err);
    });
    child.on('close', (code) => {
      if (timer) {
        clearTimeout(timer);
      }
      if (timedOut) {
        reject(new Error(`Command timed out: ${command}`));
      } else if (code === 0) {
        resolve({ stdout, stderr });
      } else {
        reject(
          new Error(
            `Command failed (${command}, exit ${code}): ${stderr || stdout}`
          )
        );
      }
    });
  });
}

let client: LanguageClient | undefined;
let lifecycleController: ClientLifecycleController<LanguageClient> | undefined;
let statusBarItem: vscode.StatusBarItem;
let outputChannel: vscode.OutputChannel;
let codeLensProvider: AgnixCodeLensProvider | undefined;
let diagnosticsTreeProvider: AgnixDiagnosticsTreeProvider | undefined;
let extensionContext: vscode.ExtensionContext;

const GITHUB_REPO = 'agent-sh/agnix';

/**
 * LSP configuration structure sent to the language server.
 *
 * Maps VS Code settings to the Rust LintConfig structure.
 * Uses snake_case for Rust compatibility.
 */
interface LspConfig {
  severity?: string;
  target?: string;
  tools?: string[];
  locale?: string | null;
  rules?: {
    pi?: boolean;
    antigravity?: boolean;
    grok_code?: boolean;
    omp?: boolean;
    skills?: boolean;
    hooks?: boolean;
    agents?: boolean;
    memory?: boolean;
    plugins?: boolean;
    xml?: boolean;
    mcp?: boolean;
    imports?: boolean;
    cross_platform?: boolean;
    agents_md?: boolean;
    copilot?: boolean;
    cursor?: boolean;
    prompt_engineering?: boolean;
    disabled_rules?: string[];
  };
  versions?: {
    pi?: string | null;
    antigravity?: string | null;
    grok_code?: string | null;
    omp?: string | null;
    claude_code?: string | null;
    codex?: string | null;
    cursor?: string | null;
    copilot?: string | null;
  };
  specs?: {
    mcp_protocol?: string | null;
    agent_skills_spec?: string | null;
    agents_md_spec?: string | null;
  };
  files?: {
    include_as_memory?: string[];
    include_as_generic?: string[];
    exclude?: string[];
  };
}

/**
 * Build LSP configuration from VS Code settings.
 *
 * Reads all agnix.* settings and maps them to the Rust LintConfig structure.
 * Handles the camelCase to snake_case conversion for Rust compatibility.
 *
 * @returns LspConfig object ready to send to the LSP server
 */
export function buildLspConfig(): LspConfig {
  const config = vscode.workspace.getConfiguration('agnix');

  // Helper to get user-set value (not schema default)
  const getUserValue = <T>(key: string): T | undefined => {
    const inspected = config.inspect<T>(key);
    if (!inspected) return undefined;
    // Priority: workspaceFolder > workspace > global > undefined (skip defaults)
    return [inspected.workspaceFolderValue, inspected.workspaceValue, inspected.globalValue].find((value) => value !== undefined);
  };

  const result: LspConfig = {};

  // Only include fields explicitly set by user (preserves .agnix.toml defaults)
  const severity = getUserValue<string>('severity');
  if (severity !== undefined) result.severity = severity;

  const target = getUserValue<string>('target');
  if (target !== undefined) result.target = target;

  const tools = getUserValue<string[]>('tools');
  if (tools !== undefined) result.tools = tools;

  // Locale - null is valid (reverts to auto-detection)
  const locale = getUserValue<string | null>('locale');
  if (locale !== undefined) result.locale = locale;

  // Rules - only include if user set them
  const rulesObj: any = {};
  let hasRules = false;

  const addRule = (key: string, field: string) => {
    const value = getUserValue<boolean>(key);
    if (value !== undefined) {
      rulesObj[field] = value;
      hasRules = true;
    }
  };

  addRule('rules.skills', 'skills');
  addRule('rules.hooks', 'hooks');
  addRule('rules.agents', 'agents');
  addRule('rules.memory', 'memory');
  addRule('rules.plugins', 'plugins');
  addRule('rules.xml', 'xml');
  addRule('rules.mcp', 'mcp');
  addRule('rules.imports', 'imports');
  addRule('rules.crossPlatform', 'cross_platform');
  addRule('rules.agentsMd', 'agents_md');
  addRule('rules.copilot', 'copilot');
  addRule('rules.cursor', 'cursor');
  addRule('rules.promptEngineering', 'prompt_engineering');
  addRule('rules.pi', 'pi');
  addRule('rules.antigravity', 'antigravity');
  addRule('rules.grokCode', 'grok_code');
  addRule('rules.omp', 'omp');

  const disabledRules = getUserValue<string[]>('rules.disabledRules');
  if (disabledRules !== undefined) {
    rulesObj.disabled_rules = disabledRules;
    hasRules = true;
  }

  if (hasRules) result.rules = rulesObj;

  // Versions - support explicit null to clear pins
  const versionsObj: any = {};
  let hasVersions = false;

  const addVersion = (key: string, field: string) => {
    const value = getUserValue<string | null>(key);
    if (value !== undefined) {
      versionsObj[field] = value; // null is valid (clears pin)
      hasVersions = true;
    }
  };

  addVersion('versions.claudeCode', 'claude_code');
  addVersion('versions.pi', 'pi');
  addVersion('versions.antigravity', 'antigravity');
  addVersion('versions.grokCode', 'grok_code');
  addVersion('versions.omp', 'omp');
  addVersion('versions.codex', 'codex');
  addVersion('versions.cursor', 'cursor');
  addVersion('versions.copilot', 'copilot');

  if (hasVersions) result.versions = versionsObj;

  // Specs - support explicit null to clear pins
  const specsObj: any = {};
  let hasSpecs = false;

  const addSpec = (key: string, field: string) => {
    const value = getUserValue<string | null>(key);
    if (value !== undefined) {
      specsObj[field] = value; // null is valid (clears pin)
      hasSpecs = true;
    }
  };

  addSpec('specs.mcpProtocol', 'mcp_protocol');
  addSpec('specs.agentSkills', 'agent_skills_spec');
  addSpec('specs.agentsMd', 'agents_md_spec');

  if (hasSpecs) result.specs = specsObj;

  // Files config
  const filesObj: any = {};
  let hasFiles = false;

  const addFileList = (key: string, field: string) => {
    const value = getUserValue<string[]>(key);
    if (value !== undefined) {
      filesObj[field] = value;
      hasFiles = true;
    }
  };

  addFileList('files.includeAsMemory', 'include_as_memory');
  addFileList('files.includeAsGeneric', 'include_as_generic');
  addFileList('files.exclude', 'exclude');

  if (hasFiles) result.files = filesObj;

  return result;
}

const AGNIX_RULE_RE = /^(AS|CC|PE|MCP|AGM|COP|CUR|XML|XP)-/;

function isAgnixDiagnostic(diagnostic: vscode.Diagnostic): boolean {
  const code = getDiagCode(diagnostic);
  return diagnostic.source === 'agnix' || AGNIX_RULE_RE.test(code);
}

/** Extract the rule ID string from a diagnostic code, handling both simple
 *  string/number codes and structured `{ value, target }` objects used for
 *  clickable rule links. */
function getDiagCode(d: vscode.Diagnostic): string {
  const c = d.code;
  if (c == null) return '';
  if (typeof c === 'object' && 'value' in c) return String(c.value);
  return String(c);
}

function extractRuleIds(diagnostics: readonly vscode.Diagnostic[] | undefined): string[] {
  if (!diagnostics || diagnostics.length === 0) {
    return [];
  }
  const ids = diagnostics
    .map((d) => getDiagCode(d))
    .filter((code) => AGNIX_RULE_RE.test(code));
  return Array.from(new Set(ids));
}

/**
 * The agnix-lsp action with all safe fixes of a document in one edit, as in
 * `agnix --fix-safe`. `source.fixAll.agnix` is another one: it runs on save, so
 * it leaves out the fixes that delete something.
 */
const FIX_ALL_SAFE = 'source.agnix.fixAllSafe';
/** The same with every fix, also those to review: `agnix --fix-unsafe`. */
const FIX_ALL = 'source.agnix.fixAllUnsafe';

/** A code action of agnix-lsp. */
type AgnixAction = vscode.CodeAction & {
  /** How many fixes a fix-all edit holds. */
  data?: { safe: number; review: number };
  /** The version of the document the edit is for. */
  version: number;
};

/**
 * Ask agnix-lsp for the code actions of a document. The request goes to the
 * server itself: `vscode.executeCodeActionProvider` returns the actions of
 * every extension and drops the diagnostics that tell them apart.
 */
async function requestActions(
  server: LanguageClient,
  document: vscode.TextDocument,
  kinds: readonly string[] | undefined,
  range = new vscode.Range(0, 0, document.lineCount, 0),
  diagnostics: readonly vscode.Diagnostic[] = vscode.languages
    .getDiagnostics(document.uri)
    .filter(isAgnixDiagnostic),
  token?: vscode.CancellationToken
): Promise<AgnixAction[]> {
  const toServer = server.code2ProtocolConverter;
  const version = document.version;
  const params = {
    textDocument: toServer.asTextDocumentIdentifier(document),
    range: toServer.asRange(range),
    context: { diagnostics: await toServer.asDiagnostics([...diagnostics]), only: kinds },
  };
  const actions = await server.sendRequest<(Command | CodeAction)[] | null>(
    'textDocument/codeAction',
    params,
    // An undefined argument would be sent as a second parameter.
    ...(token ? [token] : [])
  );
  const converted = await server.protocol2CodeConverter.asCodeActionResult(actions ?? []);
  const withEdit: AgnixAction[] = [];
  converted.forEach((action, i) => {
    if ('edit' in action && action.edit) {
      // The conversion drops the version that the server names.
      const [change] = (actions![i] as CodeAction).edit?.documentChanges ?? [];
      const named = change && 'textDocument' in change ? change.textDocument.version : null;
      withEdit.push(Object.assign(action, { version: named ?? version }));
    }
  });
  return withEdit;
}

function findKind(actions: readonly AgnixAction[], kind: string): AgnixAction | undefined {
  return actions.find((action) => action.kind?.value === kind);
}

/** An agnix-lsp older than this extension offers single fixes only. */
function canFixAll(server: LanguageClient): boolean {
  const provider = server.initializeResult?.capabilities.codeActionProvider;
  return typeof provider === 'object' && !!provider.codeActionKinds?.includes(FIX_ALL_SAFE);
}

/**
 * Apply the edit of an action, unless the document has another version than the
 * one it was computed for. Tells the user when nothing was applied, and returns
 * whether it was.
 */
async function applyActionEdit(
  document: vscode.TextDocument,
  action: AgnixAction
): Promise<boolean> {
  // A closed document keeps its last version, but the file may be open again.
  const current = await vscode.workspace.openTextDocument(document.uri);
  if (
    document.version !== action.version ||
    (current !== document && current.getText() !== document.getText())
  ) {
    vscode.window.showWarningMessage(
      'No agnix fix was applied, because the file changed in the meantime. Run the command again.'
    );
    return false;
  }
  if (!(await vscode.workspace.applyEdit(action.edit!))) {
    vscode.window.showErrorMessage('No agnix fix was applied: VS Code refused the edit.');
    return false;
  }
  return true;
}

/** Applies an action that VS Code got from `provideActions`. */
const APPLY_ACTION = 'agnix.applyAction';

/**
 * The actions for the light bulb and for `editor.codeActionsOnSave`. VS Code
 * applies an edit without looking at its version. It may do so late, after a
 * slower extension has answered or another linter has changed the file. So the
 * edit goes through a command that checks the version.
 */
async function provideActions(
  server: LanguageClient,
  document: vscode.TextDocument,
  range: vscode.Range,
  context: vscode.CodeActionContext,
  token: vscode.CancellationToken
): Promise<vscode.CodeAction[] | null> {
  const only = context.only && [context.only.value];
  let actions: AgnixAction[];
  try {
    actions = await requestActions(server, document, only, range, context.diagnostics, token);
  } catch (error) {
    if (token.isCancellationRequested || !server.isRunning()) {
      return null;
    }
    throw error;
  }
  return actions.map((action) => {
    const apply = { ...action };
    action.edit = undefined;
    action.command = {
      title: action.title,
      command: APPLY_ACTION,
      arguments: [server, document, apply],
    };
    return action;
  });
}

async function applyProvidedAction(
  server: LanguageClient,
  document: vscode.TextDocument,
  action: AgnixAction
): Promise<void> {
  const kind = action.kind?.value ?? '';
  if (document.version !== action.version && kind.startsWith('source.')) {
    // On save another linter can come first. Fix the text it left.
    const current = findKind(await requestActions(server, document, [kind]), kind);
    if (!current) {
      return;
    }
    action = current;
  }
  await applyActionEdit(document, action);
}

function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? '' : noun.endsWith('x') ? 'es' : 's'}`;
}

/**
 * Download and install agnix-lsp from GitHub releases.
 */
async function downloadAndInstallLsp(version?: string): Promise<string | null> {
  const platformInfo = getPlatformInfo();
  if (!platformInfo) {
    vscode.window.showErrorMessage(
      'No pre-built agnix-lsp available for your platform. Please install manually: cargo install agnix-lsp'
    );
    return null;
  }

  const targetVersion = version || extensionContext.extension.packageJSON.version;
  const releaseUrl = buildReleaseUrl(GITHUB_REPO, targetVersion, platformInfo.asset);

  // Create storage directory
  const storageUri = extensionContext.globalStorageUri;
  await vscode.workspace.fs.createDirectory(storageUri);

  const downloadPath = path.join(storageUri.fsPath, platformInfo.asset);
  const checksumPath = `${downloadPath}.sha256`;
  const binaryPath = path.join(storageUri.fsPath, platformInfo.binary);

  try {
    await vscode.window.withProgress(
      {
        location: vscode.ProgressLocation.Notification,
        title: version ? 'Updating agnix-lsp' : 'Installing agnix-lsp',
        cancellable: false,
      },
      async (progress) => {
        progress.report({ message: 'Downloading...' });
        outputChannel.appendLine(`Downloading from: ${releaseUrl}`);

        await downloadFile(releaseUrl, downloadPath);

        progress.report({ message: 'Verifying checksum...' });
        outputChannel.appendLine(`Downloading checksum from: ${releaseUrl}.sha256`);
        await downloadFile(`${releaseUrl}.sha256`, checksumPath);
        await verifySha256File(downloadPath, checksumPath, platformInfo.asset);

        progress.report({ message: 'Extracting...' });
        outputChannel.appendLine(`Extracting to: ${storageUri.fsPath}`);

        if (process.platform === 'win32') {
          // PowerShell extraction for .zip. We cannot pass the cmdlet and its
          // named parameters as separate argv entries with `-Command`:
          // PowerShell concatenates everything after `-Command` into a single
          // string and re-parses it, so `-LiteralPath` would be bound to
          // `$args[0]` instead of being recognized as a named parameter.
          //
          // Robust fix: write a tiny .ps1 script, read paths from env vars
          // (so nothing is interpolated into the script body), and invoke
          // via `-File`. This keeps both sides injection-free.
          const scriptContent =
            "$ErrorActionPreference = 'Stop'\n" +
            'Expand-Archive -LiteralPath $env:AGNIX_SRC_ZIP ' +
            '-DestinationPath $env:AGNIX_DEST_DIR -Force\n';
          const scriptPath = path.join(
            os.tmpdir(),
            `agnix-extract-${Date.now()}-${process.pid}.ps1`
          );
          fs.writeFileSync(scriptPath, scriptContent);
          try {
            await spawnAsync(
              'powershell.exe',
              [
                '-NoProfile',
                '-NonInteractive',
                '-ExecutionPolicy',
                'Bypass',
                '-File',
                scriptPath,
              ],
              {
                timeout: 60000,
                env: {
                  ...process.env,
                  AGNIX_SRC_ZIP: downloadPath,
                  AGNIX_DEST_DIR: storageUri.fsPath,
                },
              }
            );
          } finally {
            try {
              fs.unlinkSync(scriptPath);
            } catch {
              // Best-effort cleanup of the temp script.
            }
          }
        } else {
          // tar extraction for .tar.gz - use spawn with argv to avoid shell
          // interpolation (see matching comment on the PowerShell branch).
          await spawnAsync(
            'tar',
            ['-xzf', downloadPath, '-C', storageUri.fsPath],
            { timeout: 60000 }
          );

          // Verify binary exists before chmod
          if (!fs.existsSync(binaryPath)) {
            throw new Error(`Binary not found after extraction: ${binaryPath}`);
          }

          // Make executable - use fs.chmodSync instead of shell command to avoid injection risks
          fs.chmodSync(binaryPath, 0o755);
        }

        // Clean up downloaded release files
        for (const cleanupPath of [downloadPath, checksumPath]) {
          try {
            fs.unlinkSync(cleanupPath);
          } catch {
            // Error ignored during cleanup
          }
        }
      }
    );

    // Verify binary exists
    if (fs.existsSync(binaryPath)) {
      writeVersionMarker(storageUri.fsPath, targetVersion);
      outputChannel.appendLine(`agnix-lsp ${targetVersion} installed at: ${binaryPath}`);
      vscode.window.showInformationMessage(`agnix-lsp ${targetVersion} installed successfully`);
      return binaryPath;
    } else {
      throw new Error('Binary not found after extraction');
    }
  } catch (error) {
    for (const cleanupPath of [downloadPath, checksumPath]) {
      try {
        fs.unlinkSync(cleanupPath);
      } catch {
        // Error ignored during cleanup
      }
    }
    const message = error instanceof Error ? error.message : String(error);
    outputChannel.appendLine(`Installation failed: ${message}`);
    vscode.window.showErrorMessage(`Failed to install agnix-lsp: ${message}`);
    return null;
  }
}

/**
 * Probe a binary's version by running `<path> --version` with a short timeout.
 * Returns the version string or null if it fails or times out (old binary).
 */
async function probeBinaryVersion(
  binaryPath: string
): Promise<string | null> {
  try {
    const { stdout } = await execAsync(`"${binaryPath}" --version`, {
      timeout: 3000,
    });
    return parseLspVersionOutput(stdout);
  } catch {
    return null;
  }
}

/** The last message about `agnix.lspPath`, to show each one once. */
let lspPathWarning = '';

/**
 * The server the user set in `agnix.lspPath`. It wins over the downloaded one,
 * whatever its version. Returns null when the setting has its default, the
 * bare name `agnix-lsp`, or names no program.
 */
async function findConfiguredServer(): Promise<string | null> {
  const lspPath = vscode.workspace.getConfiguration('agnix').get<string>('lspPath', '').trim();
  if (lspPath === '' || lspPath === 'agnix-lsp') {
    return null;
  }

  const expected: string = extensionContext.extension.packageJSON.version;
  const program = findProgram(lspPath);
  const version = program ? await probeBinaryVersion(program) : null;
  let warning = '';
  if (!program) {
    warning = `agnix.lspPath is set to ${lspPath}, which is not a program agnix can run. It uses its own agnix-lsp ${expected} instead.`;
  } else if (version !== expected) {
    const found = version ? `is version ${version}` : 'does not tell its version';
    warning = `The server set in agnix.lspPath (${lspPath}) ${found}. This extension is made for ${expected}. Clear the setting to use that version.`;
  }
  if (warning) {
    outputChannel.appendLine(warning);
    if (warning !== lspPathWarning) {
      vscode.window.showWarningMessage(warning);
    }
  }
  lspPathWarning = warning;
  return program;
}

/**
 * Check if a binary matches the extension version.
 * For downloaded binaries: checks the version marker file (fast).
 * For PATH binaries: runs --version to probe (spawns process).
 * Returns the binary path if up-to-date, downloads a matching binary if stale,
 * or null on failure.
 */
async function ensureBinaryVersionMatch(
  lspPath: string
): Promise<string | null> {
  const extensionVersion: string =
    extensionContext.extension.packageJSON.version;
  const storagePath = extensionContext.globalStorageUri.fsPath;

  if (isDownloadedBinary(lspPath, storagePath)) {
    // Fast path: check marker file
    const installedVersion = readVersionMarker(storagePath);

    if (installedVersion === extensionVersion) {
      outputChannel.appendLine(
        `agnix-lsp ${installedVersion} matches extension version`
      );
      return lspPath;
    }

    outputChannel.appendLine(
      installedVersion
        ? `agnix-lsp version mismatch: binary=${installedVersion}, extension=${extensionVersion}. Updating...`
        : `No version marker found for agnix-lsp. Updating to ${extensionVersion}...`
    );

    return downloadAndInstallLsp(extensionVersion);
  }

  // PATH binary: probe with --version
  const binaryVersion = await probeBinaryVersion(lspPath);

  if (binaryVersion === extensionVersion) {
    outputChannel.appendLine(
      `agnix-lsp ${binaryVersion} on PATH matches extension version`
    );
    return lspPath;
  }

  // Old binary (no --version support) or version mismatch -- download correct version
  outputChannel.appendLine(
    binaryVersion
      ? `agnix-lsp on PATH is ${binaryVersion}, extension needs ${extensionVersion}. Downloading...`
      : `agnix-lsp on PATH does not support --version (pre-0.9.2). Downloading ${extensionVersion}...`
  );

  return downloadAndInstallLsp(extensionVersion);
}

/**
 * Get the path to agnix-lsp when the user set none, checking PATH and global
 * storage.
 *
 * Priority:
 * 1. Downloaded binary with matching version marker (fast, no probe)
 * 2. PATH binary
 * 3. Downloaded binary without matching marker (will be version-checked later)
 */
function findLspBinary(): string | null {
  const platformInfo = getPlatformInfo();
  const extensionVersion: string =
    extensionContext.extension.packageJSON.version;

  // Prefer downloaded binary when its version marker matches -- avoids probing old PATH binaries
  if (platformInfo) {
    const storageBinary = path.join(
      extensionContext.globalStorageUri.fsPath,
      platformInfo.binary
    );
    if (fs.existsSync(storageBinary)) {
      const markerVersion = readVersionMarker(
        extensionContext.globalStorageUri.fsPath
      );
      if (markerVersion === extensionVersion) {
        return storageBinary;
      }
    }
  }

  // Check PATH
  if (findProgram('agnix-lsp')) {
    return 'agnix-lsp';
  }

  // Fall back to downloaded binary even without matching marker (will be updated later)
  if (platformInfo) {
    const storageBinary = path.join(
      extensionContext.globalStorageUri.fsPath,
      platformInfo.binary
    );
    if (fs.existsSync(storageBinary)) {
      return storageBinary;
    }
  }

  return null;
}

export async function activate(
  context: vscode.ExtensionContext
): Promise<void> {
  extensionContext = context;
  outputChannel = vscode.window.createOutputChannel('agnix');
  context.subscriptions.push(outputChannel);

  statusBarItem = vscode.window.createStatusBarItem(
    vscode.StatusBarAlignment.Right,
    100
  );
  statusBarItem.command = 'agnix.showOutput';
  context.subscriptions.push(statusBarItem);

  lifecycleController = new ClientLifecycleController<LanguageClient>({
    getClient: () => client,
    setClient: (nextClient) => {
      client = nextClient;
    },
    isClientActive: (runningClient: LanguageClient) => runningClient.isRunning(),
    startClient: () => startClientInternal(),
    stopClient: (runningClient: LanguageClient) => runningClient.stop(),
  });

  context.subscriptions.push(
    vscode.commands.registerCommand('agnix.restart', () => restartClient()),
    vscode.commands.registerCommand(APPLY_ACTION, applyProvidedAction),
    vscode.commands.registerCommand('agnix.showOutput', () =>
      outputChannel.show()
    ),
    vscode.commands.registerCommand('agnix.validateFile', () =>
      validateCurrentFile()
    ),
    vscode.commands.registerCommand('agnix.validateWorkspace', () =>
      validateWorkspace()
    ),
    vscode.commands.registerCommand('agnix.showRules', () => showRules()),
    vscode.commands.registerCommand('agnix.fixAll', () => fixAllInFile()),
    vscode.commands.registerCommand('agnix.previewFixes', () => previewFixes()),
    vscode.commands.registerCommand('agnix.fixAllSafe', () => fixAllSafeInFile()),
    vscode.commands.registerCommand('agnix.ignoreRule', (ruleId?: string) => ignoreRule(ruleId)),
    vscode.commands.registerCommand('agnix.showRuleDoc', (ruleId?: string) => showRuleDoc(ruleId))
  );

  // Register CodeLens provider
  codeLensProvider = new AgnixCodeLensProvider();
  context.subscriptions.push(
    vscode.languages.registerCodeLensProvider(
      AGNIX_DOCUMENT_SELECTOR,
      codeLensProvider
    )
  );

  // Update CodeLens when diagnostics change
  context.subscriptions.push(
    vscode.languages.onDidChangeDiagnostics((e) => {
      if (codeLensProvider) {
        codeLensProvider.refresh();
      }
      if (diagnosticsTreeProvider) {
        diagnosticsTreeProvider.refresh();
      }
    })
  );

  // Register Tree View for diagnostics
  diagnosticsTreeProvider = new AgnixDiagnosticsTreeProvider();
  context.subscriptions.push(
    vscode.window.createTreeView('agnixDiagnostics', {
      treeDataProvider: diagnosticsTreeProvider,
      showCollapseAll: true,
    })
  );

  // Register tree view commands
  context.subscriptions.push(
    vscode.commands.registerCommand('agnix.refreshDiagnostics', () => {
      diagnosticsTreeProvider?.refresh();
    }),
    vscode.commands.registerCommand('agnix.goToDiagnostic', (item: DiagnosticItem) => {
      if (item.diagnostic && item.uri) {
        vscode.window.showTextDocument(item.uri, {
          selection: item.diagnostic.range,
        });
      }
    })
  );

  context.subscriptions.push(
    vscode.workspace.onDidChangeConfiguration(async (e) => {
      if (e.affectsConfiguration('agnix')) {
        const config = vscode.workspace.getConfiguration('agnix');
        if (!config.get<boolean>('enable', true)) {
          await stopClient();
        } else if (e.affectsConfiguration('agnix.lspPath')) {
          // LSP path changed, need full restart
          await restartClient();
        } else if (client && client.isRunning()) {
          // Other settings changed, send to server without restart
          const lspConfig = buildLspConfig();
          outputChannel.appendLine('Sending configuration update to LSP server');
          client.sendNotification('workspace/didChangeConfiguration', {
            settings: lspConfig,
          });
        } else {
          // Client not running but enable is true, start it
          await restartClient();
        }
      }
    })
  );

  const config = vscode.workspace.getConfiguration('agnix');
  if (config.get<boolean>('enable', true)) {
    await startClient();
  }
}

async function startClient(): Promise<void> {
  if (!lifecycleController) {
    return;
  }
  await lifecycleController.start();
  if (client && client.isRunning()) {
    updateStatusBar('ready', 'agnix');
  }
}

async function startClientInternal(): Promise<LanguageClient | undefined> {
  let lspPath = await findConfiguredServer();
  if (!lspPath) {
    lspPath = findLspBinary();
    // Check version for auto-downloaded binaries and re-download if stale
    if (lspPath) {
      lspPath = await ensureBinaryVersionMatch(lspPath);
    }
  }

  if (!lspPath) {
    updateStatusBar('error', 'agnix-lsp not found');
    outputChannel.appendLine('agnix-lsp not found in PATH or settings');

    // Offer to download
    const choice = await vscode.window.showErrorMessage(
      'agnix-lsp not found. Would you like to download it automatically?',
      'Download',
      'Install Manually',
      'Open Settings'
    );

    if (choice === 'Download') {
      lspPath = await downloadAndInstallLsp();
      if (!lspPath) {
        return;
      }
    } else if (choice === 'Install Manually') {
      outputChannel.appendLine('');
      outputChannel.appendLine('To install agnix-lsp manually:');
      outputChannel.appendLine('  cargo install agnix-lsp');
      outputChannel.appendLine('');
      outputChannel.appendLine('Or via Homebrew (macOS/Linux):');
      outputChannel.appendLine('  brew tap agent-sh/agnix && brew install agnix');
      outputChannel.show();
      return;
    } else if (choice === 'Open Settings') {
      vscode.commands.executeCommand(
        'workbench.action.openSettings',
        'agnix.lspPath'
      );
      return;
    } else {
      return;
    }
  }

  outputChannel.appendLine(`Starting agnix-lsp from: ${lspPath}`);
  updateStatusBar('starting', 'Starting...');

  const serverOptions: ServerOptions = {
    run: {
      command: lspPath,
      transport: TransportKind.stdio,
    },
    debug: {
      command: lspPath,
      transport: TransportKind.stdio,
    },
  };

  const clientOptions: LanguageClientOptions = {
    documentSelector: AGNIX_DOCUMENT_SELECTOR,
    synchronize: {
      fileEvents: AGNIX_WATCH_PATTERNS.map((pattern) =>
        vscode.workspace.createFileSystemWatcher(pattern)
      ),
    },
    outputChannel,
    traceOutputChannel: outputChannel,
    middleware: {
      provideCodeActions: (document, range, context, token) =>
        provideActions(nextClient, document, range, context, token),
    },
  };

  const nextClient: LanguageClient = new LanguageClient(
    'agnix',
    'agnix Language Server',
    serverOptions,
    clientOptions
  );

  try {
    await nextClient.start();
    outputChannel.appendLine('agnix-lsp started successfully');

    // Send initial configuration to the LSP server
    const lspConfig = buildLspConfig();
    outputChannel.appendLine('Sending initial configuration to LSP server');
    nextClient.sendNotification('workspace/didChangeConfiguration', {
      settings: lspConfig,
    });
    return nextClient;
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    outputChannel.appendLine(`Failed to start agnix-lsp: ${message}`);
    updateStatusBar('error', 'agnix (error)');
    vscode.window.showErrorMessage(`Failed to start agnix-lsp: ${message}`);
    return undefined;
  }
}

async function stopClient(): Promise<void> {
  if (lifecycleController) {
    await lifecycleController.stop();
  }
  updateStatusBar('disabled', 'agnix (disabled)');
}

async function restartClient(): Promise<void> {
  outputChannel.appendLine('Restarting agnix-lsp...');
  if (!lifecycleController) {
    return;
  }
  await lifecycleController.restart();
  if (client && client.isRunning()) {
    updateStatusBar('ready', 'agnix');
  }
}

/**
 * Find a program: a bare name in PATH, or an absolute or relative path.
 * Returns its absolute path, so it does not depend on the folder the server
 * starts in, or null when there is no such program. A folder is none.
 * Uses safe filesystem checks instead of shell commands to prevent command injection.
 */
function findProgram(name: string): string | null {
  const bare = !name.includes(path.sep) && !name.includes('/');
  const folders = bare ? (process.env.PATH || '').split(path.delimiter) : [''];
  const extensions = [''];
  if (process.platform === 'win32') {
    extensions.push(...(bare ? ['.exe', '.cmd', '.bat'] : ['.exe']));
  }
  for (const folder of folders) {
    for (const extension of extensions) {
      const program = path.resolve(folder, name + extension);
      try {
        fs.accessSync(program, fs.constants.X_OK);
        if (fs.statSync(program).isFile()) {
          return program;
        }
      } catch {
        // Not there, or not executable.
      }
    }
  }
  return null;
}

/**
 * Validate the currently open file, saved or not.
 */
async function validateCurrentFile(): Promise<void> {
  const editor = vscode.window.activeTextEditor;
  if (!editor) {
    vscode.window.showWarningMessage('No file is currently open');
    return;
  }

  if (!client) {
    vscode.window.showErrorMessage(
      'agnix language server is not running. Use "agnix: Restart Language Server" to start it.'
    );
    return;
  }

  const document = editor.document;
  outputChannel.appendLine(`Validating: ${document.fileName}`);

  // On this notification the server validates the text it holds for the file,
  // and the project rules when the file has a part in them. VS Code drops an
  // edit that changes nothing, so touching the document would not reach it.
  await client.sendNotification('textDocument/didSave', {
    textDocument: { uri: document.uri.toString() },
  });

  vscode.window.showInformationMessage(
    `Validating ${path.basename(document.fileName)}...`
  );
}

/**
 * Validate all agent config files in the workspace.
 */
async function validateWorkspace(): Promise<void> {
  if (!client) {
    vscode.window.showErrorMessage(
      'agnix language server is not running. Use "agnix: Restart Language Server" to start it.'
    );
    return;
  }

  const workspaceFolders = vscode.workspace.workspaceFolders;
  if (!workspaceFolders) {
    vscode.window.showWarningMessage('No workspace folder is open');
    return;
  }

  outputChannel.appendLine('Validating workspace...');

  // Find all agnix files and open them to trigger validation
  const patterns = AGNIX_WATCH_PATTERNS.map((p) => new vscode.RelativePattern(workspaceFolders[0], p));

  // Patterns overlap (.gemini/commands/review.toml matches both
  // **/.gemini/commands/**/*.toml and **/commands/**/*.toml), so count and
  // open each file once.
  const seen = new Set<string>();
  for (const pattern of patterns) {
    const files = await vscode.workspace.findFiles(pattern, '**/node_modules/**', 100);

    for (const file of files) {
      const key = file.toString();
      if (seen.has(key)) {
        continue;
      }
      seen.add(key);
      // Open document to trigger LSP validation
      await vscode.workspace.openTextDocument(file);
    }
  }
  const fileCount = seen.size;

  // Also trigger project-level validation (AGM-006, XP-004/005/006, VER-001)
  try {
    await client.sendRequest('workspace/executeCommand', {
      command: 'agnix.validateProjectRules',
      arguments: [],
    });
    outputChannel.appendLine('Project-level validation triggered');
  } catch (err) {
    outputChannel.appendLine(`Project-level validation request failed: ${err}`);
  }

  outputChannel.appendLine(`Found ${fileCount} agent config files`);
  vscode.window.showInformationMessage(
    `Validating ${fileCount} agent config files. Check Problems panel for results.`
  );

  // Focus problems panel
  vscode.commands.executeCommand('workbench.panel.markers.view.focus');
}

/**
 * Show all available validation rules.
 */
async function showRules(): Promise<void> {
  const rules = [
    { category: 'Agent Skills (AS-*)', count: 15, description: 'SKILL.md validation' },
    { category: 'Claude Code Skills (CC-SK-*)', count: 8, description: 'Claude-specific skill rules' },
    { category: 'Claude Code Hooks (CC-HK-*)', count: 12, description: 'Hooks configuration' },
    { category: 'Claude Code Agents (CC-AG-*)', count: 7, description: 'Agent definitions' },
    { category: 'Claude Code Plugins (CC-PL-*)', count: 6, description: 'Plugin manifests' },
    { category: 'Prompt Engineering (PE-*)', count: 10, description: 'Prompt quality' },
    { category: 'MCP (MCP-*)', count: 8, description: 'Model Context Protocol' },
    { category: 'Memory Files (AGM-*)', count: 8, description: 'AGENTS.md validation' },
    { category: 'GitHub Copilot (COP-*)', count: 6, description: 'Copilot instructions' },
    { category: 'Cursor (CUR-*)', count: 6, description: 'Cursor rules' },
    { category: 'XML (XML-*)', count: 4, description: 'XML tag formatting' },
    { category: 'Cross-Platform (XP-*)', count: 10, description: 'Multi-tool compatibility' },
  ];

  const items = rules.map((r) => ({
    label: r.category,
    description: `${r.count} rules`,
    detail: r.description,
  }));

  const selected = await vscode.window.showQuickPick(items, {
    title: 'agnix Validation Rules (100 total)',
    placeHolder: 'Select category to learn more',
  });

  if (selected) {
    // Open documentation
    vscode.env.openExternal(
      vscode.Uri.parse(
        'https://agent-sh.github.io/agnix/docs/rules'
      )
    );
  }
}

/**
 * Apply all available fixes in the current file.
 */
async function fixAllInFile(): Promise<void> {
  const editor = vscode.window.activeTextEditor;
  if (!editor) {
    vscode.window.showWarningMessage('No file is currently open');
    return;
  }

  if (!client) {
    vscode.window.showErrorMessage(
      'agnix language server is not running. Use "agnix: Restart Language Server" to start it.'
    );
    return;
  }

  // Get all code actions for the document
  const diagnostics = vscode.languages.getDiagnostics(editor.document.uri);
  const agnixDiagnostics = diagnostics.filter(isAgnixDiagnostic);

  if (agnixDiagnostics.length === 0) {
    vscode.window.showInformationMessage('No agnix issues found in this file');
    return;
  }

  await applyFixAll(client, editor.document, false);
}

/**
 * Apply all fixes of a document, or the safe ones only. The server returns
 * them as one edit for the current text, without overlaps and with one fix of
 * each group of alternatives.
 */
async function applyFixAll(
  server: LanguageClient,
  document: vscode.TextDocument,
  safeOnly: boolean
): Promise<void> {
  if (!canFixAll(server)) {
    vscode.window.showErrorMessage(
      'This version of agnix-lsp cannot fix a whole file. Update agnix-lsp, or apply single fixes with "agnix: Preview Fixes".'
    );
    return;
  }

  const actions = await requestActions(server, document, [FIX_ALL_SAFE, FIX_ALL]);
  const all = findKind(actions, FIX_ALL);
  if (!all) {
    const issues = vscode.languages.getDiagnostics(document.uri).filter(isAgnixDiagnostic).length;
    vscode.window.showInformationMessage(
      `No automatic agnix fixes available (${plural(issues, 'issue')})`
    );
    return;
  }

  const review = all.data?.review ?? 0;
  if (!safeOnly) {
    if (await applyActionEdit(document, all)) {
      const safe = all.data?.safe ?? 0;
      vscode.window.showInformationMessage(
        `Applied ${plural(safe + review, 'agnix fix')} (${safe} safe, ${review} review)`
      );
    }
    return;
  }

  const safe = findKind(actions, FIX_ALL_SAFE);
  if (!safe) {
    vscode.window.showInformationMessage(
      `No safe fixes available (${plural(review, 'review fix')} available). Use "Preview Fixes" to review.`
    );
    return;
  }
  if (await applyActionEdit(document, safe)) {
    const skipped = review > 0 ? ` (${plural(review, 'review fix')} skipped)` : '';
    vscode.window.showInformationMessage(
      `Applied ${plural(safe.data?.safe ?? 0, 'safe agnix fix')}${skipped}`
    );
  }
}

/**
 * Preview all available fixes before applying them.
 * Shows a quick pick with fix details and confidence level.
 */
async function previewFixes(): Promise<void> {
  const editor = vscode.window.activeTextEditor;
  if (!editor) {
    vscode.window.showWarningMessage('No file is currently open');
    return;
  }

  if (!client) {
    vscode.window.showErrorMessage(
      'agnix language server is not running. Use "agnix: Restart Language Server" to start it.'
    );
    return;
  }

  const document = editor.document;
  const diagnostics = vscode.languages.getDiagnostics(document.uri);
  const agnixDiagnostics = diagnostics.filter(isAgnixDiagnostic);
  if (agnixDiagnostics.length === 0) {
    vscode.window.showInformationMessage('No agnix issues found in this file');
    return;
  }

  const actions = await requestActions(client, document, ['quickfix', FIX_ALL_SAFE, FIX_ALL]);
  const agnixActions = actions.filter((action) => action.kind?.value === 'quickfix');

  if (agnixActions.length === 0) {
    vscode.window.showInformationMessage(
      `No automatic agnix fixes available (${plural(agnixDiagnostics.length, 'issue')})`
    );
    return;
  }

  // Build quick pick items with confidence indicators
  const items: (vscode.QuickPickItem & { action: AgnixAction })[] = agnixActions
    .map((action) => {
      const isSafe = action.isPreferred === true;
      const confidence = isSafe ? '$(check) Safe' : '$(warning) Review';
      const ruleIds = extractRuleIds(action.diagnostics);
      const rulesText = ruleIds.length > 0 ? `Rules: ${ruleIds.join(', ')}` : 'Rules unavailable';
      return {
        label: `${confidence}  ${action.title}`,
        description: getEditSummary(action.edit!, document),
        detail: `${isSafe ? 'Safe to apply automatically' : 'Review before applying'} • ${rulesText}`,
        action,
      };
    });

  // Add "Apply All" options at the top. Fixes that overlap or replace each
  // other count once.
  const allItems: (vscode.QuickPickItem & { action: AgnixAction })[] = [];
  const all = findKind(actions, FIX_ALL);
  if (all) {
    allItems.push({
      label: '$(checklist) Apply All Fixes',
      description: plural((all.data?.safe ?? 0) + (all.data?.review ?? 0), 'fix'),
      detail: 'Apply all available fixes at once',
      action: null as unknown as AgnixAction,
    });
  }
  const allSafe = findKind(actions, FIX_ALL_SAFE);
  if (allSafe) {
    allItems.push({
      label: '$(shield) Apply All Safe Fixes',
      description: plural(allSafe.data?.safe ?? 0, 'safe fix'),
      detail: 'Only apply fixes marked as safe',
      picked: all?.data?.review === 0,
      action: null as unknown as AgnixAction,
    });
  }
  allItems.push({ label: '', kind: vscode.QuickPickItemKind.Separator, action: null as unknown as AgnixAction });
  allItems.push(...items);

  const selected = await vscode.window.showQuickPick(allItems, {
    title: `agnix Fixes Preview (${items.length} available)`,
    placeHolder: 'Select a fix to preview or apply',
    matchOnDescription: true,
    matchOnDetail: true,
  });

  if (!selected) {
    return;
  }

  if (selected.label === '$(checklist) Apply All Fixes') {
    await applyFixAll(client, document, false);
    return;
  }

  if (selected.label === '$(shield) Apply All Safe Fixes') {
    await applyFixAll(client, document, true);
    return;
  }

  // Show diff preview for single fix
  await showFixPreview(document, selected.action);
}

/**
 * Get a summary of what an edit will change.
 */
function getEditSummary(edit: vscode.WorkspaceEdit, document: vscode.TextDocument): string {
  const changes = edit.get(document.uri);
  if (!changes || changes.length === 0) {
    return '';
  }

  if (changes.length === 1) {
    const change = changes[0];
    const lineNum = change.range.start.line + 1;
    if (change.newText === '') {
      return `Line ${lineNum}: delete text`;
    }
    if (change.range.isEmpty) {
      return `Line ${lineNum}: insert text`;
    }
    return `Line ${lineNum}: replace text`;
  }

  let inserts = 0;
  let deletes = 0;
  let replaces = 0;

  for (const change of changes) {
    if (change.newText === '') {
      deletes++;
    } else if (change.range.isEmpty) {
      inserts++;
    } else {
      replaces++;
    }
  }

  const parts: string[] = [];
  if (replaces > 0) parts.push(`${replaces} replace${replaces > 1 ? 's' : ''}`);
  if (inserts > 0) parts.push(`${inserts} insert${inserts > 1 ? 's' : ''}`);
  if (deletes > 0) parts.push(`${deletes} delete${deletes > 1 ? 's' : ''}`);

  if (parts.length === 0) {
    return `${changes.length} changes`;
  }
  return `${changes.length} changes (${parts.join(', ')})`;
}

/**
 * Show a diff preview for a single fix.
 */
async function showFixPreview(
  document: vscode.TextDocument,
  action: AgnixAction
): Promise<void> {
  if (!action.edit) {
    return;
  }

  const originalContent = document.getText();
  const changes = action.edit.get(document.uri);

  if (!changes || changes.length === 0) {
    return;
  }

  // Apply changes to create preview content
  let previewContent = originalContent;
  // Sort changes in reverse order to apply from end to start
  const sortedChanges = [...changes].sort(
    (a, b) => b.range.start.compareTo(a.range.start)
  );

  for (const change of sortedChanges) {
    const startOffset = document.offsetAt(change.range.start);
    const endOffset = document.offsetAt(change.range.end);
    previewContent =
      previewContent.substring(0, startOffset) +
      change.newText +
      previewContent.substring(endOffset);
  }

  // Create virtual documents for diff
  const originalUri = vscode.Uri.parse(
    `agnix-preview:${document.uri.path}?original`
  );
  const previewUri = vscode.Uri.parse(
    `agnix-preview:${document.uri.path}?preview`
  );

  // Register content provider for virtual documents
  const provider = new (class implements vscode.TextDocumentContentProvider {
    provideTextDocumentContent(uri: vscode.Uri): string {
      if (uri.query === 'original') {
        return originalContent;
      }
      return previewContent;
    }
  })();

  const registration = vscode.workspace.registerTextDocumentContentProvider(
    'agnix-preview',
    provider
  );

  try {
    const changedLines = new Set<number>();
    for (const change of changes) {
      const startLine = change.range.start.line;
      const endLine = Math.max(change.range.end.line, startLine);
      for (let line = startLine; line <= endLine; line++) {
        changedLines.add(line);
      }
    }

    // Show diff
    await vscode.commands.executeCommand(
      'vscode.diff',
      originalUri,
      previewUri,
      `${path.basename(document.fileName)}: Fix Preview (${changedLines.size} changed line${changedLines.size === 1 ? '' : 's'}) - ${action.title}`,
      { preview: true }
    );

    // Ask user to apply
    const isSafe = action.isPreferred === true;
    const confidence = isSafe ? 'Safe fix' : 'Review recommended';
    const ruleIds = extractRuleIds(action.diagnostics);
    const rulesText = ruleIds.length > 0 ? ` (${ruleIds.join(', ')})` : '';

    const choice = await vscode.window.showInformationMessage(
      `${confidence}${rulesText}: ${action.title}`,
      { modal: false },
      'Apply Fix',
      'Open Rule Doc',
      'Cancel'
    );

    if (choice === 'Apply Fix') {
      if (await applyActionEdit(document, action)) {
        vscode.window.showInformationMessage('Fix applied');
      }
    } else if (choice === 'Open Rule Doc') {
      if (ruleIds.length === 1) {
        await showRuleDoc(ruleIds[0]);
      } else if (ruleIds.length > 1) {
        vscode.window.showInformationMessage(
          `This fix maps to multiple rules: ${ruleIds.join(', ')}`
        );
      } else {
        vscode.window.showInformationMessage(
          'Rule documentation is unavailable for this fix'
        );
      }
    }
  } finally {
    registration.dispose();
  }
}

/**
 * Apply only safe fixes in the current file.
 */
async function fixAllSafeInFile(): Promise<void> {
  const editor = vscode.window.activeTextEditor;
  if (!editor) {
    vscode.window.showWarningMessage('No file is currently open');
    return;
  }

  if (!client) {
    vscode.window.showErrorMessage(
      'agnix language server is not running. Use "agnix: Restart Language Server" to start it.'
    );
    return;
  }

  const diagnostics = vscode.languages.getDiagnostics(editor.document.uri);
  const agnixDiagnostics = diagnostics.filter(isAgnixDiagnostic);
  if (agnixDiagnostics.length === 0) {
    vscode.window.showInformationMessage('No agnix issues found in this file');
    return;
  }

  await applyFixAll(client, editor.document, true);
}

/**
 * CodeLens provider for agnix diagnostics.
 * Shows rule info inline above lines with issues.
 */
class AgnixCodeLensProvider implements vscode.CodeLensProvider {
  private _onDidChangeCodeLenses = new vscode.EventEmitter<void>();
  public readonly onDidChangeCodeLenses = this._onDidChangeCodeLenses.event;

  refresh(): void {
    this._onDidChangeCodeLenses.fire();
  }

  provideCodeLenses(
    document: vscode.TextDocument,
    _token: vscode.CancellationToken
  ): vscode.CodeLens[] {
    const config = vscode.workspace.getConfiguration('agnix');
    if (!config.get<boolean>('codeLens.enable', true)) {
      return [];
    }

    const diagnostics = vscode.languages.getDiagnostics(document.uri);
    const agnixDiagnostics = diagnostics.filter(
      (d) =>
        d.source === 'agnix' ||
        getDiagCode(d).match(/^(AS|CC|PE|MCP|AGM|COP|CUR|XML|XP)-/)
    );

    if (agnixDiagnostics.length === 0) {
      return [];
    }

    // Group diagnostics by line
    const byLine = new Map<number, vscode.Diagnostic[]>();
    for (const diag of agnixDiagnostics) {
      const line = diag.range.start.line;
      if (!byLine.has(line)) {
        byLine.set(line, []);
      }
      byLine.get(line)!.push(diag);
    }

    const codeLenses: vscode.CodeLens[] = [];

    for (const [line, diags] of byLine) {
      const range = new vscode.Range(line, 0, line, 0);

      // Create summary CodeLens
      const errors = diags.filter(
        (d) => d.severity === vscode.DiagnosticSeverity.Error
      ).length;
      const warnings = diags.filter(
        (d) => d.severity === vscode.DiagnosticSeverity.Warning
      ).length;

      const parts: string[] = [];
      if (errors > 0) parts.push(`${errors} error${errors > 1 ? 's' : ''}`);
      if (warnings > 0) parts.push(`${warnings} warning${warnings > 1 ? 's' : ''}`);

      const ruleIds = diags.map((d) => getDiagCode(d)).filter(Boolean);
      const rulesText = ruleIds.length <= 2 ? ruleIds.join(', ') : `${ruleIds.length} rules`;

      codeLenses.push(
        new vscode.CodeLens(range, {
          title: `$(warning) ${parts.join(', ')} (${rulesText})`,
          command: 'agnix.previewFixes',
          tooltip: `Click to preview fixes for: ${ruleIds.join(', ')}`,
        })
      );

      // Add individual rule CodeLenses for quick actions
      for (const diag of diags.slice(0, 3)) {
        const ruleId = getDiagCode(diag);
        if (ruleId) {
          codeLenses.push(
            new vscode.CodeLens(range, {
              title: `$(info) ${ruleId}`,
              command: 'agnix.showRuleDoc',
              arguments: [ruleId],
              tooltip: `${diag.message} - Click for rule documentation`,
            })
          );
        }
      }
    }

    return codeLenses;
  }
}

/**
 * Tree item for diagnostics tree view.
 */
class DiagnosticItem extends vscode.TreeItem {
  constructor(
    public readonly label: string,
    public readonly collapsibleState: vscode.TreeItemCollapsibleState,
    public readonly uri?: vscode.Uri,
    public readonly diagnostic?: vscode.Diagnostic,
    public readonly children?: DiagnosticItem[]
  ) {
    super(label, collapsibleState);

    if (diagnostic && uri) {
      this.description = `Line ${diagnostic.range.start.line + 1}`;
      this.tooltip = diagnostic.message;
      this.command = {
        command: 'agnix.goToDiagnostic',
        title: 'Go to Diagnostic',
        arguments: [this],
      };

      // Set icon based on severity
      if (diagnostic.severity === vscode.DiagnosticSeverity.Error) {
        this.iconPath = new vscode.ThemeIcon('error', new vscode.ThemeColor('errorForeground'));
      } else if (diagnostic.severity === vscode.DiagnosticSeverity.Warning) {
        this.iconPath = new vscode.ThemeIcon('warning', new vscode.ThemeColor('editorWarning.foreground'));
      } else {
        this.iconPath = new vscode.ThemeIcon('info', new vscode.ThemeColor('editorInfo.foreground'));
      }
    }
  }
}

/**
 * Tree data provider for agnix diagnostics.
 * Shows diagnostics organized by file.
 */
class AgnixDiagnosticsTreeProvider implements vscode.TreeDataProvider<DiagnosticItem> {
  private _onDidChangeTreeData = new vscode.EventEmitter<DiagnosticItem | undefined>();
  public readonly onDidChangeTreeData = this._onDidChangeTreeData.event;

  refresh(): void {
    this._onDidChangeTreeData.fire(undefined);
  }

  getTreeItem(element: DiagnosticItem): vscode.TreeItem {
    return element;
  }

  getChildren(element?: DiagnosticItem): DiagnosticItem[] {
    if (element) {
      return element.children || [];
    }

    // Root level: show files with diagnostics
    const allDiagnostics = vscode.languages.getDiagnostics();
    const fileItems: DiagnosticItem[] = [];

    for (const [uri, diagnostics] of allDiagnostics) {
      const agnixDiagnostics = diagnostics.filter(
        (d) =>
          d.source === 'agnix' ||
          getDiagCode(d).match(/^(AS|CC|PE|MCP|AGM|COP|CUR|XML|XP)-/)
      );

      if (agnixDiagnostics.length === 0) {
        continue;
      }

      const errors = agnixDiagnostics.filter(
        (d) => d.severity === vscode.DiagnosticSeverity.Error
      ).length;
      const warnings = agnixDiagnostics.filter(
        (d) => d.severity === vscode.DiagnosticSeverity.Warning
      ).length;

      // Create children for this file
      const children = agnixDiagnostics.map((diag) => {
        const ruleId = getDiagCode(diag);
        return new DiagnosticItem(
          `${ruleId}: ${diag.message}`,
          vscode.TreeItemCollapsibleState.None,
          uri,
          diag
        );
      });

      const fileName = path.basename(uri.fsPath);
      const counts: string[] = [];
      if (errors > 0) counts.push(`${errors} error${errors > 1 ? 's' : ''}`);
      if (warnings > 0) counts.push(`${warnings} warning${warnings > 1 ? 's' : ''}`);

      const fileItem = new DiagnosticItem(
        fileName,
        vscode.TreeItemCollapsibleState.Expanded,
        uri,
        undefined,
        children
      );
      fileItem.description = counts.join(', ');
      fileItem.iconPath = vscode.ThemeIcon.File;
      fileItem.resourceUri = uri;

      fileItems.push(fileItem);
    }

    if (fileItems.length === 0) {
      const noIssues = new DiagnosticItem(
        'No issues found',
        vscode.TreeItemCollapsibleState.None
      );
      noIssues.iconPath = new vscode.ThemeIcon('check', new vscode.ThemeColor('testing.iconPassed'));
      return [noIssues];
    }

    return fileItems;
  }
}

/**
 * The command palette and key bindings run a command without a rule. Let the
 * user pick one of the rules reported in the open file.
 */
async function pickRule(title: string): Promise<string | undefined> {
  const uri = vscode.window.activeTextEditor?.document.uri;
  const findings = uri ? vscode.languages.getDiagnostics(uri).filter(isAgnixDiagnostic) : [];
  const messages = new Map(findings.map((finding) => [getDiagCode(finding), finding.message]));
  if (messages.size === 0) {
    vscode.window.showInformationMessage('Open a file with agnix findings to pick a rule from');
    return undefined;
  }
  const items = Array.from(messages, ([label, description]) => ({ label, description }));
  return (await vscode.window.showQuickPick(items, { title }))?.label;
}

/**
 * Show documentation for a specific rule.
 */
async function showRuleDoc(rule?: string): Promise<void> {
  const ruleId = rule ?? (await pickRule('Show documentation of a rule'));
  if (!ruleId) {
    return;
  }
  const url = `https://agent-sh.github.io/agnix/docs/rules/generated/${ruleId.toLowerCase()}`;
  vscode.env.openExternal(vscode.Uri.parse(url));
}

/**
 * Ignore a rule (add to disabled_rules in .agnix.toml).
 */
async function ignoreRule(rule?: string): Promise<void> {
  const workspaceFolders = vscode.workspace.workspaceFolders;
  if (!workspaceFolders) {
    vscode.window.showWarningMessage('No workspace folder open');
    return;
  }

  const ruleId = rule ?? (await pickRule('Ignore a rule'));
  if (!ruleId) {
    return;
  }

  const configPath = path.join(workspaceFolders[0].uri.fsPath, '.agnix.toml');

  const choice = await vscode.window.showQuickPick(
    [
      { label: 'Disable in project', description: 'Add to .agnix.toml', value: 'project' },
      { label: 'Cancel', description: '', value: 'cancel' },
    ],
    {
      title: `Ignore rule ${ruleId}`,
      placeHolder: 'How do you want to ignore this rule?',
    }
  );

  if (!choice || choice.value === 'cancel') {
    return;
  }

  let note = '';
  try {
    const content = fs.existsSync(configPath)
      ? fs.readFileSync(configPath, 'utf-8')
      : '# agnix configuration\n';
    const updated = addDisabledRule(content, ruleId);
    if (updated === null) {
      vscode.window.showInformationMessage(`Rule ${ruleId} is already disabled`);
      return;
    }
    fs.writeFileSync(configPath, updated);
    if (/^\s*extend\s*=/m.test(content)) {
      note = '. The list there replaces disabled_rules of the config it extends';
    }
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    vscode.window.showErrorMessage(
      `Could not add ${ruleId} to disabled_rules in ${configPath}: ${reason}`
    );
    return;
  }
  vscode.window.showInformationMessage(`Rule ${ruleId} disabled in .agnix.toml${note}`);

  // Trigger revalidation
  if (client) {
    await restartClient();
  }
}

function updateStatusBar(
  state: 'starting' | 'ready' | 'error' | 'disabled',
  text: string
): void {
  statusBarItem.text = `$(file-code) ${text}`;

  switch (state) {
    case 'starting':
      statusBarItem.backgroundColor = undefined;
      statusBarItem.tooltip = 'agnix: Starting language server...';
      break;
    case 'ready':
      statusBarItem.backgroundColor = undefined;
      statusBarItem.tooltip = 'agnix: Ready - Click to show output';
      break;
    case 'error':
      statusBarItem.backgroundColor = new vscode.ThemeColor(
        'statusBarItem.errorBackground'
      );
      statusBarItem.tooltip = 'agnix: Error - Click to show output';
      break;
    case 'disabled':
      statusBarItem.backgroundColor = undefined;
      statusBarItem.tooltip = 'agnix: Disabled';
      break;
  }

  statusBarItem.show();
}

export function deactivate(): Thenable<void> | undefined {
  return lifecycleController?.stop();
}
