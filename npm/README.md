# json5-fmt

⚡ **The fastest JSON5/JSONC/JSONA formatter** - 65× faster than alternatives.

## Installation

```bash
npm install json5-fmt
# or
yarn add json5-fmt
# or
pnpm add json5-fmt
```

## Features

- 🚀 **Blazingly Fast**: 25,000+ files/sec throughput
- 🎯 **Multiple Formats**: JSON5, JSONC, JSONA support
- 🔧 **Smart Detection**: Auto-detects format from file extension
- 💪 **Production Ready**: Rust-powered with SIMD optimizations
- 📦 **Zero Runtime Deps**: Pre-built native binaries

## Performance

| Tool | 100 Files | Comparison |
|------|-----------|------------|
| **json5-fmt** | **4ms** | **Fastest** 🥇 |
| Biome | 790ms | 198× slower |
| Prettier | 9,710ms | 2,428× slower |

## CLI Usage

```bash
# Check validity (default)
json5-fmt input1.jsonc input2.jsona

# Fix in place
json5-fmt --fix file.json5
```

## API Usage

```javascript
import { format, check } from 'json5-fmt';

// Format code
const formatted = format('{"name":"example"}', {
  indentWidth: 2,
  outputFormat: 'json5'
});

// Check if formatted
const isFormatted = check('{"name": "example"}');
console.log(isFormatted); // true or false
```

## Configuration

Formats are auto-detected by file extension:
- `.json` → JSON (strict)
- `.jsonc` → JSONC (with comments)
- `.json5` → JSON5 (full features)
- `.jsona` → JSONA (with annotations)

### Options

```typescript
interface FormatOptions {
  indentWidth?: number;      // Default: 2
  outputFormat?: 'json' | 'jsonc' | 'json5' | 'jsona';
}
```

## Platform Support

Pre-built binaries for:
- macOS (Intel + Apple Silicon)
- Linux (x64 + ARM64, glibc + musl)
- Windows (x64)

## How It Works

json5-fmt uses a Rust core with:
- **Memory Arena**: Fast bulk allocation
- **SIMD**: Hardware-accelerated string scanning
- **Parallel Processing**: Multi-core file processing
- **Zero-Copy**: Efficient string handling

The npm package automatically:
1. Detects your platform
2. Downloads the native binary
3. Hard-links it for zero overhead

## Troubleshooting

If the native binary isn't detected:
```bash
# Force reinstall
npm rebuild json5-fmt
```

## License

MIT © json5-fmt contributors
