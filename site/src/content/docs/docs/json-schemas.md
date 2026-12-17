---
title: JSON Output & Tooling Schemas
description: Exact JSONL schemas for search, map, and read, the edit JSON input and diff output, --stats stderr format, exit codes, and parsing recipes for PowerShell, jq, and Python.
---

`fastfind` emits newline-delimited JSON (JSONL) for `search`, `map`, and `read` when `--json` is passed, consumes JSON for `edit`, and prints text for `err`. The contract is intentionally small: **one standalone JSON object per stdout line**, no surrounding array, no summary footer, and diagnostics on stderr.

Rules that apply across all commands:

- **stdout is data only.** Warnings, errors, `--stats`, and `edit` syntax warnings go to stderr.
- **JSONL is not an array.** Parse line by line; blank lines are not emitted by `--json`.
- **Field order is not part of the contract.** Parse by key and ignore unknown fields added in future releases.
- **Paths use the platform's display spelling** (`src/main.rs` on Unix, `src\main.rs` on Windows) unless a command strips a leading `./` or range suffix as noted below.
- **Exit codes:** `0` means the command completed (including a search with zero matches); `2` means a validation, argument, target, conflict, or fatal I/O error; `err` returns the wrapped command's exit code. See [Exit codes](#exit-codes).

## Search JSONL (`fastfind --json`)

Each stdout line is one of four record types:

| `type` | Fields | Field types | Emitted by |
| --- | --- | --- | --- |
| `match` | `path`, `line`, `text`, `type` | string, number (1-based), string, `"match"` | Content searches |
| `context` | `path`, `line`, `text`, `type` | string, number (1-based), string, `"context"` | Content searches with `-C N` where `N > 0` |
| `file` | `path`, `type` | string, `"file"` | `-f` (file-name search), `-l` (files-with-matches), `--files-without-match` |
| `count` | `path`, `count`, `type` | string, number, `"count"` | `-c` (matching lines per file) |

```json
{"path":"src/main.rs","line":3,"text":"fn main() {","type":"match"}
{"path":"src/main.rs","line":4,"text":"    let cli = fastfind::Cli::parse();","type":"context"}
{"path":"src/main.rs","type":"file"}
{"path":"src/main.rs","count":1,"type":"count"}
```

- **`text` is the full source line** with the trailing newline (and a CRLF carriage return) removed. JSON mode does not apply agent-mode 200-character truncation or whitespace trimming; passing `-a --json` still sets the agent default cap of 100 results unless `-m` is supplied, but `text` remains complete.
- **`line`** is 1-based. Content mode validates UTF-8 and skips files containing NUL bytes or invalid UTF-8; count/list modes work on raw bytes with binary detection.
- **`--sort`** emits records in deterministic path-then-line order. Without `--sort`, parallel worker completion order is nondeterministic.
- **`--stats`** writes its counters to stderr, so stdout remains valid JSONL.

## Map JSONL (`fastfind map --json`)

Each stdout line is one file object; `--max-lines` caps the number of **file objects** in JSON mode (not symbol lines, unlike text mode).

| Field | Type | Description |
| --- | --- | --- |
| `type` | `"file"` | Record type. |
| `path` | string | Path with a leading `./` stripped. |
| `language` | string | `rust`, `java`, `python`, `typescript`, `tsx`, `javascript`, or a text/config language: `toml`, `json`, `markdown`, `astro`. |
| `line_count` | number | Number of lines in the decoded file. |
| `supported` | boolean | `true` when parsed by tree-sitter; `false` for recognized text/config files with an empty `symbols` array. |
| `symbols` | array | Objects with `kind` (string), `line` (1-based number), optional `name` (string), and `signature` (string). |

```json
{"type":"file","path":"src/lib.rs","language":"rust","line_count":640,"supported":true,"symbols":[{"kind":"import","line":4,"signature":"use std::fs;"},{"kind":"function","line":42,"name":"run","signature":"pub fn run(&self) -> Result<(), String>"}]}
{"type":"file","path":"Cargo.toml","language":"toml","line_count":42,"supported":false,"symbols":[]}
```

