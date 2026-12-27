import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';

/** Node's module loader, to give the extension stand-ins for its imports. */
const nodeModule = require('module') as {
  _load(request: string, ...rest: unknown[]): unknown;
};

interface FixPosition {
  readonly line: number;
  readonly character: number;
}

/** A text edit. Both `vscode.TextEdit` and the LSP type have this shape. */
export interface FixEdit {
  readonly range: { readonly start: FixPosition; readonly end: FixPosition };
  readonly newText: string;
}

/** A quick fix as agnix-lsp offers it. */
export interface ServerFix {
  title: string;
  rule: string;
  edit: FixEdit;
}

/** A fix-all action as agnix-lsp offers it. */
export interface ServerFixAll {
  kind: string;
  edits: FixEdit[];
  data: { safe: number; review: number };
}

type ServerAction = ReturnType<FakeEditor['serverActions']>[number];

/** The edit of an action. Only the second form says which version it is for. */
interface ServerEdit {
  changes?: Record<string, FixEdit[]>;
  documentChanges?: { textDocument: { uri: string; version: number }; edits: FixEdit[] }[];
}

class Position implements FixPosition {
  constructor(
    readonly line: number,
    readonly character: number
  ) {}
  compareTo(other: FixPosition): number {
    return this.line - other.line || this.character - other.character;
  }
}

class Range {
  readonly start: Position;
  readonly end: Position;
  constructor(startLine: number, startCharacter: number, endLine: number, endCharacter: number) {
    this.start = new Position(startLine, startCharacter);
    this.end = new Position(endLine, endCharacter);
  }
}

interface ProvidedAction {
  edit?: WorkspaceEdit;
  command?: { command: string; arguments: unknown[] };
}

class WorkspaceEdit {
  private readonly edits = new Map<string, FixEdit[]>();
  get(uri: Uri): FixEdit[] {
    return this.edits.get(uri.fsPath) ?? [];
  }
  set(uri: Uri, edits: readonly FixEdit[]): void {
    this.edits.set(uri.fsPath, [...edits]);
  }
}

interface Uri {
  fsPath: string;
  path: string;
  toString(): string;
}

const uriOf = (fsPath: string): Uri => ({ fsPath, path: fsPath, toString: () => `file://${fsPath}` });

/**
 * The parts of VS Code the extension uses, enough to activate it and run its
 * commands without VS Code. The language client records what it is started
 * with and answers with `fixes` and `fixAll`.
 */
export class FakeEditor {
  readonly root = fs.mkdtempSync(path.join(os.tmpdir(), 'agnix-vscode-'));
  readonly workspace = path.join(this.root, 'project');
  readonly storage = path.join(this.root, 'storage');
  readonly version = '1.2.3';
  /** `agnix.*` settings the user has set, without the prefix. */
  readonly settings: Record<string, unknown> = {};
  /** The same for the workspace. They win over the ones of the user. */
  readonly workspaceSettings: Record<string, unknown> = {};
  /** The settings the server got last. */
  sentSettings: unknown;
  /** The open document and what the server offers for it. */
  get text(): string {
    return this.currentText;
  }
  set text(text: string) {
    this.currentText = text;
    this.textVersion++;
  }
  fixes: ServerFix[] = [];
  fixAll: ServerFixAll[] = [];
  /** An agnix-lsp from before the fix-all actions. */
  oldServer = false;
  /** The version of the document the server answers for, when it is behind. */
  serverVersion?: number;
  /** What the user does while the server computes its answer. */
  whileWaiting = () => {};
  /** The text of the file when the user closed it and opened it again. */
  reopenedAs?: string;
  /** Whether VS Code refuses edits, as it does for a read-only file. */
  readOnly = false;
  /** Which entry of a quick pick the user takes. The first one by default. */
  pick = /(?:)/;
  /** Which button of a message the user presses. */
  press?: string;
  /** Every message and every quick pick title. */
  readonly shown: string[] = [];
  readonly openedUrls: string[] = [];
  /** The server binaries the language client was started with. */
  readonly started: string[] = [];
  /** The methods of the notifications the server got. */
  readonly sent: string[] = [];

