import * as path from 'node:path';
import * as fs from 'node:fs';
import { ExtensionContext, workspace, window } from 'vscode';
import {
  LanguageClient,
  LanguageClientOptions,
  ServerOptions,
  TransportKind,
} from 'vscode-languageclient/node';

let client: LanguageClient | undefined;

export async function activate(context: ExtensionContext) {
  const config = workspace.getConfiguration('json5-fmt');

  if (!config.get('enable', true)) {
    return;
  }

  // Get path to LSP server binary
  const serverPath = await getServerPath(context);

  if (!serverPath) {
    window.showErrorMessage(
      'json5-fmt: LSP server not found. Please install json5-fmt-lsp binary or add it to PATH.'
    );
    return;
  }

  const env = { ...process.env };

  const serverOptions: ServerOptions = {
    run: { command: serverPath, transport: TransportKind.stdio, options: { env } },
    debug: { command: serverPath, transport: TransportKind.stdio, options: { env } },
  };

  const clientOptions: LanguageClientOptions = {
    documentSelector: [
      { scheme: 'file', language: 'json' },
      { scheme: 'file', language: 'jsonc' },
      { scheme: 'file', language: 'json5' },
      { scheme: 'file', language: 'jsona' },
    ],
    synchronize: {
      fileEvents: workspace.createFileSystemWatcher('**/*.{json,jsonc,json5,jsona}'),
    },
  };

  client = new LanguageClient(
    'json5-fmt',
    'json5-fmt Language Server',
    serverOptions,
    clientOptions
  );

  try {
    await client.start();
    window.showInformationMessage('json5-fmt formatter is ready!');
  } catch (error) {
    window.showErrorMessage(`json5-fmt: Failed to start LSP server: ${error}`);
  }
}

export function deactivate(): Thenable<void> | undefined {
  if (!client) {
    return undefined;
  }
  return client.stop();
}

async function getServerPath(context: ExtensionContext): Promise<string | null> {
  // 1. Check bundled binary (simple name)
  const bundledPath = path.join(context.extensionPath, 'bin', 'json5-fmt-lsp');
  if (await fileExists(bundledPath)) {
    return bundledPath;
  }

  // 2. Check bundled binary (platform-specific name)
  const platformBundledPath = path.join(context.extensionPath, 'bin', getServerBinaryName());
  if (await fileExists(platformBundledPath)) {
    return platformBundledPath;
  }

  // 3. Check in PATH
  const globalPath = await findInPath('json5-fmt-lsp');
  if (globalPath) {
    return globalPath;
  }

  return null;
}

function getServerBinaryName(): string {
  const platform = process.platform;
  const arch = process.arch;

  if (platform === 'darwin' && arch === 'arm64') return 'json5-fmt-lsp-darwin-arm64';
  if (platform === 'darwin' && arch === 'x64') return 'json5-fmt-lsp-darwin-x64';
  if (platform === 'linux' && arch === 'x64') return 'json5-fmt-lsp-linux-x64';
  if (platform === 'linux' && arch === 'arm64') return 'json5-fmt-lsp-linux-arm64';
  if (platform === 'win32' && arch === 'x64') return 'json5-fmt-lsp-win32-x64.exe';

  return 'json5-fmt-lsp';
}

async function fileExists(filePath: string): Promise<boolean> {
  try {
    await fs.promises.access(filePath, fs.constants.X_OK);
    return true;
  } catch {
    return false;
  }
}

async function findInPath(command: string): Promise<string | null> {
  const pathEnv = process.env.PATH || '';
  const pathDirs = pathEnv.split(path.delimiter);

  for (const dir of pathDirs) {
    const fullPath = path.join(dir, command);
    if (await fileExists(fullPath)) {
      return fullPath;
    }
  }

  return null;
}