- **`symbols[].kind`** is one of `import`, `class`, `interface`, `struct`, `enum`, `trait`, `impl`, `function`, `method`. See [Supported Languages & Symbol Maps](/docs/languages/) for extraction rules.
- **`symbols[].name` is omitted** when the grammar does not expose a name (for example `import` and `impl`), rather than emitted as `null`.
- **Files are prioritized** by symbol count descending, then modification time descending, then path ascending before truncation.
- **Text/config files** are reported with `"supported": false` and only a path/line count. Other extensions are omitted entirely.

## Read JSONL (`fastfind read --json`)

Each stdout line is one selected line. `--json` omits `== target ==` headers and blank separators.

| Field | Type | Description |
| --- | --- | --- |
| `type` | `"line"` | Record type. |
| `path` | string | Displayed path with any range suffix removed. |
| `line` | number | 1-based line number. |
| `text` | string | Decoded line text. Invalid UTF-8 is decoded lossily; a trailing `\r` is trimmed from CRLF-terminated lines. A final line without a newline keeps any trailing `\r`, matching `str::lines`. |

```json
{"type":"line","path":"src/main.rs","line":1,"text":"fn main() {"}
{"type":"line","path":"src/main.rs","line":2,"text":"    run();"}
```

Targets are parsed by looking at the **last** `:`: a non-empty suffix consisting only of ASCII digits and `-` is a line or range selector (`path:LINE` or `path:START-END`). Otherwise the whole argument is a path, so `C:\work\file.rs` works; quote `"C:\work\app\main.rs:2-4"` on Windows for a drive path plus range.

Warnings (empty file, start beyond EOF, end clamped) go to stderr and still exit `0`. Invalid, missing, unreadable, or directory targets print `error:` to stderr, skip that target, continue with valid targets, and make the command exit `2`. Partial JSONL from valid targets may still be on stdout, so check the exit code as well as parsing.

## Stats on stderr (`--stats`)

`--stats` is available on flat search and always writes five plain-text lines to **stderr** after rendering:

| Line | Meaning |
| --- | --- |
| `files scanned: <N>` | Candidate files that passed filters and were opened/scanned. |
| `files matched: <N>` | Files with at least one reported match. |
| `matching lines: <N>` | Matching lines observed (matching lines, not per-line occurrences). |
| `bytes searched: <human> (<bytes> bytes)` | Bytes scanned; `<human>` uses binary units (`B`, `KiB`, `MiB`, `GiB`, `TiB`, two decimals above bytes). |
| `elapsed: <X.XX> ms` | Wall-clock time for the whole search. |

```text
files scanned: 1931
files matched: 412
matching lines: 12910
bytes searched: 66.71 MiB (69949587 bytes)
elapsed: 133.07 ms
```

Counters reflect work actually performed. Early exits (`-l`, `--files-without-match`, `--max-count`, `--max-results`, `--max-tokens`) stop scanning a file or the walk sooner, so totals can be lower than a full scan.

## Edit input and output (`fastfind edit`)

`edit` accepts JSON input from exactly one of `--stdin` or `--patch-file <PATH>`; it has no `--json` output flag.

### Input schema

The payload must be a JSON **array** of objects:

| Field | Type | Constraints |
| --- | --- | --- |
| `file` | string | Required. Path to a readable UTF-8 text file (or symlink target). Missing/unreadable files abort the whole batch. |
| `search` | string | Required and non-empty. Treated as a literal, not a regex. Must match **exactly once** per file after earlier edits in the batch are applied. |
| `replace` | string | Required; may be empty to delete text. |

```json
[
  { "file": "src/main.rs", "search": "old_call()", "replace": "new_call()" },
  { "file": "src/lib.rs", "search": "Session::new()", "replace": "Session::with_config(cfg)" }
]
```

- Unknown extra fields are ignored. An empty array is a successful no-op (exit `0`, no output, no file access).
- Malformed JSON, a non-array root, non-object items, missing fields, non-string fields, and empty `search` fail with exit `2` before any write.
- If no exact match exists, a whitespace-normalized fallback (literal chunks with whitespace runs replaced by `\s+`) is attempted once. It must also match exactly once.
- All validation errors and conflicts across the batch are collected; on failure, stdout is empty, stderr prints `edit aborted (N problem(s)); no files were modified:` plus each problem, and exit code is `2`.