  private currentText = '';
  private textVersion = 0;
  private readonly documentUri: Uri;
  private middleware?: { provideCodeActions?: (...args: unknown[]) => Promise<unknown> };
  private readonly commands = new Map<string, (...args: unknown[]) => unknown>();

  constructor() {
    fs.mkdirSync(this.workspace);
    fs.mkdirSync(this.storage);
    this.documentUri = uriOf(path.join(this.workspace, 'open.mdc'));
  }

  /** Write a server binary that prints `version`, and return its path. */
  installServer(folder: string, version: string): string {
    fs.mkdirSync(folder, { recursive: true });
    const binary = path.join(folder, 'agnix-lsp');
    fs.writeFileSync(binary, `#!/bin/sh\necho "agnix-lsp ${version}"\n`, { mode: 0o755 });
    return binary;
  }

  /** Put the server where the extension downloads it to. */
  installDownloadedServer(): string {
    fs.writeFileSync(path.join(this.storage, '.agnix-lsp-version'), this.version);
    return this.installServer(this.storage, this.version);
  }

  async activate(): Promise<void> {
    const load = nodeModule._load;
    nodeModule._load = (request: string, ...rest: unknown[]) => {
      switch (request) {
        case 'vscode':
          return this.vscode();
        case 'vscode-languageclient/node':
          return this.languageClient();
        case './download-file':
          return { downloadFile: () => Promise.reject(new Error('no network in this test')) };
        default:
          return load(request, ...rest);
      }
    };
    let extension: { activate(context: unknown): Promise<void> };
    try {
      const entry = require.resolve('../../extension');
      delete require.cache[entry];
      extension = require(entry);
    } finally {
      nodeModule._load = load;
    }
    await extension.activate({
      subscriptions: [],
      globalStorageUri: uriOf(this.storage),
      extension: { packageJSON: { version: this.version } },
    });
  }

  /** Run a command as the command palette and the key bindings do. */
  async run(command: string, ...args: unknown[]): Promise<void> {
    await this.commands.get(command)!(...args);
  }

  /** The actions VS Code gets for the light bulb, or for `only` on save. */
  async provideActions(only?: string): Promise<ProvidedAction[]> {
    const next = async () => this.serverActions(only ? [only] : ['quickfix']).map(this.asAction);
    const document = this.document();
    const context = { diagnostics: this.diagnostics(), only: only && { value: only } };
    const range = new Range(0, 0, 0, 0);
    const provide = this.middleware?.provideCodeActions ?? next;
    return (await provide(document, range, context, {}, next)) as ProvidedAction[];
  }

  /** Apply such an action as VS Code does: first the edit, then the command. */
  async apply(action: ProvidedAction): Promise<void> {
    if (action.edit) {
      this.applyEdit(action.edit);
    }
    if (action.command) {
      await this.run(action.command.command, ...action.command.arguments);
    }
  }

  dispose(): void {
    fs.rmSync(this.root, { recursive: true });
  }

  private diagnostics() {
    return this.fixes.map((fix) => ({
      source: 'agnix',
      code: fix.rule,
      message: fix.title,
      severity: 1,
      range: fix.edit.range,
    }));
  }

  /**
   * What `vscode.executeCodeActionProvider` returns. VS Code builds these
   * actions anew and copies title, kind, edit, command and isPreferred. It
   * does not copy `diagnostics` (extHostApiCommands.ts, 1.85 up to today).
   */
  private codeActions() {
    return this.fixes.map((fix) => {
      const edit = new WorkspaceEdit();
      edit.set(this.documentUri, [fix.edit]);
      return { title: fix.title, kind: { value: 'quickfix' }, edit, isPreferred: true };
    });
  }

