---
title: Recipes & Workflows
description: Copy-paste fastfind recipes for onboarding to a repo, tracing symbols, reading slices, applying safe batch edits, condensing errors, and scripting CI.
---

These recipes are grouped by the task you are trying to finish. They work on Windows PowerShell, macOS, and Linux with shell quoting adjusted. Examples assume `fastfind` is already on `PATH`; see [Installation & Platform Setup](/docs/installation/) if it is not.

Conventions used throughout:

- **`-F` means fixed string.** Use it for identifiers and punctuation-heavy text such as `unwrap()` or `foo.bar(`.
- **Smart-case is automatic.** Lowercase patterns are case-insensitive; an uppercase letter makes the search case-sensitive unless you pass `-i` or `-s`.
- **One `PATH` per search.** Run separate commands for multiple roots, or pass a common parent directory.
- **`--` protects literal words.** Use it before a pattern that looks like a subcommand (`map`, `read`, `edit`, `err`) or starts with `-`.

## Onboard to an unfamiliar repository

Start with structure, then find the entry point, then read only the relevant slices:

```bash
# 1. Structural outline (tree-sitter; no function bodies)
fastfind map . --max-lines 150

# 2. Find candidate files with a bounded output budget
fastfind -a -l -F --max-tokens 2000 "entry_point" src

# 3. Read the files and ranges that matter in one call
fastfind read src/main.rs:1-80 src/config.rs:1-60
```

The map shows imports, types, and signatures for Rust, Java, Python, TypeScript/TSX, and JavaScript/JSX. Supported config files (`.toml`, `.json`, `.md`, `.astro`) show only their path and line count.

## Trace a symbol's definition and usages

```bash
# Definition candidates only (line-leading definitions; optional pattern is AND-ed)
fastfind -a --outline -F "Session" src

# Files containing the symbol, printed once each
fastfind -a -l -F "SessionStore" .

# Matching-line counts per file
fastfind -a -c -F "SessionStore" src

# Exact usage with two lines of surrounding context
fastfind -a -F -C 2 "SessionStore::new(" src
```

`-l` answers *which files contain this symbol?*; `-c` answers *how many matching lines per file?* Use `--outline` for a quick definition filter, or `fastfind map` when you want imports and signatures with bodies stripped.

## Search by language, extension, or glob

```bash
# Built-in language presets are repeatable and OR-ed together
fastfind -a -t rust -t ts "createContext" .

# One extension filter (leading dot optional, case-insensitive)
fastfind -a -e rs "WalkBuilder" .

# Gitignore-style include and exclude globs
fastfind -a -g "*.rs" -g "!target/**" "unsafe" .

# Both -t and -e require both filters to pass (here: TypeScript preset, .tsx only)
fastfind -a -t typescript -e tsx "createContext" .
```

Language presets are extension-based, not content-based. See [Supported Languages & Symbol Maps](/docs/languages/) for all 22 presets and `map` coverage.

## Count markers and find files without a token

```bash
# Count matching lines per file
fastfind -a -c -F "TODO" src

# Files that contain no match (binary files are skipped)
fastfind -a --files-without-match -t rust "copyright" .

# Search file names/paths instead of contents
fastfind -a -f "Cargo.toml" .
fastfind -a -f -t rust "main" .
```

`--files-without-match` stops reading a file at the first match and lists only files where no match was found. `-c` counts matching lines, not every occurrence within a line.

## Search generated, minified, or ignored trees

```bash
# Agent mode truncates lines over 200 characters around the match
fastfind -a -F "API_KEY" dist

# Full lines in JSONL (agent truncation does not modify JSON text)
fastfind --json -F "API_KEY" dist

# Include hidden and ignored paths when the task needs them
fastfind -a --hidden --no-ignore "needle" .
```

`--hidden` includes dot entries; `--no-ignore` disables `.ignore`, `.gitignore`, global git excludes, and parent ignore files. Combined overrides can surface secrets or dependency trees, so scope them deliberately. `map` always skips `.git`, `target`, `node_modules`, `build`, and `.gradle` below the root.

## Bound output for an agent

```bash
# Stop once roughly 2,000 output tokens have been emitted
fastfind -a --max-tokens 2000 "unwrap()" src

# Per-file match limit plus a global result cap
fastfind -a --max-count 3 -m 50 "unwrap()" src

# Deterministic path/line order for snapshots and diffs
fastfind -a --sort -t rust "use std" .

# JSONL for wrappers; counters go to stderr
fastfind --json --stats -F "needle" .
```

`-a` trims whitespace, suppresses the human footer, caps results at 100 by default, and shortens display lines longer than 200 characters. `--max-tokens` counts complete rendered records with an estimate of about four characters per token and tells workers to stop when the budget is reached. Under `--sort`, results are collected before rendering, so the budget cannot stop the scan early.

## Read multiple files and line slices in one call

```bash
# Whole files and inclusive, 1-indexed ranges
fastfind read src/main.rs:1-40 src/lib.rs:200-260 Cargo.toml

# A single line
fastfind read CHANGELOG.md:12

# JSONL records for tooling
fastfind read --json src/main.rs:8-20 src/lib.rs:1
```

