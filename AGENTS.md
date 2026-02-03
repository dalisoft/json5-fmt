# Agent Task: json5-fmt — high-performance formatter for JSON / JSONC / JSON5 / JSONA

You are an autonomous coding agent operating inside this repository.

## Mission

Implement a **high-performance, resource-efficient** formatter with a shared **Core library**, plus:

1. **CLI** (`json5-fmt`)
2. **LSP server**
3. **VS Code extension** (using the LSP)

The formatter must support input dialects:

- JSON
- JSONC
- JSON5
- JSONA

## Source-of-truth files in this repo (MUST READ FIRST)

- @./docs/REFERENCE-BENCHMARK.md (reference + required benchmark context) — **DO NOT EDIT**
- @./bench/bench-stats (benchmark script to use)
- @./.prettierrc (example config style / fields to support)
- Any existing `docs/BENCHMARK.md` and `docs/ITERATION.md` (create if missing)

## Non-negotiable constraints

- High performance + low memory usage.
- Must support ALL listed input dialects.
- Must provide CLI + LSP + VSCode extension deliverables.
- Always maintain benchmarks in `docs/BENCHMARK.md`.
- Always record ONLY successful optimizations in `docs/ITERATION.md`.
- Any regression must be investigated and fixed (no “known issue” handwaving).
- Tests are required: unit + integration + golden tests. Do not skip.
- Security best practices: validate inputs, avoid panics on untrusted files, never write outside intended paths, no unsafe-by-default behavior.
- Do not invoke OS-level or hardware-level commands unless they are already present in user-provided scripts or explicitly requested by the user.

## Deliverables (repo layout guidance)

Implement (or adapt to existing layout):

- `crates/core/` (or equivalent): parsing + formatting + config + diagnostics
- `crates/cli/` (or equivalent): `json5-fmt` binary
- `crates/lsp/` (or equivalent): LSP server
- `extensions/vscode/` (or equivalent): VS Code extension that launches/uses the LSP

Keep duplication minimal: CLI/LSP/VSCode must reuse the core library.

## Dialects: required behavior

### Parsing

- JSON: strict (reject comments/trailing commas/etc).
- JSONC: accept `//` and `/* */` comments; accept trailing commas.
- JSON5: accept JSON5 features (comments, trailing commas, single quotes, unquoted keys, etc).
- JSONA: accept JSONA syntax + annotations per spec in repo docs (if present) or official JSONA spec.

### Formatting (printer)

- Output must be deterministic and stable (same input => same output).
- Formatting must be **idempotent**: formatting an already-formatted file should produce identical output.
- Preserve semantics: key order, string values, numeric values.
- Preserve comments/annotations for JSONC/JSON5/JSONA (do not drop them).
- Follow any formatting rules/spec already defined in this repo (especially @./docs/REFERENCE-BENCHMARK.md).
- If the repo spec does not define a rule, pick a consistent rule and lock it in with golden tests.

### Dialect selection

- Detect dialect by file extension by default:
  - `.json` => JSON
  - `.jsonc` => JSONC
  - `.json5` => JSON5
  - `.jsona` => JSONA

## Configuration

Supported config files (discover by walking up from file directory to repo root), in this exact order:

1. `.prettierrc`
2. `.prettier.json`
3. `prettier.json`
4. `.json5-fmt.json`

Rules:

- Zero-config by default; only these files are recognized.
- Only implement the subset of Prettier-like options that matter for JSON formatting (e.g., indent width, tabs vs spaces, line endings, trailing newline, maybe print width).
- See @./.prettierrc for the example fields you must support.

## CLI requirements

Binary name: `json5-fmt`

### Usage

- Check validity (default):
  - `json5-fmt input1.jsonc input2.jsona`
- Fix in place:
  - `json5-fmt --fix input.json`

### CLI semantics

- Only supported flag is `--fix`.
- Default (no flag): check formatting validity and print results as:

  ```
  Valid:
  <valid files in input order>

  Needs fix:
  <files needing changes in input order>
  ```

