#!/bin/bash

echo "Testing json5-fmt-lsp server..."
echo ""

LSP_PATH="/Users/dalisoft/Desktop/OS-npm-packages-rs/packages/json5-fmt-rs/target/release/json5-fmt-lsp"

if [ ! -f "$LSP_PATH" ]; then
    echo "❌ LSP binary not found at: $LSP_PATH"
    exit 1
fi

if [ ! -x "$LSP_PATH" ]; then
    echo "❌ LSP binary is not executable"
    exit 1
fi

echo "✅ LSP binary found and executable"
echo "Path: $LSP_PATH"
echo "Size: $(ls -lh "$LSP_PATH" | awk '{print $5}')"
echo ""

# Test LSP server with initialize request
echo "Testing LSP server with initialize request..."
echo ""

# Create test input
TEST_INPUT='Content-Length: 185\r\n\r\n{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{"textDocument":{"formatting":{"dynamicRegistration":true}}}}}'

# Send to LSP server (will hang waiting for input, so timeout after 2 seconds)
echo "$TEST_INPUT" | timeout 2 "$LSP_PATH" 2>&1 || true

echo ""
echo "If you see JSON output above, the LSP server is working!"
echo ""
echo "Next: Reload VSCode and check the Output panel"