  /** What agnix-lsp answers to `textDocument/codeAction`. */
  private serverActions(only?: readonly string[]) {
    const uri = this.documentUri.toString();
    const version = this.serverVersion ?? this.textVersion;
    const changes = (edits: FixEdit[]): ServerEdit =>
      this.oldServer
        ? { changes: { [uri]: edits } }
        : { documentChanges: [{ textDocument: { uri, version }, edits }] };
    const quickFixes = this.fixes.map((fix) => ({
      title: fix.title,
      kind: 'quickfix',
      edit: changes([fix.edit]),
      isPreferred: true,
      diagnostics: this.diagnostics().filter((d) => d.message === fix.title),
    }));
    if (this.oldServer) {
      return quickFixes;
    }
    const fixAll = this.fixAll.map((action) => ({
      title: action.kind,
      kind: action.kind,
      edit: changes(action.edits),
      data: action.data,
    }));
    // Without `only` the server offers quick fixes and nothing else.
    return [...fixAll, ...quickFixes].filter((action) => (only ?? ['quickfix']).includes(action.kind));
  }

  /** Apply the edits at once. VS Code refuses edits that overlap. */
  private applyEdit(edit: WorkspaceEdit): boolean {
    if (this.readOnly) {
      return false;
    }
    const edits = edit
      .get(this.documentUri)
      .map((e) => ({
        start: this.offsetAt(e.range.start),
        end: this.offsetAt(e.range.end),
        text: e.newText,
      }))
      .sort((a, b) => b.start - a.start);
    if (edits.some((e, i) => i > 0 && e.end > edits[i - 1].start)) {
      return false;
    }
    for (const e of edits) {
      this.text = this.text.slice(0, e.start) + e.text + this.text.slice(e.end);
    }
    return true;
  }

  private offsetAt(position: FixPosition): number {
    const before = this.text.split('\n').slice(0, position.line);
    return before.reduce((sum, line) => sum + line.length + 1, 0) + position.character;
  }

  /** The open document. */
  private document() {
    // A document shows its current text and version, also after a change.
    return Object.defineProperties(
      {
        uri: this.documentUri,
        fileName: this.documentUri.fsPath,
        getText: () => this.text,
        offsetAt: (position: FixPosition) => this.offsetAt(position),
      },
      {
        version: { get: () => this.textVersion },
        lineCount: { get: () => this.text.split('\n').length },
      }
    );
  }

  private readonly asAction = (action: ServerAction) => {
    const edit = new WorkspaceEdit();
    const edits =
      action.edit.documentChanges?.[0].edits ?? action.edit.changes![this.documentUri.toString()];
    edit.set(this.documentUri, edits.map((e) => ({
      range: new Range(e.range.start.line, e.range.start.character, e.range.end.line, e.range.end.character),
      newText: e.newText,
    })));
    return { ...action, kind: { value: action.kind }, edit };
  };