Targets can mix whole files, single lines, and `START-END` ranges. Ranges stop scanning once `END` is reached. Out-of-range ends are clamped with a warning; missing, directory, or invalid targets error and make the command exit `2`, while valid targets still print.

On Windows, quote drive paths that carry a range:

```powershell
fastfind read "C:\work\app\src\main.rs:2-4" Cargo.toml
```

## Apply a validated batch edit

Create `edits.json`:

```json
[
	{ "file": "src/main.rs", "search": "old_call()", "replace": "new_call()" },
	{ "file": "src/lib.rs", "search": "Session::new()", "replace": "Session::with_config(cfg)" }
]
```

Apply it:

```bash
fastfind edit --patch-file edits.json
```

Pipe a payload through stdin when a tool generates it:

```powershell
'[{"file":"src/main.rs","search":"old()","replace":"new()"}]' | fastfind edit --stdin
```

```bash
printf '%s' '[{"file":"src/main.rs","search":"old()","replace":"new()"}]' | fastfind edit --stdin
```

Every edit is checked before any file is written. `search` must match exactly once per file after earlier edits in the batch are applied. If there is no exact match, a whitespace-normalized fallback is tried. Missing files and zero or multiple matches abort the entire batch with exit code `2` and leave all targets untouched. Successful edits print a compact unified diff on stdout; newly introduced tree-sitter syntax errors appear as non-blocking warnings on stderr.

Verify the result with a search and tests:

```bash
fastfind -a -F "new_call()" src
fastfind err -- cargo test --no-run
```

## Condense build, test, and compiler failures

```powershell
# Rust
fastfind err -- cargo check --all-targets
fastfind err -- cargo test --no-run
fastfind err --warnings -- cargo clippy --all-targets

# Java
fastfind err -- mvn test
fastfind err -- gradle build

# Node (Windows needs the .cmd shim)
fastfind err -- npm.cmd run build
fastfind err --warnings -- npm.cmd test
```

```bash
# macOS / Linux equivalents
fastfind err -- cargo check --all-targets
fastfind err -- mvn test
fastfind err -- npm run build
```

`err` merges stdout and stderr, strips ANSI escapes and common progress/download noise, removes repetitive warning blocks unless `--warnings` is passed, and groups actionable anchors with two lines of context. It returns the wrapped command's exit code, so it works as a drop-in wrapper in CI and agent shells.

## Run a five-command agent loop

```bash
# 1. Orient
fastfind map src --max-lines 120

# 2. Find candidates with a token budget
fastfind -a -t rust --max-tokens 2000 "Session" src

# 3. Read only the needed ranges
fastfind read src/session.rs:40-120 src/lib.rs:1-25

# 4. Apply a validated edit batch
fastfind edit --patch-file edits.json

# 5. Verify with condensed build/test errors
fastfind err -- cargo test --no-run
```

For instructions you can paste into `AGENTS.md`, `GEMINI.md`, or `CLAUDE.md`, see [AI Agent Integration](/docs/ai-agents/).

## Script and CI recipes

```bash
# Machine-readable search records; keep stderr free for diagnostics
fastfind --json -F "needle" src > matches.jsonl
fastfind --stats -F "needle" src 2> stats.txt > /dev/null

# Deterministic snapshot for diffing
fastfind --sort --json -t rust "use std" . > before.jsonl

# Fail on missing targets in read, but keep valid output
if ! fastfind read src/main.rs:1-20 missing.txt > out.txt; then
	echo "read reported an invalid target"
fi
```

Important wrapper rules:

- Search exits `0` when it completes, **including zero matches**. Inspect stdout or JSONL instead of treating exit code `1` as "no matches".
- `read` exits `2` when any target is invalid, missing, a directory, or unreadable, even if earlier valid targets printed.
- `edit` exits `2` when validation fails or conflicts occur; no files were modified.
- `err` returns the wrapped command's exit code; on Unix a signal termination maps to `128 + signal`.

## Shell cheat sheet

| Task | Windows PowerShell | Windows cmd.exe | macOS / Linux |
| --- | --- | --- | --- |
| Regex search | `fastfind -a "fn\s+main" src` | `fastfind -a "fn\s+main" src` | `fastfind -a 'fn\s+main' src` |
| Literal with punctuation | `fastfind -a -F "foo.bar(" .` | `fastfind -a -F "foo.bar(" .` | `fastfind -a -F 'foo.bar(' .` |
| Literal subcommand word | `fastfind -a -- "map" .` | `fastfind -a -- "map" .` | `fastfind -a -- map .` |
| Wrap a Node build | `fastfind err -- npm.cmd run build` | `fastfind err -- npm.cmd run build` | `fastfind err -- npm run build` |
| Pipe edit JSON | `'<array>' \| fastfind edit --stdin` | `fastfind edit --patch-file edits.json` | `printf '%s' '<array>' \| fastfind edit --stdin` |
| Parse JSONL | `fastfind --json ... \| ForEach-Object { $_ \| ConvertFrom-Json }` | use a JSON tool | `fastfind --json ... \| jq` |

## Related reference

- Every flag, output format, and exit code: [CLI Reference](/docs/cli-reference/)
- JSONL field definitions and edit input schema: [JSON Output & Tooling Schemas](/docs/json-schemas/)
- When something does not work as expected: [Troubleshooting & FAQ](/docs/troubleshooting/)
