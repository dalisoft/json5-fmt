#!/usr/bin/env node

const path = require('path');
const fs = require('fs');

console.log('=== json5-fmt VSCode Extension Diagnostics ===\n');

// Check extension directory
const extDir = __dirname;
console.log(`Extension directory: ${extDir}`);

// Check if compiled output exists
const outPath = path.join(extDir, 'out', 'extension.js');
console.log(`\nCompiled extension: ${fs.existsSync(outPath) ? '✅' : '❌'} ${outPath}`);

// Check for LSP binary
const devLspPath = path.join(extDir, '..', 'json5-fmt-rs', 'target', 'release', 'json5-fmt-lsp');
console.log(`\nLSP binary (dev): ${fs.existsSync(devLspPath) ? '✅' : '❌'} ${devLspPath}`);

if (fs.existsSync(devLspPath)) {
  const stats = fs.statSync(devLspPath);
  const isExecutable = (stats.mode & fs.constants.S_IXUSR) !== 0;
  console.log(`  Executable: ${isExecutable ? '✅' : '❌'}`);
  console.log(`  Size: ${(stats.size / 1024 / 1024).toFixed(2)} MB`);
}

// Check package.json
const pkgPath = path.join(extDir, 'package.json');
const pkg = JSON.parse(fs.readFileSync(pkgPath, 'utf8'));
console.log(`\nExtension ID: ${pkg.publisher}.${pkg.name}`);
console.log(`Version: ${pkg.version}`);
console.log(`Main: ${pkg.main}`);

// Check if .vsix exists
const vsixFiles = fs.readdirSync(extDir).filter(f => f.endsWith('.vsix'));
console.log(`\n.vsix files: ${vsixFiles.length > 0 ? '✅' : '❌'}`);
vsixFiles.forEach(f => {
  const vsixPath = path.join(extDir, f);
  const stats = fs.statSync(vsixPath);
  console.log(`  ${f} (${(stats.size / 1024).toFixed(2)} KB)`);
});

console.log('\n=== Next Steps ===');
console.log('1. Reload VSCode: Cmd+Shift+P → "Developer: Reload Window"');
console.log('2. Open a .json file');
console.log('3. Check Output panel → "json5-fmt Language Server"');
console.log('4. Try formatting: Cmd+Shift+P → "Format Document"');