  private vscode(): unknown {
    const message = (text: string, ...buttons: unknown[]) => {
      this.shown.push(text);
      return Promise.resolve(buttons.find((button) => button === this.press));
    };
    const nothing = { dispose() {} };
    const channel = { appendLine() {}, show() {}, dispose() {} };
    const document = this.document();
    return {
      Range,
      Position,
      WorkspaceEdit,
      EventEmitter: class {
        event = () => nothing;
        fire() {}
      },
      TreeItem: class {},
      ThemeColor: class {},
      ThemeIcon: class {},
      CodeActionKind: { QuickFix: { value: 'quickfix' } },
      StatusBarAlignment: { Right: 2 },
      ProgressLocation: { Notification: 15 },
      QuickPickItemKind: { Separator: -1 },
      Uri: { parse: (text: string) => ({ toString: () => text }), file: uriOf },
      env: {
        openExternal: (uri: Uri) => {
          this.openedUrls.push(uri.toString());
          return Promise.resolve(true);
        },
      },
      window: {
        activeTextEditor: { document },
        createOutputChannel: () => channel,
        createStatusBarItem: () => ({ show() {}, dispose() {} }),
        createTreeView: () => nothing,
        showInformationMessage: message,
        showWarningMessage: message,
        showErrorMessage: message,
        showQuickPick: async (items: (string | { label: string })[], options?: { title?: string }) => {
          this.shown.push(options?.title ?? '');
          return items.find((item) => this.pick.test(typeof item === 'string' ? item : item.label));
        },
        withProgress: (_options: unknown, task: (progress: unknown) => unknown) =>
          task({ report() {} }),
      },
      commands: {
        registerCommand: (name: string, handler: (...args: unknown[]) => unknown) => {
          this.commands.set(name, handler);
          return nothing;
        },
        executeCommand: async (name: string) =>
          name === 'vscode.executeCodeActionProvider' ? this.codeActions() : undefined,
      },
      languages: {
        registerCodeLensProvider: () => nothing,
        onDidChangeDiagnostics: () => nothing,
        getDiagnostics: () => this.diagnostics(),
      },
      workspace: {
        workspaceFolders: [{ uri: uriOf(this.workspace) }],
        fs: { createDirectory: async () => undefined },
        onDidChangeConfiguration: () => nothing,
        createFileSystemWatcher: () => nothing,
        registerTextDocumentContentProvider: () => nothing,
        openTextDocument: async () =>
          this.reopenedAs === undefined ? document : { getText: () => this.reopenedAs },
        applyEdit: async (edit: WorkspaceEdit) => this.applyEdit(edit),
        getConfiguration: () => ({
          get: (key: string, fallback: unknown) => this.settings[key] ?? fallback,
          inspect: (key: string) => ({
            globalValue: this.settings[key],
            workspaceValue: this.workspaceSettings[key],
          }),
        }),
      },
    };
  }

  private languageClient(): unknown {
    const started = this.started;
    type Params = { context: { only: string[] } };
    const sendRequest = async (method: string, params: Params, ...token: unknown[]) => {
      if (token.length > 0 && !token[0]) {
        throw new Error('the server gets two parameters');
      }
      if (method !== 'textDocument/codeAction') {
        return null;
      }
      const actions = this.serverActions(params.context.only);
      this.whileWaiting();
      return actions;
    };
    const sendNotification = (method: string, params: { settings: unknown }) => {
      this.sent.push(method);
      if (method === 'workspace/didChangeConfiguration') {
        this.sentSettings = params.settings;
      }
    };
    const codeActionProvider = () =>
      this.oldServer
        ? { codeActionKinds: ['quickfix'] }
        : {
            codeActionKinds: [
              'quickfix',
              'source.fixAll.agnix',
              'source.agnix.fixAllSafe',
              'source.agnix.fixAllUnsafe',
            ],
          };
    const asAction = this.asAction;
    const setMiddleware = (middleware: FakeEditor['middleware']) => {
      this.middleware = middleware;
    };
    return {
      TransportKind: { stdio: 0 },
      LanguageClient: class {
        private running = false;
        readonly sendRequest = sendRequest;
        readonly code2ProtocolConverter = {
          asTextDocumentIdentifier: (document: { uri: Uri }) => ({ uri: document.uri.toString() }),
          asRange: (range: unknown) => range,
          asDiagnostics: async (diagnostics: unknown[]) => diagnostics,
        };
        readonly protocol2CodeConverter = {
          asCodeActionResult: async (actions: ServerAction[]) => actions.map(asAction),
        };
        get initializeResult() {
          return { capabilities: { codeActionProvider: codeActionProvider() } };
        }
        constructor(
          _id: string,
          _name: string,
          private readonly server: { run: { command: string } },
          options: { middleware?: FakeEditor['middleware'] }
        ) {
          setMiddleware(options.middleware);
        }
        async start() {
          started.push(this.server.run.command);
          this.running = true;
        }
        async stop() {
          this.running = false;
        }
        isRunning() {
          return this.running;
        }
        readonly sendNotification = sendNotification;
      },
    };
  }
}
