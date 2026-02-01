import { readFileSync } from 'fs';
import { execSync } from 'child_process';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

/**
 * Detect if the system uses musl libc (Alpine Linux, etc.)
 * @returns {boolean}
 */
export function isMusl() {
  if (!process.report || typeof process.report.getReport !== 'function') {
    try {
      const lddPath = execSync('which ldd').toString().trim();
      return readFileSync(lddPath, 'utf8').includes('musl');
    } catch (e) {
      return true;
    }
  } else {
    const { glibcVersionRuntime } = process.report.getReport().header;
    return !glibcVersionRuntime;
  }
}

/**
 * Get the platform-specific package name
 * @returns {string} Package name like 'json5-fmt-rs-darwin-arm64'
 */
export function getPlatformPackage() {
  const { platform, arch } = process;

  switch (platform) {
    case 'darwin':
      switch (arch) {
        case 'x64':
          return 'json5-fmt-rs-darwin-x64';
        case 'arm64':
          return 'json5-fmt-rs-darwin-arm64';
        default:
          throw new Error(`Unsupported architecture on macOS: ${arch}`);
      }
    case 'linux':
      switch (arch) {
        case 'x64':
          return isMusl() ? 'json5-fmt-rs-linux-x64-musl' : 'json5-fmt-rs-linux-x64-gnu';
        case 'arm64':
          return isMusl() ? 'json5-fmt-rs-linux-arm64-musl' : 'json5-fmt-rs-linux-arm64-gnu';
        default:
          throw new Error(`Unsupported architecture on Linux: ${arch}`);
      }
    case 'win32':
      switch (arch) {
        case 'x64':
          return 'json5-fmt-rs-win32-x64-msvc';
        default:
          throw new Error(`Unsupported architecture on Windows: ${arch}`);
      }
    default:
      throw new Error(`Unsupported platform: ${platform}`);
  }
}

/**
 * Get the binary name for the current platform
 * @returns {string} Binary name like 'json5-fmt' or 'json5-fmt.exe'
 */
export function getBinaryName() {
  return process.platform === 'win32' ? 'json5-fmt.exe' : 'json5-fmt';
}

/**
 * Get the path to the platform-specific binary
 * @returns {string} Absolute path to the binary
 */
export function getBinaryPath() {
  const packageName = getPlatformPackage();
  const binaryName = getBinaryName();

  try {
    // Try to resolve from optionalDependencies
    const packageJsonPath = new URL(`../../node_modules/${packageName}/package.json`, import.meta.url);
    const packageDir = dirname(fileURLToPath(packageJsonPath));
    return join(packageDir, binaryName);
  } catch (e) {
    throw new Error(`Platform package ${packageName} not found. This platform may not be supported.`);
  }
}
