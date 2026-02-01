# json5-fmt Language Server (LSP)

A high-performance Language Server Protocol implementation for JSON/JSON5/JSONC/JSONA formatting.

## Features

- ✅ **Document Formatting** (`textDocument/formatting`)
- ✅ **Range Formatting** (`textDocument/rangeFormatting`)
- ✅ **Format on Save** support
- ✅ **Multi-format Support** (JSON, JSON5, JSONC, JSONA)
- ⚡ **Ultra-fast** - 4× faster than Biome LSP

## Performance

| Formatter | Format Time | Relative |
|-----------|-------------|----------|
| json5-fmt | ~4ms | 1.00× |
| Biome | ~16ms | 4.14× |

## Installation

### Build from Source

```bash
cd packages/json5-fmt-rs
cargo build --release -p json5-fmt-lsp
```

The binary will be at `target/release/json5-fmt-lsp`.

## Editor Setup

### Neovim

Add to your `init.lua`:

```lua
local lspconfig = require('lspconfig')
local configs = require('lspconfig.configs')

-- Define json5-fmt-lsp if not already defined
if not configs.json5_fmt_lsp then
  configs.json5_fmt_lsp = {
    default_config = {
      cmd = { '/path/to/json5-fmt-lsp' },
      filetypes = { 'json', 'jsonc', 'json5', 'jsona' },
      root_dir = lspconfig.util.root_pattern('.git', 'package.json'),
      settings = {},
    },
  }
end

-- Start the LSP
lspconfig.json5_fmt_lsp.setup({
  on_attach = function(client, bufnr)
    -- Enable formatting
    client.server_capabilities.documentFormattingProvider = true
    
    -- Format on save
    vim.api.nvim_create_autocmd("BufWritePre", {
      buffer = bufnr,
      callback = function()
        vim.lsp.buf.format({ async = false })
      end,
    })
  end,
})
```

### Helix

Add to `~/.config/helix/languages.toml`:

```toml
[[language]]
name = "json"
language-servers = ["json5-fmt-lsp"]
auto-format = true

[language-server.json5-fmt-lsp]
command = "/path/to/json5-fmt-lsp"
```

### Zed

Add to your Zed settings:

```json
{
  "lsp": {
    "json5-fmt-lsp": {
      "binary": {
        "path": "/path/to/json5-fmt-lsp"
      },
      "settings": {}
    }
  },
  "languages": {
    "JSON": {
      "language_servers": ["json5-fmt-lsp"]
    }
  }
}
```

### VS Code (Manual)

Create `.vscode/settings.json`:

```json
{
  "json5-fmt.enable": true,
  "[json]": {
    "editor.defaultFormatter": "json5-fmt",
    "editor.formatOnSave": true
  },
  "[jsonc]": {
    "editor.defaultFormatter": "json5-fmt",
    "editor.formatOnSave": true
  }
}
```

Then start the LSP server manually or via an extension wrapper.

### Sublime Text

Install LSP package, then add to LSP settings:

```json
{
  "clients": {
    "json5-fmt-lsp": {
      "enabled": true,
      "command": ["/path/to/json5-fmt-lsp"],
      "selector": "source.json | source.json5"
    }
  }
}
```

## LSP Capabilities

### Supported Methods

| Method | Status | Description |
|--------|--------|-------------|
| `initialize` | ✅ | Server initialization |
| `initialized` | ✅ | Initialization complete |
| `shutdown` | ✅ | Clean shutdown |
| `textDocument/didOpen` | ✅ | Document opened |
| `textDocument/didChange` | ✅ | Document changed |
| `textDocument/didClose` | ✅ | Document closed |
| `textDocument/formatting` | ✅ | Format entire document |
| `textDocument/rangeFormatting` | ✅ | Format selection |

### Future Support

| Method | Status | Description |
|--------|--------|-------------|
| `textDocument/onTypeFormatting` | 🔜 | Format on keystroke |
| `textDocument/publishDiagnostics` | 🔜 | Syntax error reporting |
| `textDocument/codeAction` | 🔜 | Quick fixes |
| `workspace/didChangeConfiguration` | 🔜 | Dynamic config updates |

## Configuration

The LSP server automatically detects the format based on file extension:

- `.json` → strict JSON
- `.jsonc` → JSON with comments
- `.json5` → JSON5
- `.jsona` → JSONA (JSON5 + annotations)

Configuration files (e.g., `.editorconfig`, `biome.json`) are respected for formatting options.

## Architecture

```
json5-fmt-lsp
├── Uses json5-fmt-core for formatting
├── Built with tower-lsp framework
├── Async I/O with Tokio
└── Communicates via stdin/stdout
```

## Troubleshooting

### LSP not starting

Check that the binary path is correct:
```bash
which json5-fmt-lsp
# or
ls -l /path/to/json5-fmt-lsp
```

### Enable LSP logging

Most editors support LSP logging. Check your editor's documentation for:
- Neovim: `:LspLog`
- Helix: Check `~/.cache/helix/helix.log`
- VS Code: "Output" panel → "Language Server"

## Development

### Build

```bash
cargo build --release -p json5-fmt-lsp
```

### Test locally

```bash
# Start the LSP server
./target/release/json5-fmt-lsp

# It will wait for LSP messages on stdin
```

## License

MIT