- `--fix`: write changes to the original file(s) (atomic write: temp file + rename) and print only the filenames that were changed.
- Return codes:
  - `0` success (no changes needed)
  - `1` formatting changes needed or parse errors

### Performance behavior

- Parallelize across files where it helps (`--jobs` default = num cores).
- Use IO batching where possible.
- Avoid per-file heavy initialization; share immutable state across files.

## LSP requirements

Implement formatting features using the core library:

- `textDocument/formatting`
- `textDocument/rangeFormatting` (optional but preferred)
- Config reload on workspace change (or on request)
- Provide clear parse/format diagnostics

The LSP must not reimplement formatting logic; it should be a thin adapter over core.

## VS Code extension requirements

- Provide “Format Document” using the LSP.
- Allow configuring path to `json5-fmt` or use bundled server.
- Workspace settings must map cleanly to the core config model.

## Benchmarking requirements

- Use @./bench/bench-stats as the benchmark runner.
- Always update `docs/BENCHMARK.md` with:
  - machine info (CPU, RAM, OS)
  - command(s) executed
  - dataset description (from repo references)
  - results table (current vs baseline vs alternative tools required by @./docs/REFERENCE-BENCHMARK.md)
- Do not edit @./docs/REFERENCE-BENCHMARK.md.

## Target performance (must meet using repo benchmark method)

- < 1 ms for 1 file
- < ~2.5 ms for up to 10 files
- < ~5 ms for up to 250 files
- < ~25 ms for up to 2500 files

If targets are impossible under the repo benchmark constraints, you must:

1. prove it with measurements, and
2. provide the closest achieved results + explain the bottleneck with profiler evidence.

## Optimization policy

You may use:

- SIMD / AVX / NEON where practical
- multi-threading / multi-core
- syscall + IO batching optimizations
- allocator choices if measurable

Record ONLY optimizations that measurably improved benchmarks in `docs/ITERATION.md`.
Do not record ideas that didn’t help.

## Language policy

Primary implementation is Rust (current).
You may prototype alternatives (Zig/Go/C++) ONLY if:

- you can benchmark them using the same @./bench/bench-stats method, and
- results are clearly better, and
- integration cost (CLI+LSP+VSCode) remains acceptable.

If an alternative is faster but not practical to integrate/maintain, document the result briefly in `docs/BENCHMARK.md` and keep Rust as the production path.

## Known issue to fix (highest priority)

“Initial warmup bug”: first run is significantly slower than subsequent runs in the benchmark.
Goal: make performance consistent even when warmup=0 in the benchmark workflow.

You must:

- reproduce it reliably with @./bench/bench-stats,
- identify the root cause (profiling / instrumentation),
- fix it (or reduce it to negligible),
- add a regression benchmark or test to prevent it returning.

## Testing requirements

- Unit tests for core parsing + printing
- Golden tests (input -> expected output) per dialect
- Property tests for idempotency (format(format(x)) == format(x))
- CLI integration tests (exit codes, --fix behavior, default check behavior)
- LSP smoke tests (at least formatting request roundtrip if feasible)

## Work plan & stop condition

1. Inspect repo, understand existing code, and create a `docs/PLAN.md` (or update existing) with milestones.
2. Implement core formatter with correctness + tests first.
3. Integrate CLI; validate correctness; then optimize.
4. Add benchmarks; reach targets; record in `docs/BENCHMARK.md` + `docs/ITERATION.md`.
5. Implement LSP using core.
6. Implement VSCode extension using LSP.
7. Final pass: security, docs, regression tests, bench verification.

Stop only when:

- All deliverables are present and working,
- Tests pass,
- Benchmarks meet targets (or best-possible with proven constraints),
- Warmup bug is resolved with evidence.

## CI / Release policy (repo-specific)

- Version source of truth: root `package.json` version.
- CI must verify versions across `Cargo.toml` workspace, `npm/package.json`, and `extensions/vscode/package.json`.
- CI must run tests + bench before release builds.
- Release artifacts must be published with stable names (CLI/LSP per platform, `json5-fmt-core`, `json5-fmt-vscode.vsix`).