### Output

On success, changed files print a compact unified diff to stdout; unchanged files print nothing:

```diff
--- src/main.rs
+++ src/main.rs
@@ -10,1 +10,1 @@
-    old_call();
+    new_call();
```

- `---`/`+++` use the file path spelling from the first edit for each canonical file.
- One hunk covers the changed middle between the common line prefix and suffix. The header uses `@@ -oldStart,oldLen +newStart,newLen @@` (1-based when that side is non-empty).
- Lines start with ` ` (context), `-` (removed), or `+` (added). Very large changed middles (more than 250,000 LCS cells) switch to a linear all-removals-then-all-additions rendering.
- Newly introduced tree-sitter syntax errors for supported files print `warning: <file>: edit introduced syntax error(s) at line(s) ...` to stderr; they do not block the write. Warnings are advisory — run your compiler and tests.

## Err output (`fastfind err`)

`err` has no JSON mode. It writes condensed, filtered text to stdout (possibly empty) and preserves the wrapped command's exit code. If the spawned command fails to start or the command list is empty, it exits `2` with an error. See [CLI Reference](/docs/cli-reference/#err) for the filtering rules.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Search completed (including zero matches); `map`, `read`, or `edit` succeeded (warnings do not change the exit code); `err` wrapped a command that exited `0` |
| `2` | CLI parsing/validation errors (unknown flags, conflicts, invalid regex/glob/type/size/threads), missing `map` path, `map`/search output failure, `read` target errors, `edit` parse/schema/path/conflict/commit failure, `err` empty command or spawn failure |
| Child code | `err` returns the wrapped command's exit code as reported by the OS (Windows: full process exit code; Unix: signal termination maps to `128 + signal`) |

Unlike `grep`, zero matches does **not** exit `1`. Scripts and agents should parse stdout (or JSONL) and reserve exit `2` for “the command could not complete as requested.”

## Parsing recipes

### PowerShell

```powershell
# Parse JSONL into objects and format matches
fastfind --json -F "needle" src |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Where-Object type -eq 'match' |
  ForEach-Object { "{0}:{1}: {2}" -f $_.path, $_.line, $_.text }

# Capture stats from stderr while keeping stdout as JSONL
fastfind --json --stats -F "needle" src > matches.jsonl 2> stats.txt

# Map symbols from JSONL
fastfind map . --json |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Where-Object supported |
  ForEach-Object { $f = $_; $f.symbols | ForEach-Object { "{0}:{1} {2} {3}" -f $f.path, $_.line, $_.kind, $_.signature } }

# Pipe an edit payload through stdin
'[{"file":"src/main.rs","search":"old()","replace":"new()"}]' | fastfind edit --stdin
```

### jq (macOS / Linux)

```bash
# Matches as path:line:text
fastfind --json -F 'needle' src |
  jq -r 'select(.type == "match") | "\(.path):\(.line):\(.text)"'

# Sum matching-line counts across count records
fastfind -c --json -F 'TODO' . |
  jq -s 'map(.count) | add // 0'

# Flatten map symbols
fastfind map . --json |
  jq -r '. as $f | $f.symbols[] | "\($f.path):\(.line) \(.kind) \(.signature)"'

# Read lines
fastfind read --json src/main.rs:8-20 src/lib.rs:1 |
  jq -r '"\(.path):\(.line): \(.text)"'
```

### Python

```python
import json
import subprocess

result = subprocess.run(
    ["fastfind", "--json", "-F", "needle", "src"],
    capture_output=True,
    text=True,
    check=True,
)
for line in result.stdout.splitlines():
    record = json.loads(line)
    if record["type"] == "match":
        print(f"{record['path']}:{record['line']}: {record['text']}")
```

For pipe edits, serialize a list of dictionaries with keys `file`, `search`, and `replace` to `subprocess.run(["fastfind", "edit", "--stdin"], input=json.dumps(edits), text=True)` and inspect the returned exit code and diff. For agents that call `fastfind` as a tool, the same schemas are documented in [AI Agent Integration](/docs/ai-agents/); see [CLI Reference](/docs/cli-reference/) for the full flag tables.
