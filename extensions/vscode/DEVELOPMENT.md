# VSCode Extension Development Guide

## Quick Start for Developers

### Directory Structure
```
packages/json5-fmt-vscode/
├── package.json        # Extension manifest
├── tsconfig.json       # TypeScript configuration
├── src/
│   └── extension.ts    # Main extension code
├── out/                # Compiled JavaScript (generated)
├── README.md           # Marketplace description
├── CHANGELOG.md        # Version history
└── .vscodeignore       # Files excluded from package
```

### Build Commands

```bash
# Install dependencies
npm install

# Compile TypeScript
npm run compile

# Watch mode (auto-compile on save)
npm run watch

# Package extension (.vsix file)
npm run package

# Publish to marketplace
npm run publish
```

### Testing the Extension Locally

1. **Open in VSCode**:
   ```bash
   cd packages/json5-fmt-vscode
   code .
   ```

2. **Press F5** to launch Extension Development Host

3. **Open a JSON file** in the development window

4. **Test formatting**:
   - Press `Shift+Alt+F` (or `Shift+Option+F` on macOS)
   - Or right-click → "Format Document"

### Prerequisites

The extension requires the LSP server binary. It will search in this order:

1. **Bundled binary**: `bin/json5-fmt-lsp` (for production)
2. **Development path**: `../json5-fmt-rs/target/release/json5-fmt-lsp`
3. **System PATH**: `json5-fmt-lsp` command

For development, build the LSP server first:
```bash
cd ../json5-fmt-rs
cargo build --release -p json5-fmt-lsp
```

### Debugging

Enable LSP server tracing in VSCode settings:
```json
{
  "json5-fmt.trace.server": "verbose"
}
```

View logs in: **Output panel** → **json5-fmt Language Server**

### Package Structure

The extension uses `vscode-languageclient` to communicate with the LSP server:

```
User opens JSON file
        ↓
VSCode Extension activates
        ↓
Extension spawns json5-fmt-lsp process
        ↓
Communication via stdin/stdout (LSP protocol)
        ↓
User triggers format
        ↓
Extension sends format request to LSP
        ↓
LSP returns formatted text
        ↓
Extension applies changes to document
```

### Publishing to Marketplace

1. **Create publisher** (one-time):
   ```bash
   vsce create-publisher dalisoft
   ```

2. **Login**:
   ```bash
   vsce login dalisoft
   ```

3. **Package**:
   ```bash
   npm run package
   ```

4. **Publish**:
   ```bash
   npm run publish
   ```

Or publish directly:
```bash
vsce publish
```

### Testing the Packaged Extension

```bash
# Create .vsix package
npm run package

# Install locally
code --install-extension json5-fmt-vscode-0.1.0.vsix
```

### CI/CD Integration

For automated publishing, create a Personal Access Token:

1. Go to https://dev.azure.com/dalisoft
2. Create PAT with "Marketplace (Publish)" scope
3. Set environment variable:
   ```bash
   export VSCE_PAT=your-token
   vsce publish
   ```

## Architecture

### Extension Activation

The extension activates when:
- A JSON/JSON5/JSONC file is opened
- VSCode starts with a JSON file already open

### LSP Server Lifecycle

1. **Startup**: Extension finds and spawns LSP binary
2. **Initialize**: LSP negotiates capabilities with VSCode
3. **Running**: LSP handles format requests
4. **Shutdown**: Clean stop when VSCode closes

### Error Handling

- **Binary not found**: Shows error message with instructions
- **LSP crash**: Extension automatically restarts server
- **Format error**: Shows error in Output panel

## Troubleshooting

### Extension not activating

Check VSCode Developer Tools:
- `Help` → `Toggle Developer Tools`
- Look for errors in Console

### LSP server not found

Ensure the binary is built and in the correct location:
```bash
ls ../json5-fmt-rs/target/release/json5-fmt-lsp
```

### Format not working

1. Check Output panel: `json5-fmt Language Server`
2. Enable verbose logging in settings
3. Verify file type is supported (JSON/JSON5/JSONC)

## File Descriptions

### package.json
- Extension manifest
- Defines capabilities, activation events, settings
- Lists dependencies

### src/extension.ts
- Main entry point
- Implements `activate()` and `deactivate()`
- Manages LSP client lifecycle
- Handles binary discovery

### tsconfig.json
- TypeScript compiler configuration
- Targets CommonJS for Node.js compatibility

### .vscodeignore
- Excludes source files and dev dependencies from package
- Reduces extension size

## Next Steps

### Features to Add

1. **Auto-download binary**: Download platform-specific binary on first run
2. **Configuration UI**: Settings panel for formatter options
3. **Diagnostics**: Show syntax errors inline
4. **Code actions**: Quick fixes for common issues

### Maintenance

- Update dependencies regularly
- Test on all platforms (macOS, Linux, Windows)
- Monitor VSCode API changes
- Respond to user feedback

## Resources

- [VSCode Extension API](https://code.visualstudio.com/api)
- [LSP Specification](https://microsoft.github.io/language-server-protocol/)
- [vscode-languageclient](https://www.npmjs.com/package/vscode-languageclient)
- [Extension Guidelines](https://code.visualstudio.com/api/references/extension-guidelines)
