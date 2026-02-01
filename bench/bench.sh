#!/bin/sh
set -eu

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
ROOT_DIR=$(cd "$SCRIPT_DIR/.." && pwd)
OUT="$ROOT_DIR/docs/BENCHMARK.md"
TMP="$(mktemp)"
FILES_DIR="bench/files"
TIME_BIN="/usr/bin/time"
TIME_MODE="none"

if command -v gtime >/dev/null 2>&1; then
  TIME_BIN="$(command -v gtime)"
  out="$("$TIME_BIN" -v true 2>&1 || true)"
  if printf "%s\n" "$out" | grep -qi 'maximum resident set size'; then
    TIME_MODE="gnu"
  fi
fi

if [ "$TIME_MODE" = "none" ] && [ -x "/usr/bin/time" ]; then
  TIME_BIN="/usr/bin/time"
  out="$("$TIME_BIN" -l true 2>&1 || true)"
  if printf "%s\n" "$out" | grep -q 'maximum resident set size'; then
    TIME_MODE="bsd"
  elif printf "%s\n" "$out" | grep -q 'real'; then
    TIME_MODE="bsd"
  else
    out="$("$TIME_BIN" -v true 2>&1 || true)"
    if printf "%s\n" "$out" | grep -qi 'elapsed'; then
      TIME_MODE="gnu"
    fi
  fi
fi

mkdir -p "$(dirname "$OUT")"
cd "$ROOT_DIR"

print_env() {
  echo "- Date: $(date)"
  echo "- OS: $(uname -rs)"
  os="$(uname -s)"
  if [ "$os" = "Darwin" ]; then
    cpu="$(sysctl -n machdep.cpu.brand_string 2>/dev/null || true)"
    cores="$(sysctl -n machdep.cpu.core_count 2>/dev/null || true)"
    ram="$(sysctl -n hw.memsize 2>/dev/null || true)"
  elif [ "$os" = "Linux" ]; then
    cpu="$(awk -F: '/model name/ {gsub(/^[ \t]+/, "", $2); print $2; exit}' /proc/cpuinfo 2>/dev/null || true)"
    cores="$(getconf _NPROCESSORS_ONLN 2>/dev/null || true)"
    ram="$(awk '/MemTotal/ {print $2 " kB"; exit}' /proc/meminfo 2>/dev/null || true)"
  else
    cpu="n/a"
    cores="n/a"
    ram="n/a"
  fi
  echo "- CPU: ${cpu:-n/a}"
  echo "- Cores: ${cores:-n/a}"
  echo "- RAM: ${ram:-n/a}"
}

find_bin() {
  if [ -x "$SCRIPT_DIR/node_modules/.bin/$1" ]; then
    echo "$SCRIPT_DIR/node_modules/.bin/$1"
    return 0
  fi
  if [ -x "$ROOT_DIR/node_modules/.bin/$1" ]; then
    echo "$ROOT_DIR/node_modules/.bin/$1"
    return 0
  fi
  return 1
}

