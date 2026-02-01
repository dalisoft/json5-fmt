#!/usr/bin/env node

import { chmodSync, existsSync, linkSync, renameSync, unlinkSync } from 'fs';
import { dirname, join } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const toPath = join(__dirname, '..', 'bin', 'json5-fmt');

/**
 * Detect if we're running under Yarn
 * @returns {boolean}
 */
function isYarn() {
  const { npm_config_user_agent } = process.env;
  if (npm_config_user_agent) {
    return /\byarn\//.test(npm_config_user_agent);
  }
  return false;
}

/**
 * Get the platform-specific binary path from optionalDependencies
 * @returns {string|null} Path to the native binary or null if not found
 */
async function getNativeBinaryPath() {
  try {
    const { getPlatformPackage, getBinaryName } =
      await import('./platform.mjs');
    const packageName = getPlatformPackage();
    const binaryName = getBinaryName();

    // Resolve the platform package from node_modules
    const packageJsonPath = new URL(
      `../node_modules/${packageName}/package.json`,
      import.meta.url
    );
    const packageDir = dirname(fileURLToPath(packageJsonPath));
    const binPath = join(packageDir, binaryName);

    if (existsSync(binPath)) {
      return binPath;
    }
  } catch (e) {
    // Platform not supported or package not installed
  }
  return null;
}

/**
 * Optimize the binary wrapper by replacing it with a hard link
 * This follows esbuild's approach for zero-overhead binary execution
 */
async function maybeOptimizePackage() {
  // Skip optimization in these cases:
  // - Windows (binary must be .exe, creates issues with bin scripts)
  // - Yarn (Berry doesn't support binary files, idempotency issues)
  if (process.platform === 'win32' || isYarn()) {
    return;
  }

  const nativeBinPath = await getNativeBinaryPath();
  if (!nativeBinPath) {
    // Platform package not installed or not supported
    // The JS wrapper will handle this
    return;
  }

  const tempPath = join(__dirname, '..', 'bin-json5-fmt');

  try {
    // Remove temp file if it exists from a previous failed install
    if (existsSync(tempPath)) {
      unlinkSync(tempPath);
    }

    // First create a hard link to a temporary file
    // This uses a hard link to avoid taking up additional space
    linkSync(nativeBinPath, tempPath);

    // Then atomically replace the target file
    // This ensures we never have a half-written file
    renameSync(tempPath, toPath);

    // Ensure the binary is executable
    try {
      chmodSync(toPath, 0o755);
    } catch {
      // chmod might fail on some file systems, but that's okay
    }

    // Clean up temp file if rename didn't remove it
    // (happens when source and dest are the same inode)
    if (existsSync(tempPath)) {
      unlinkSync(tempPath);
    }
  } catch (e) {
    // Optimization failed - that's okay, the JS wrapper will work
    // Clean up temp file if it exists
    try {
      if (existsSync(tempPath)) {
        unlinkSync(tempPath);
      }
    } catch {
      // Ignore cleanup errors
    }
  }
}

// Run the optimization
// Never fail the install - if optimization fails, the wrapper still works
maybeOptimizePackage().catch(() => {
  // Silent failure - the JS wrapper will handle execution
});
