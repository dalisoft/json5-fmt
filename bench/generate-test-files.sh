#!/bin/sh
set -eu

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
FILES_DIR="$SCRIPT_DIR/files"

if [ -n "${1-}" ]; then
  NUM_FILES="${1-}"
elif [ -z "${1-}" ]; then
  NUM_FILES=100
fi

# Create directory if it doesn't exist
mkdir -p "$FILES_DIR"

# Template JSON content (biome config)
TEMPLATE=$(cat <<'EOF'
{
  "$schema": "https://biomejs.dev/schemas/2.3.11/schema.json",
  "formatter": {
    "enabled": true,
    "formatWithErrors": false,
    "lineWidth": 80,
    "indentStyle": "space",
    "indentWidth": 2,
    "lineEnding": "lf"
  },
  "vcs": { "enabled": true, "clientKind": "git", "useIgnoreFile": true },
  "linter": { "enabled": false },
  "javascript": {
    "formatter": {
      "enabled": true,
      "quoteStyle": "single",
      "trailingCommas": "none",
      "arrowParentheses": "always",
      "bracketSpacing": true,
      "bracketSameLine": true
    }
  },
  "json": {
    "parser": { "allowComments": true, "allowTrailingCommas": false },
    "formatter": { "enabled": true }
  }
}
EOF
)

# Generate test files
echo "Generating $NUM_FILES test files in $FILES_DIR..."

i=1
while [ "$i" -le "$NUM_FILES" ]; do
  printf '%s\n' "$TEMPLATE" >"$FILES_DIR/test$i.json"
  i=$((i + 1))
done

echo "✓ Generated $NUM_FILES test files"
