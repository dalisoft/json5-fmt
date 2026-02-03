import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('..', import.meta.url));

function readJson(path) {
  return JSON.parse(readFileSync(path, 'utf8'));
}

function readFile(path) {
  return readFileSync(path, 'utf8');
}

function extractWorkspaceVersion(toml) {
  const match = toml.match(/\[workspace\.package\][\s\S]*?^\s*version\s*=\s*"([^"]+)"/m);
  if (!match) return null;
  return match[1];
}


function fail(message) {
  console.error(`Version check failed: ${message}`);
  process.exitCode = 1;
}

const rootPackage = readJson(join(ROOT, 'package.json'));
const rootVersion = rootPackage.version;

if (!rootVersion) {
  fail('root package.json is missing version');
}

const workspaceToml = readFile(join(ROOT, 'Cargo.toml'));
const workspaceVersion = extractWorkspaceVersion(workspaceToml);

if (!workspaceVersion) {
  fail('Cargo.toml workspace.package version not found');
} else if (workspaceVersion !== rootVersion) {
  fail(`Cargo.toml workspace version (${workspaceVersion}) does not match root package.json (${rootVersion})`);
}

const npmPackage = readJson(join(ROOT, 'npm', 'package.json'));
if (npmPackage.version !== rootVersion) {
  fail(`npm/package.json version (${npmPackage.version}) does not match root package.json (${rootVersion})`);
}
if (npmPackage.optionalDependencies) {
  for (const [name, version] of Object.entries(npmPackage.optionalDependencies)) {
    if (typeof version === 'string' && version !== rootVersion) {
      fail(`npm optional dependency ${name} version (${version}) does not match root package.json (${rootVersion})`);
    }
  }
}

const vscodePackage = readJson(join(ROOT, 'extensions', 'vscode', 'package.json'));
if (vscodePackage.version !== rootVersion) {
  fail(`extensions/vscode/package.json version (${vscodePackage.version}) does not match root package.json (${rootVersion})`);
}

if (process.exitCode) {
  process.exit(process.exitCode);
}

console.log(`Version check passed: ${rootVersion}`);