relpath() {
  case "$1" in
  "$ROOT_DIR"/*) printf "%s" "${1#$ROOT_DIR/}" ;;
  *) printf "%s" "$1" ;;
  esac
}

biome_direct_path() {
  os="$(uname -s)"
  arch="$(uname -m)"
  case "$os" in
  Darwin)
    case "$arch" in
    arm64) echo "@biomejs/cli-darwin-arm64/biome" ;;
    x86_64) echo "@biomejs/cli-darwin-x64/biome" ;;
    *) echo "" ;;
    esac
    ;;
  Linux)
    case "$arch" in
    x86_64) echo "@biomejs/cli-linux-x64/biome" ;;
    aarch64) echo "@biomejs/cli-linux-arm64/biome" ;;
    arm64) echo "@biomejs/cli-linux-arm64/biome" ;;
    *) echo "" ;;
    esac
    ;;
  MINGW* | MSYS* | CYGWIN*)
    echo "@biomejs/cli-win32-x64/biome.exe"
    ;;
  *)
    echo ""
    ;;
  esac
}

CMD_BIOME_NODE="$SCRIPT_DIR/node_modules/.bin/biome check $FILES_DIR"
CMD_BIOME_DIRECT="$SCRIPT_DIR/node_modules/@biomejs/cli-darwin-arm64/biome check $FILES_DIR"
CMD_OXFMT="$SCRIPT_DIR/node_modules/.bin/oxfmt $FILES_DIR"
CMD_PRETTIER="$SCRIPT_DIR/node_modules/.bin/prettier -c $FILES_DIR"
CMD_JSON5=""

if [ -x "$ROOT_DIR/target/release/json5-fmt" ]; then
  CMD_JSON5="$(relpath "$ROOT_DIR/target/release/json5-fmt") $FILES_DIR"
elif [ -x "$ROOT_DIR/target/debug/json5-fmt" ]; then
  CMD_JSON5="$(relpath "$ROOT_DIR/target/debug/json5-fmt") $FILES_DIR"
fi

run_generate() {
  echo "Generating test files..." >&2
  sh "$SCRIPT_DIR/generate-test-files.sh" "$1" >&2
}
clean_generate() {
  echo "Cleanup test files..." >&2
  rm -rf "$SCRIPT_DIR/files"
}

parse_elapsed_secs() {
  awk -v val="$1" 'BEGIN{
    n=split(val, a, ":");
    if (n==3) { print (a[1]*3600)+(a[2]*60)+a[3]; }
    else if (n==2) { print (a[1]*60)+a[2]; }
    else { print val; }
  }'
}

run_resource_usage() {
  label="$1"
  cmd="$2"
  if [ "$TIME_MODE" = "none" ]; then
    printf "| %s | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a |\n" "$label"
    return
  fi

  if [ "$TIME_MODE" = "bsd" ]; then
    output="$("$TIME_BIN" -l sh -c "$cmd" 2>&1 >/dev/null || true)"
    line="$(printf "%s\n" "$output" | awk '/real/ {print; exit}')"
    real="$(printf "%s\n" "$line" | awk '{print $1}')"
    user="$(printf "%s\n" "$line" | awk '{print $3}')"
    sys="$(printf "%s\n" "$line" | awk '{print $5}')"
    max_rss="$(printf "%s\n" "$output" | awk '/maximum resident set size/ {print $1; exit}')"
    fs_in="$(printf "%s\n" "$output" | awk '/block input operations/ {print $1; exit}')"
    fs_out="$(printf "%s\n" "$output" | awk '/block output operations/ {print $1; exit}')"
    major_pf="$(printf "%s\n" "$output" | awk '/page faults/ {print $1; exit}')"
    minor_pf="$(printf "%s\n" "$output" | awk '/page reclaims/ {print $1; exit}')"
    vcs="$(printf "%s\n" "$output" | awk '/voluntary context switches/ {print $1; exit}')"
    ivcs="$(printf "%s\n" "$output" | awk '/involuntary context switches/ {print $1; exit}')"
    cpu="$(awk -v u="$user" -v s="$sys" -v r="$real" 'BEGIN { if (r > 0) printf "%.1f%%", (u + s) / r * 100; else print "n/a" }')"
    mem="$(awk -v b="$max_rss" 'BEGIN { if (b > 0) printf "%.1f MiB", b / 1024 / 1024; else print "n/a" }')"
    fs_in="${fs_in:-0}"
    fs_out="${fs_out:-0}"
    major_pf="${major_pf:-0}"
    minor_pf="${minor_pf:-0}"
    vcs="${vcs:-0}"
    ivcs="${ivcs:-0}"
    printf "| %s | %s | %s | %s | %s | %s | %s | %s | %s |\n" \
      "$label" "$cpu" "$mem" "$fs_in" "$fs_out" "$major_pf" "$minor_pf" "$vcs" "$ivcs"
    return
  fi

  output="$("$TIME_BIN" -v sh -c "$cmd" 2>&1 >/dev/null || true)"
  user="$(printf "%s\n" "$output" | awk -F: '/User time/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  sys="$(printf "%s\n" "$output" | awk -F: '/System time/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  cpu="$(printf "%s\n" "$output" | awk -F: '/Percent of CPU/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  elapsed="$(printf "%s\n" "$output" | awk -F: '/Elapsed/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  real="$(parse_elapsed_secs "$elapsed")"
  max_rss="$(printf "%s\n" "$output" | awk -F: '/Maximum resident set size/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  fs_in="$(printf "%s\n" "$output" | awk -F: '/File system inputs/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  fs_out="$(printf "%s\n" "$output" | awk -F: '/File system outputs/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  major_pf="$(printf "%s\n" "$output" | awk -F: '/Major .*page faults/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  minor_pf="$(printf "%s\n" "$output" | awk -F: '/Minor .*page faults/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  vcs="$(printf "%s\n" "$output" | awk -F: '/Voluntary context switches/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  ivcs="$(printf "%s\n" "$output" | awk -F: '/Involuntary context switches/ {gsub(/^[[:space:]]+/, "", $2); print $2; exit}')"
  if [ -z "$cpu" ]; then
    cpu="$(awk -v u="$user" -v s="$sys" -v r="$real" 'BEGIN { if (r > 0) printf "%.1f%%", (u + s) / r * 100; else print "n/a" }')"
  fi
  mem="$(awk -v b="$max_rss" 'BEGIN { if (b > 0) printf "%.1f MiB", b / 1024; else print "n/a" }')"
  fs_in="${fs_in:-0}"
  fs_out="${fs_out:-0}"
  major_pf="${major_pf:-0}"
  minor_pf="${minor_pf:-0}"
  vcs="${vcs:-0}"
  ivcs="${ivcs:-0}"
  printf "| %s | %s | %s | %s | %s | %s | %s | %s | %s |\n" \
    "$label" "$cpu" "$mem" "$fs_in" "$fs_out" "$major_pf" "$minor_pf" "$vcs" "$ivcs"
}

run_resource_missing() {
  label="$1"
  printf "| %s | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a |\n" "$label"
}

run_resource_suite() {
  if [ -x "$SCRIPT_DIR/prewarm-files.sh" ]; then
    "$SCRIPT_DIR/prewarm-files.sh" >/dev/null 2>&1 || true
  fi
  echo "### Resource Usage (single run)"
  echo
  if [ -d "$FILES_DIR" ] && command -v du >/dev/null 2>&1; then
    size_kb="$(du -sk "$FILES_DIR" 2>/dev/null | awk '{print $1; exit}')"
    size="$(awk -v kb="$size_kb" 'BEGIN { if (kb > 0) printf "%.1f MiB", kb / 1024; else print "n/a" }')"
    echo "- Dataset size: $size"
    echo
  fi
  echo "| Command | CPU (avg) | Max RSS | FS In | FS Out | Major PF | Minor PF | Vol CS | Invol CS |"
  echo "| :-- | --: | --: | --: | --: | --: | --: | --: | --: |"
  [ -n "$CMD_BIOME_NODE" ] && run_resource_usage "biome (node)" "$CMD_BIOME_NODE"
  [ -n "$CMD_BIOME_DIRECT" ] && run_resource_usage "biome (direct)" "$CMD_BIOME_DIRECT"
  [ -n "$CMD_OXFMT" ] && run_resource_usage "oxfmt" "$CMD_OXFMT"
  [ -n "$CMD_PRETTIER" ] && run_resource_usage "prettier" "$CMD_PRETTIER"
  [ -n "$CMD_JSON5" ] && run_resource_usage "json5-fmt" "$CMD_JSON5"
}

run_full_suite() {
  run_generate "$1"
  set --
  [ -n "$CMD_BIOME_NODE" ] && set -- "$@" --command-name "biome (node)" "$CMD_BIOME_NODE"
  [ -n "$CMD_BIOME_DIRECT" ] && set -- "$@" --command-name "biome (direct)" "$CMD_BIOME_DIRECT"
  [ -n "$CMD_OXFMT" ] && set -- "$@" --command-name "oxfmt" "$CMD_OXFMT"
  [ -n "$CMD_PRETTIER" ] && set -- "$@" --command-name "prettier" "$CMD_PRETTIER"
  [ -n "$CMD_JSON5" ] && set -- "$@" --command-name "json5-fmt" "$CMD_JSON5"
  if [ "$#" -eq 0 ]; then
    echo "No benchmark commands available. Install tools or build json5-fmt." >&2
    exit 1
  fi
  hyperfine \
    --shell none \
    --warmup 1 \
    --runs 3 \
    "$@" \
    --export-markdown "$TMP" \
    --show-output \
    1>&2
  clean_generate
}

{
  echo "# Benchmarks"
  echo
  echo "## Environment"
  print_env
  echo
  echo "## Commands"
  echo "- ./bench/bench.sh (hyperfine --shell none --warmup 1 --runs 3)"
  echo "## Dataset"
  echo "- Generated by bench/generate-test-files.sh using the baked-in Biome config template."
  echo "- File counts per section: 1, 10, 250, 2500 JSON files."
  echo
  echo "## Reference (100 files)"
  run_full_suite 100
  cat "$TMP"
  echo
  run_resource_suite
  echo
  echo "## Target (1 file)"
  run_full_suite 1
  cat "$TMP"
  echo
  run_resource_suite
  echo
  echo "## Target (10 files)"
  run_full_suite 10
  cat "$TMP"
  echo
  run_resource_suite
  echo
  echo "## Target (250 files)"
  run_full_suite 250
  cat "$TMP"
  echo
  run_resource_suite
  echo
  echo "## Target (2500 files)"
  run_full_suite 2500
  cat "$TMP"
  echo
  run_resource_suite
  echo
} >"$OUT"
