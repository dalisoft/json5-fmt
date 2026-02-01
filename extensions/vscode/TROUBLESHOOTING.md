# Troubleshooting VSCode Extension

## Check if Extension is Installed

```bash
code --list-extensions | grep json5-fmt
# Should show: dalisoft.json5-fmt-vscode
```

## Check Extension Logs

1. Open VSCode
2. View → Output
3. Select "json5-fmt Language Server" from dropdown
4. Look for startup messages

## Test LSP Server Manually

```bash
# Test if LSP binary works
cd /Users/dalisoft/Desktop/OS-npm-packages-rs/packages/json5-fmt-rs/target/release
./json5-fmt-lsp
# Should wait for input (LSP protocol via stdin/stdout)
# Press Ctrl+C to exit
```

## Check Extension Path Resolution

The extension looks for the LSP binary in this order:

1. `extension/bin/json5-fmt-lsp-{platform}-{arch}`
2. `../json5-fmt-rs/target/release/json5-fmt-lsp` (dev path)
3. System PATH

Current dev path check:
```bash
ls -lh /Users/dalisoft/Desktop/OS-npm-packages-rs/packages/json5-fmt-vscode/../json5-fmt-rs/target/release/json5-fmt-lsp
```

## Enable Verbose Logging

Add to your `.vscode/settings.json`:
```json
{
  "json5-fmt.trace.server": "verbose"
}
```

Then check Output panel for detailed LSP communication.

## Verify Extension Activation

The extension should activate automatically when you open a JSON file. Check:

1. Open VSCode
2. Open any `.json` file
3. Look for notification: "json5-fmt formatter is ready!"
4. If you see an error instead, check the error message

## Common Issues

### Extension not activating
- Make sure you've reloaded VSCode after installation
- Check that the extension is enabled (not disabled)

### LSP server not found
- Verify the binary exists: `ls ../json5-fmt-rs/target/release/json5-fmt-lsp`
- Make sure it's executable: `chmod +x ../json5-fmt-rs/target/release/json5-fmt-lsp`

### Formatter not showing in list
- The LSP client should automatically register formatting capabilities
- Make sure the LSP server is actually starting (check logs)
- Try reloading VSCode: Cmd+Shift+P → "Developer: Reload Window"

## Force Reinstall

```bash
# Remove extension completely
code --uninstall-extension dalisoft.json5-fmt-vscode

# Reinstall
code --install-extension /Users/dalisoft/Desktop/OS-npm-packages-rs/packages/json5-fmt-vscode/json5-fmt-vscode-0.1.0.vsix

# Reload VSCode
# Cmd+Shift+P → "Developer: Reload Window"
```

## Check if Formatter is Registered

Open Command Palette (Cmd+Shift+P) and type "Format Document With..."
- You should see "json5-fmt Language Server" in the list
- If not, the LSP server isn't properly registering its capabilities
