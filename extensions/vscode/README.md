# json5-fmt for Visual Studio Code

Ultra-fast JSON/JSON5/JSONC/JSONA formatter - **4× faster than Biome**!

## Features

- ⚡ **Blazing Fast** - 4× faster than Biome, 60× faster than Prettier
- 📦 **Tiny Binary** - Only 1.7MB
- 🎯 **Multi-Format Support** - JSON, JSON5, JSONC, JSONA
- 🚀 **Format on Save** - Automatic formatting
- 🔧 **Zero Configuration** - Works out of the box
- 💾 **Low Memory** - <10MB memory footprint

## Performance Comparison

| Formatter | Format Time | Relative Speed |
|-----------|-------------|----------------|
| **json5-fmt** | **3.9ms** | **1.00× (FASTEST)** ⚡ |
| Biome | 16.2ms | 4.14× slower |
| oxfmt | 238ms | 60× slower |
| Prettier | 246ms | 62× slower |

*Benchmark: 100 JSON files on Apple Silicon*

## Installation

1. Open VS Code
2. Press `Ctrl+P` / `Cmd+P`
3. Type `ext install dalisoft.json5-fmt`
4. Press Enter

## Usage

### Automatic Formatting

Enable format on save in your settings:

```json
{
  "[json]": {
    "editor.defaultFormatter": "dalisoft.json5-fmt",
    "editor.formatOnSave": true
  },
  "[jsonc]": {
    "editor.defaultFormatter": "dalisoft.json5-fmt",
    "editor.formatOnSave": true
  }
}
```

### Manual Formatting

- **Windows/Linux**: `Shift+Alt+F`
- **macOS**: `Shift+Option+F`
- **Command Palette**: `Format Document`

### Set as Default Formatter

1. Open a JSON file
2. Right-click in the editor
3. Select "Format Document With..."
4. Choose "json5-fmt"
5. Click "Configure Default Formatter..."

## Supported File Types

- `.json` - Standard JSON
- `.jsonc` - JSON with Comments
- `.json5` - JSON5
- `.jsona` - JSONA (JSON5 with annotations)

## Extension Settings

- `json5-fmt.enable`: Enable/disable the formatter (default: `true`)
- `json5-fmt.trace.server`: LSP server trace level (default: `off`)

## Requirements

The extension will automatically find the LSP server in the following order:

1. Bundled with the extension (if available)
2. Development path (for contributors)
3. System PATH

For manual installation of the LSP server:
```bash
cargo install json5-fmt-lsp
```

## Known Issues

- Range formatting currently formats the entire document (fix coming soon)

## Release Notes

### 0.1.0

Initial release:
- Document formatting support
- Format on save
- Multi-format support (JSON/JSON5/JSONC/JSONA)
- LSP server integration

## Contributing

Contributions are welcome! Please visit our [GitHub repository](https://github.com/dalisoft/json5-fmt).

## License

MIT

---

**Enjoy lightning-fast JSON formatting!** ⚡
