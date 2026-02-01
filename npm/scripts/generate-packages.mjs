#!/usr/bin/env node

/**
 * Generate platform-specific package.json files for publishing
 * This script should be run after building all platform binaries
 */

import { readFileSync, writeFileSync, mkdirSync, existsSync, copyFileSync, chmodSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const ROOT = join(__dirname, '..');
const NPM_DIR = join(ROOT, 'npm');

// Platform configurations
const PLATFORMS = [
  { name: 'darwin-arm64', os: 'darwin', cpu: 'arm64', triple: 'aarch64-apple-darwin' },
  { name: 'darwin-x64', os: 'darwin', cpu: 'x64', triple: 'x86_64-apple-darwin' },
  { name: 'linux-x64-gnu', os: 'linux', cpu: 'x64', triple: 'x86_64-unknown-linux-gnu' },
  { name: 'linux-x64-musl', os: 'linux', cpu: 'x64', triple: 'x86_64-unknown-linux-musl' },
  { name: 'linux-arm64-gnu', os: 'linux', cpu: 'arm64', triple: 'aarch64-unknown-linux-gnu' },
  { name: 'linux-arm64-musl', os: 'linux', cpu: 'arm64', triple: 'aarch64-unknown-linux-musl' },
  { name: 'win32-x64-msvc', os: 'win32', cpu: 'x64', triple: 'x86_64-pc-windows-msvc' },
];

// Read the root package.json for shared metadata
const rootPackage = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8'));
const { version, description, license, author, repository, homepage, bugs } = rootPackage;

/**
 * Generate a platform-specific package
 */
function generatePlatformPackage(platform) {
  const packageName = `json5-fmt-rs-${platform.name}`;
  const packageDir = join(NPM_DIR, packageName);
  
  console.log(`\nGenerating ${packageName}...`);

  // Create package directory
  if (!existsSync(packageDir)) {
    mkdirSync(packageDir, { recursive: true });
  }

  // Determine binary name and source
  const ext = platform.os === 'win32' ? '.exe' : '';
  const binaryName = `json5-fmt${ext}`;
  const binarySource = join(ROOT, 'target', 'release', binaryName);
  const binaryDest = join(packageDir, binaryName);

  // Check if binary exists
  if (!existsSync(binarySource)) {
    console.error(`  ❌ Binary not found: ${binarySource}`);
    console.error(`     Run: cargo build --release --target ${platform.triple}`);
    return false;
  }

  // Copy binary
  console.log(`  📦 Copying binary: ${binaryName}`);
  copyFileSync(binarySource, binaryDest);
  if (platform.os !== 'win32') {
    chmodSync(binaryDest, 0o755);
  }

  // Generate package.json
  const packageJson = {
    name: packageName,
    version,
    description: `${description} - ${platform.os}/${platform.cpu} binary`,
    license,
    ...(author && { author }),
    ...(repository && { repository }),
    ...(homepage && { homepage }),
    ...(bugs && { bugs }),
    os: [platform.os],
    cpu: [platform.cpu],
    bin: {
      'json5-fmt': binaryName
    },
    files: [binaryName],
    publishConfig: {
      access: 'public'
    }
  };

  const packageJsonPath = join(packageDir, 'package.json');
  writeFileSync(packageJsonPath, JSON.stringify(packageJson, null, 2) + '\n');
  console.log(`  ✅ Generated: ${packageJsonPath}`);

  // Copy README
  const readmePath = join(ROOT, 'README.md');
  if (existsSync(readmePath)) {
    copyFileSync(readmePath, join(packageDir, 'README.md'));
  }

  return true;
}

/**
 * Main execution
 */
function main() {
  console.log('🏗️  Generating platform-specific packages...\n');

  // Create npm directory
  if (!existsSync(NPM_DIR)) {
    mkdirSync(NPM_DIR, { recursive: true });
  }

  let successCount = 0;
  let failCount = 0;

  for (const platform of PLATFORMS) {
    if (generatePlatformPackage(platform)) {
      successCount++;
    } else {
      failCount++;
    }
  }

  console.log(`\n📊 Summary: ${successCount} packages generated, ${failCount} failed`);
  
  if (failCount > 0) {
    console.log('\n⚠️  Some packages failed to generate. Build missing binaries first.');
    console.log('   Example: cargo build --release --target <triple>');
    process.exit(1);
  }

  console.log('\n✅ All platform packages generated successfully!');
  console.log('\n📝 Next steps:');
  console.log('   1. Review the packages in the npm/ directory');
  console.log('   2. Publish platform packages: cd npm/<package> && npm publish');
  console.log('   3. Update main package version if needed');
  console.log('   4. Publish main package: npm publish');
}

main();
