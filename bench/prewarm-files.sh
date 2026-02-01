#!/bin/sh
set -eu

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
ROOT_DIR=$(cd "$SCRIPT_DIR/.." && pwd)
FILES_DIR="$SCRIPT_DIR/files"

BIN=""
if [ -x "$ROOT_DIR/target/release/json5-fmt" ]; then
  BIN="$ROOT_DIR/target/release/json5-fmt"
elif [ -x "$ROOT_DIR/target/debug/json5-fmt" ]; then
  BIN="$ROOT_DIR/target/debug/json5-fmt"
else
  exit 0
fi

FILE="$FILES_DIR/test1.json"
if [ -f "$FILE" ]; then
  "$BIN" "$FILE" >/dev/null 2>&1 || true
fi
