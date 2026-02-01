const { existsSync, readFileSync } = require('fs')
const { join } = require('path')

const { platform, arch } = process

let nativeBinding = null
let localFileExisted = false
let loadError = null

function isMusl() {
  if (!process.report || typeof process.report.getReport !== 'function') {
    try {
      const lddPath = require('child_process').execSync('which ldd').toString().trim()
      return readFileSync(lddPath, 'utf8').includes('musl')
    } catch (e) {
      return true
    }
  } else {
    const { glibcVersionRuntime } = process.report.getReport().header
    return !glibcVersionRuntime
  }
}

switch (platform) {
  case 'darwin':
    switch (arch) {
      case 'x64':
        localFileExisted = existsSync(join(__dirname, 'json5-fmt-napi.darwin-x64.node'))
        try {
          if (localFileExisted) {
            nativeBinding = require('./json5-fmt-napi.darwin-x64.node')
          } else {
            nativeBinding = require('json5-fmt-rs-darwin-x64')
          }
        } catch (e) {
          loadError = e
        }
        break
      case 'arm64':
        localFileExisted = existsSync(join(__dirname, 'json5-fmt-napi.darwin-arm64.node'))
        try {
          if (localFileExisted) {
            nativeBinding = require('./json5-fmt-napi.darwin-arm64.node')
          } else {
            nativeBinding = require('json5-fmt-rs-darwin-arm64')
          }
        } catch (e) {
          loadError = e
        }
        break
      default:
        throw new Error(`Unsupported architecture on macOS: ${arch}`)
    }
    break
  case 'linux':
    switch (arch) {
      case 'x64':
        if (isMusl()) {
          localFileExisted = existsSync(join(__dirname, 'json5-fmt-napi.linux-x64-musl.node'))
          try {
            if (localFileExisted) {
              nativeBinding = require('./json5-fmt-napi.linux-x64-musl.node')
            } else {
              nativeBinding = require('json5-fmt-rs-linux-x64-musl')
            }
          } catch (e) {
            loadError = e
          }
        } else {
          localFileExisted = existsSync(join(__dirname, 'json5-fmt-napi.linux-x64-gnu.node'))
          try {
            if (localFileExisted) {
              nativeBinding = require('./json5-fmt-napi.linux-x64-gnu.node')
            } else {
              nativeBinding = require('json5-fmt-rs-linux-x64-gnu')
            }
          } catch (e) {
            loadError = e
          }
        }
        break
      case 'arm64':
        if (isMusl()) {
          localFileExisted = existsSync(join(__dirname, 'json5-fmt-napi.linux-arm64-musl.node'))
          try {
            if (localFileExisted) {
              nativeBinding = require('./json5-fmt-napi.linux-arm64-musl.node')
            } else {
              nativeBinding = require('json5-fmt-rs-linux-arm64-musl')
            }
          } catch (e) {
            loadError = e
          }
        } else {
          localFileExisted = existsSync(join(__dirname, 'json5-fmt-napi.linux-arm64-gnu.node'))
          try {
            if (localFileExisted) {
              nativeBinding = require('./json5-fmt-napi.linux-arm64-gnu.node')
            } else {
              nativeBinding = require('json5-fmt-rs-linux-arm64-gnu')
            }
          } catch (e) {
            loadError = e
          }
        }
        break
      default:
        throw new Error(`Unsupported architecture on Linux: ${arch}`)
    }
    break
  case 'win32':
    switch (arch) {
      case 'x64':
        localFileExisted = existsSync(join(__dirname, 'json5-fmt-napi.win32-x64-msvc.node'))
        try {
          if (localFileExisted) {
            nativeBinding = require('./json5-fmt-napi.win32-x64-msvc.node')
          } else {
            nativeBinding = require('json5-fmt-rs-win32-x64-msvc')
          }
        } catch (e) {
          loadError = e
        }
        break
      default:
        throw new Error(`Unsupported architecture on Windows: ${arch}`)
    }
    break
  default:
    throw new Error(`Unsupported platform: ${platform}`)
}

if (!nativeBinding) {
  if (loadError) {
    throw loadError
  }
  throw new Error(`Failed to load native binding`)
}

const { formatSync, checkSync, formatJson, formatJsonc, formatJson5, formatJsona } = nativeBinding

module.exports.formatSync = formatSync
module.exports.checkSync = checkSync
module.exports.formatJson = formatJson
module.exports.formatJsonc = formatJsonc
module.exports.formatJson5 = formatJson5
module.exports.formatJsona = formatJsona
