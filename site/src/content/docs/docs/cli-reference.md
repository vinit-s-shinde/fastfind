---
title: CLI Reference
description: Every ripseek flag, subcommand, JSONL schema, output format, exit code, and language preset — with copy-paste examples for Windows, macOS, and Linux.
---

```text
ripseek [OPTIONS] [PATTERN] [PATH]
ripseek map [PATH] [--max-lines N] [--max-filesize SIZE] [--json]
ripseek read <TARGETS>... [--json]
ripseek edit (--stdin | --patch-file <PATH>)
ripseek err [--warnings] -- <COMMAND>...
ripseek setup [--global | --project] [--dry-run] [--yes]
```

Search flags and subcommands cannot be combined. Use `--` before a literal subcommand word (`map`, `read`, `edit`, `err`, `setup`) or a pattern that starts with `-`. Search accepts a single `PATH` per invocation.

## Search

`ripseek [OPTIONS] [PATTERN] [PATH]` searches file contents (or file names with `-f`) using parallel, ignore-aware traversal.

### Real-world recipes

| Goal | Command |
| --- | --- |
| Agent-friendly symbol search | `ripseek -a -F "SessionStore" src` |
| Regex search with smart-case | `ripseek -a "fn\s+handle_\w+" src` |
| Literal punctuation-heavy text | `ripseek -a -F "unwrap()" src` |
| List files containing a symbol | `ripseek -a -l -t rust "unsafe" .` |
| Count matching lines per file | `ripseek -a -c -F "TODO" .` |
| Files that do not mention a token | `ripseek -a --files-without-match -t rust "copyright" .` |
| Search file names/paths | `ripseek -a -f "Cargo.toml" .` |
| Language or extension filter | `ripseek -a -t ts -t tsx "createContext" .` / `ripseek -a -e rs "WalkBuilder" .` |
| Context lines | `ripseek -a -F -C 2 "run()" src` |
| Ignore overrides | `ripseek -a --hidden --no-ignore "secret" .` |
| Token-budgeted output | `ripseek -a --max-tokens 2000 "unwrap()" src` |
| Deterministic ordering | `ripseek -a --sort -t rust "use std" .` |
| JSONL for tools | `ripseek --json -F "needle" src` |
| Stderr scan counters | `ripseek --stats --json -F "needle" .` |

### Flags

| Flag | Default | Description |
| --- | --- | --- |
| `<PATTERN>` | required unless `--outline` | Regex (smart-case) or literal (`-F`) text. With `--outline` it is optional; with no explicit `PATH`, a lone existing path is inferred as the search root. |
| `<PATH>` | `.` | Directory or file to search. Exactly one path per invocation. |
| `-e, --ext <EXT>` | none | Filter by one file extension, case-insensitive; a leading `.` is optional. |
| `-t, --type <TYPE>` | none | Filter by a built-in language preset (repeatable; presets are OR-ed). Unknown types exit `2` and list valid names. |
| `-f, --files` | off | Search file names/paths instead of file contents. Conflicts with `-l`, `-c`, and `--files-without-match`. |
| `-l, --files-with-matches` | off | Print each matching path once. Conflicts with `-f`, `-c`, and `--files-without-match`. |
| `-c, --count` | off | Print matching-line counts per file. Conflicts with `-f`, `-l`, and `--files-without-match`. |
| `--files-without-match` | off | Print paths of candidate files that contain no match. Conflicts with `-f`, `-l`, and `-c`. |
| `-a, --agent` | off | Compact `path:line:trimmed_text` output, no timing footer, default cap of 100 results. Lines over 200 characters become match-centered `...` snippets. |
| `--max-tokens <N>` | none | Approximate token budget (~4 chars/token). Emits complete records only, stops workers when reached, and suppresses the human timing footer. |
| `--outline` | off | Show only line-leading symbol definitions. Pattern is optional; a supplied pattern is AND-ed with the outline filter. Conflicts with `-f`. |
| `-m, --max-results <N>` | unlimited (100 with `-a`) | Global result cap. Content mode counts matching lines; file modes count file records. `0` returns nothing. |
| `--max-count <N>` | none | Per-file cap on matching lines. Applies to content and count modes; `0` suppresses content/count results. |
| `-j, --threads <N>` | logical CPUs | Worker-thread count; must be a positive integer (`>= 1`). Ignored by `--sort`, which is always single-threaded. |
| `-F, --fixed-strings` | off | Treat the pattern as a literal string instead of a regex. |
| `-i, --ignore-case` | off | Force case-insensitive search. Conflicts with `-s`. |
| `-s, --case-sensitive` | off | Force case-sensitive search. Conflicts with `-i`. |
| `-C, --context <N>` | `0` | Show `N` lines before and after each match in content mode. |
| `--json` | off | Emit newline-delimited JSON records; suppresses the human footer. |
| `--max-filesize <SIZE>` | none | Skip files larger than `SIZE` before reading. Accepts `B`, `K`, `M`, `G` (binary units; also `KB`/`KiB`/`MB`/`MiB`/`GB`/`GiB`). Alias: `--max-file-size`. |
| `-g, --glob <GLOB>` | none | Gitignore-style include/exclude glob; prefix with `!` to exclude. Repeatable. |
| `--hidden` | off | Include hidden files and directories. |
| `--no-ignore` | off | Do not respect `.ignore`, `.gitignore`, global git excludes, or parent ignore files. |
| `--follow` | off | Follow symbolic links during traversal. |
| `--sort` | off | Sort results by path and line. Single-threaded, deterministic; makes `--max-results` truncation deterministic. |
| `--stats` | off | Print scan counters to stderr after rendering. |
| `-h, --help` | | Print help. |
| `-V, --version` | | Print version. |

Size grammar: an unsigned integer (no decimals or negatives) followed by an optional case-insensitive suffix — none or `B` = bytes, `K`/`KB`/`KiB` = ×1024, `M`/`MB`/`MiB` = ×1024², `G`/`GB`/`GiB` = ×1024³. Whitespace before the suffix is allowed; invalid or overflowing values exit `2`.

### Modes and examples

```powershell
# Regex search, smart-case by default
ripseek -a "fn\s+main" .

# Literal search: regex metacharacters are not special
ripseek -a -F "foo.bar(" src

# Force case-insensitive or case-sensitive matching
ripseek -a -i "Needle" .
ripseek -a -s "Needle" .

# Show surrounding context (context lines use '-' instead of ':')
ripseek -a -F -C 2 "unwrap()" src

# Find by file name
ripseek -a -f "Cargo.toml" .
ripseek -a -f -t rust "main" .

# Every matching path exactly once
ripseek -a -l "unsafe" .

# Matching-line counts per file
ripseek -a -c -t rust "TODO" .

# Paths that contain no match (binary files skipped)
ripseek -a --files-without-match -t rust "TODO" .

# Limit matches per file and globally
ripseek -a --max-count 3 -m 50 "unwrap()" src

# Cap output by token budget
ripseek -a --max-tokens 2000 "unwrap()" src
ripseek --json --max-tokens 500 -F "needle" .

# Truncate minified lines automatically
ripseek -a -F "API_KEY" dist

# Patternless or patterned outline
ripseek -a --outline
ripseek -a --outline -F "Session" src

# Hidden / ignored files and diagnostics
ripseek -a --hidden --no-ignore "secret" .
ripseek --json --stats -F "needle" .
```

`--max-results` is global and counts matching lines in content mode (one slot per match) or file records in `-f`, `-l`, `--files-without-match`, and `-c` modes. Context lines never consume slots, and after-context following the final match is still printed. `--max-count` is an independent per-file cap; `-l` and `--files-without-match` already stop a file at its first match, and `--files-without-match` skips binary files. With `--sort`, results are collected before rendering, so `--max-tokens` still truncates output but cannot stop scanning early.

### `--outline` reference

`--outline` adds an independent, line-anchored filter while the user pattern selects text within eligible lines (AND semantics). With no pattern, every definition line is shown. The built-in outline pattern is:

```regex
^\s*(?:(?:pub(?:\s*\([^)]*\))?|public|private|protected|internal|async|unsafe|const|static|final|abstract|sealed|default|declare|export|open|override|virtual|partial|inline|suspend|data|readonly)\s+)*(?:fn|function|class|struct|interface|def|enum|trait|export|object)\s
```

- Leading whitespace is allowed; the definition keyword must be followed by whitespace.
- Recognized leading modifiers: `pub`, `pub(...)`, `public`, `private`, `protected`, `internal`, `async`, `unsafe`, `const`, `static`, `final`, `abstract`, `sealed`, `default`, `declare`, `export`, `open`, `override`, `virtual`, `partial`, `inline`, `suspend`, `data`, `readonly`.
- Recognized definition keywords: `fn`, `function`, `class`, `struct`, `interface`, `def`, `enum`, `trait`, `export`, `object`.
- It is anchored to the start of a line, so mentions inside comments, strings, or expressions do not match.
- `ripseek -a --outline src` treats the existing `src` path as the search root; pass a pattern plus an explicit path such as `ripseek -a --outline Session src` when filtering definitions.

### Agent mode and token budget

- Agent mode trims surrounding whitespace on each rendered line and prints `path:line:text` (context lines use `path-line-text`). There is no timing footer, and the default global cap is 100 unless `-m` is supplied.
- Any rendered line longer than 200 characters is shortened to a 200-character window centered on the first match, prefixed/suffixed with `...` where text was cut. JSON output is never truncated.
- `--max-tokens` estimates each rendered record as `ceil((characters + 1) / 4)`, including the newline. A record is written only if it fits completely; records are never split, so JSONL remains valid. Once the budget is reached, workers are told to stop and remaining files are abandoned (except under `--sort`, where scanning already finished). The human footer is suppressed whenever `--max-tokens` is set.

### Search JSONL schema (`--json`)

Each stdout line is one standalone JSON object. There is no surrounding array and no summary footer.

| `type` | Fields | Field types | Emitted by |
| --- | --- | --- | --- |
| `match` | `path`, `line`, `text`, `type` | string, number (1-based), string, `"match"` | Content searches |
| `context` | `path`, `line`, `text`, `type` | string, number (1-based), string, `"context"` | Content searches with `-C > 0` |
| `file` | `path`, `type` | string, `"file"` | `-f`, `-l`, `--files-without-match` |
| `count` | `path`, `count`, `type` | string, number, `"count"` | `-c` |

```json
{"path":"src/main.rs","line":3,"text":"fn main() {","type":"match"}
{"path":"src/main.rs","line":4,"text":"    let cli = ripseek::Cli::parse();","type":"context"}
{"path":"src/main.rs","type":"file"}
{"path":"src/main.rs","count":1,"type":"count"}
```

- `path` uses the platform's displayed relative/supplied spelling (for example `src/main.rs` or `src\main.rs`).
- `text` strips the newline and a CRLF carriage return; content mode validates UTF-8, and invalid UTF-8 files are skipped. `line` is 1-based.
- `--sort` emits records in path-then-line order deterministically; parallel runs without `--sort` have nondeterministic record order.
- `--stats` writes to stderr, so adding it leaves the JSONL stream on stdout untouched.

### Human and agent output formats

Default human output uses `:` for matches, `-` for context lines, and `--` between disjoint context groups:

```text
src\ctx.txt-1- one
src\ctx.txt:2: match
src\ctx.txt-3- two
--
src\ctx.txt-5- four
src\ctx.txt:6: match
src\ctx.txt-7- five

2 matches found in 1.83 ms
```

The footer is printed only for human output without `--max-tokens`:

| Mode | Footer |
| --- | --- |
| Content | `N matches found in X.XX ms` |
| `-f`, `-l`, `--files-without-match` | `N files found in X.XX ms` |
| `-c` | `N matches found in M files in X.XX ms` |

Agent output:

```text
src\ctx.txt:2:match
src\ctx.txt:3:match here
```

### Scan statistics (`--stats`)

`--stats` prints five lines to stderr after the search finishes:

| Line | Meaning |
| --- | --- |
| `files scanned: <N>` | Candidate files that passed filters and were opened/scanned. |
| `files matched: <N>` | Files with at least one reported match. |
| `matching lines: <N>` | Matching lines observed (matching lines, not per-line occurrences). |
| `bytes searched: <human> (<bytes> bytes)` | Bytes scanned; `<human>` uses binary units (`B`, `KiB`, `MiB`, `GiB`, `TiB`) with two decimals above bytes. |
| `elapsed: <X.XX> ms` | Wall-clock time for the whole search. |

```text
files scanned: 1931
files matched: 412
matching lines: 12910
bytes searched: 66.71 MiB (69949587 bytes)
elapsed: 133.07 ms
```

Counters reflect work actually performed. Early exits (`-l`, `--files-without-match`, `--max-count`, `--max-results`, `--max-tokens`) can stop a file or the walk before every byte is read, so totals are lower than a full scan.

## Map

`ripseek map [PATH]` produces a parallel, ignore-aware structural outline using tree-sitter for Rust, Java, Python, TypeScript/TSX, and JavaScript.

### Real-world recipes

| Goal | Command |
| --- | --- |
| Survey an unfamiliar repo before reading bodies | `ripseek map . --max-lines 200` |
| Map one directory or file | `ripseek map src --max-lines 120` / `ripseek map src/lib.rs` |
| Feed structure to a script | `ripseek map . --json --max-filesize 2M` |
| Ignore generated bundles but keep configs | `ripseek map . --max-filesize 512K` |

### Flags

| Flag | Default | Description |
| --- | --- | --- |
| `[PATH]` | `.` | Directory or file to map. Missing paths exit `2`. |
| `--max-lines <N>` | `300` | Limit output. In text mode counts header + symbol lines; in JSON mode counts file objects. |
| `--max-filesize <SIZE>` | `2M` | Skip files larger than `SIZE`. Alias: `--max-file-size`. Same size grammar as search. |
| `--json` | off | Emit one JSON object per file with a `symbols` array (JSONL). |

### Recognized files and symbol kinds

- **Parsed languages:** `.rs`, `.java`, `.py`, `.pyi`, `.ts`, `.mts`, `.cts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs` (case-insensitive).
- **Text/config files reported without symbols:** `.toml`, `.json`, `.md`, `.astro` (`"supported": false`).
- **Other extensions:** omitted. Binary files (NUL bytes), invalid UTF-8 files, and files over `--max-filesize` are skipped.
- **Always-skipped directories:** `.git`, `target`, `node_modules`, `build`, `.gradle` (case-insensitive, below the walk root, even with custom ignore rules). Hidden entries and ignore files follow `ignore` defaults.
- **Symbol kinds:** `import`, `class`, `interface`, `struct`, `enum`, `trait`, `impl`, `function`, `method`. Function/method bodies are stripped; signatures collapse whitespace to a single line and remove a trailing `{`, `;`, or `:`. JS/TS `export` declarations keep their `export` prefix and line; re-exports count as imports. Java records report as `class`.
- **Prioritization:** files sort by symbol count descending, then modification time descending, then display path ascending.

### Text output

```text
src/lib.rs (12 symbols)
  4 | use std::fs;
  18 | pub struct Config
  42 | pub fn run(&self) -> Result<(), String>
Cargo.toml (42 lines)
```

Supported files print `path (N symbols)` followed by `  LINE | SIGNATURE` lines. Text/config files print `path (N lines)`.

### Map JSONL schema (`--json`)

Each line is one file object; output is capped at `--max-lines` file objects.

| Field | Type | Description |
| --- | --- | --- |
| `type` | `"file"` | Record type. |
| `path` | string | Path with a leading `./` stripped. |
| `language` | string | `rust`, `java`, `python`, `typescript`, `tsx`, `javascript`, or the text language `toml`, `json`, `markdown`, `astro`. |
| `line_count` | number | Number of lines in the decoded file. |
| `supported` | boolean | `true` when tree-sitter parsed the file; `false` for text/config files with empty symbols. |
| `symbols` | array | Objects with `kind` (string), `line` (1-based number), optional `name` (string), and `signature` (string). |

```json
{"type":"file","path":"src/lib.rs","language":"rust","line_count":640,"supported":true,"symbols":[{"kind":"import","line":4,"signature":"use std::fs;"},{"kind":"function","line":42,"name":"run","signature":"pub fn run(&self) -> Result<(), String>"}]}
{"type":"file","path":"Cargo.toml","language":"toml","line_count":42,"supported":false,"symbols":[]}
```

## Read

`ripseek read <TARGETS>...` reads files and inclusive, 1-indexed line ranges in a single invocation.

### Real-world recipes

| Goal | Command |
| --- | --- |
| Read whole files and slices together | `ripseek read src/main.rs:1-40 src/lib.rs:200-260 Cargo.toml` |
| Read a single line | `ripseek read CHANGELOG.md:12` |
| Windows drive path with range | `ripseek read "C:\work\app\main.rs:2-4"` |
| JSONL for wrappers | `ripseek read --json src/main.rs:8-20 src/lib.rs:1` |

### Target grammar

Targets are parsed by looking at the **last** `:` in each argument. The suffix is treated as a range only if it is non-empty and contains only ASCII digits and `-`.

| Target | Meaning |
| --- | --- |
| `path` | Entire file. |
| `path:LINE` | Single 1-indexed line. |
| `path:START-END` | Inclusive 1-indexed range with `START >= 1`, `END >= 1`, and `START <= END`. |
| `C:\work\file.rs` | Windows drive path with no numeric suffix → whole file. |
| `C:\work\file.rs:2-4` | Windows drive path plus range suffix. |

### Flags

| Flag | Description |
| --- | --- |
| `<TARGETS>...` | One or more targets as described above. Required. |
| `--json` | Emit `{"type":"line","path":...,"line":...,"text":...}` JSONL records instead of headers and `LINE | TEXT`. |

### Output

Human output prints a header with the raw target text, then lines as `LINE | TEXT`. A blank line separates multiple file blocks:

```text
== src/main.rs:1-2 ==
1 | fn main() {
2 |     run();

== Cargo.toml ==
1 | [package]
```

(`--json` omits headers and blank lines.) Each selected line is decoded as lossy UTF-8; a `\r` is stripped from newline-terminated lines (CRLF). A final line without a newline keeps any trailing `\r`, matching `str::lines`.

### Read JSONL schema (`--json`)

| Field | Type | Description |
| --- | --- | --- |
| `type` | `"line"` | Record type. |
| `path` | string | Displayed path with the range suffix removed. |
| `line` | number | 1-based line number. |
| `text` | string | Decoded line text (lossy UTF-8, CRLF trimmed). |

```json
{"type":"line","path":"src/main.rs","line":1,"text":"fn main() {"}
{"type":"line","path":"src/main.rs","line":2,"text":"    run();"}
```

### Warnings, errors, and exit codes

- Targets are processed in argument order. Non-empty files are memory-mapped with a buffered fallback; empty files need no read.
- Ranges stop scanning once `END` is reached. After scanning, `END` past EOF is clamped and prints `warning: <path>: end line N exceeds file length (M lines); clamped to M`. A start past EOF prints `warning: <path>: start line N is beyond end of file (M lines)` and emits no lines. Empty files print `warning: <path>: file is empty; no lines to print`. Warnings go to stderr and still exit `0`.
- Invalid targets/ranges, directories, missing files, and unreadable files print `error: ...` to stderr, skip the target, continue with later targets, and make the command exit `2`. Partial output from valid targets is still written.

## Edit

`ripseek edit` applies a JSON batch of literal search-and-replace edits atomically.

### Real-world recipes

| Goal | Command |
| --- | --- |
| Apply a saved batch of edits | `ripseek edit --patch-file edits.json` |
| Pipe an edit workspace from a tool | `ripseek edit --stdin < edits.json` |
| Delete a repeated-to-once marker | `[{"file":"a.txt","search":"TODO: ","replace":""}]` |

Create `edits.json`:

```json
[
  { "file": "src/main.rs", "search": "old_call()", "replace": "new_call()" },
  { "file": "src/lib.rs", "search": "Session::new()", "replace": "Session::with_config(cfg)" }
]
```

```powershell
ripseek edit --patch-file edits.json
'[{"file":"src/main.rs","search":"old()","replace":"new()"}]' | ripseek edit --stdin
```

```bash
ripseek edit --patch-file edits.json
printf '%s' '[{"file":"src/main.rs","search":"old()","replace":"new()"}]' | ripseek edit --stdin
```

### Flags

| Flag | Description |
| --- | --- |
| `--stdin` | Read the JSON edit array from standard input. Conflicts with `--patch-file`; one of the two is required. |
| `--patch-file <PATH>` | Read the JSON edit array from a file. Conflicts with `--stdin`. |

### Payload schema

The payload must be a JSON **array** of objects. An empty array is a successful no-op (exit `0`, no output, no file access).

| Field | Type | Constraints |
| --- | --- | --- |
| `file` | string | Path to a readable UTF-8 text file (or symlink target). Non-string or missing → exit `2`. Missing/unreadable file → error and whole batch aborts. |
| `search` | string | Required, non-empty. Treated as a literal, not a regex. Must resolve to exactly one match after earlier edits in the batch. |
| `replace` | string | Required; may be empty to delete text. |

Unknown extra fields are ignored. Malformed JSON, a non-array root, non-object items, missing fields, non-string fields, and empty `search` all fail with exit `2` before any writes.

### Validation, whitespace fallback, and atomic commit

1. Edits are grouped by canonicalized file path in first-seen order; operations within a file run in input order against an in-memory copy.
2. Exact matches include overlapping occurrences (for example `aa` in `aaa` matches twice). Exactly one match is replaced. Multiple exact matches create a conflict listing the count and matching line numbers.
3. If there are zero exact matches, a whitespace-normalized fallback is built: literal chunks are escaped and each whitespace run becomes `\s+` (so it can span line breaks). Exactly one fallback match is replaced; zero matches report `search not found (0 matches)`; multiple fallback matches report the count and line numbers.
4. All errors and conflicts across the whole batch are collected. If any exist, `edit` prints `edit aborted (N problem(s)); no files were modified:` plus one line per problem and exits `2`. No target file is modified.
5. Changed files with supported code extensions are reparsed with tree-sitter; newly introduced `ERROR` node lines print `warning: <file>: edit introduced syntax error(s) at line(s) ...` on stderr. Warnings do not block the write, and pre-existing syntax errors are ignored.
6. Changed files are staged to unique same-directory hidden temp files (`.name.ripseek-<pid>-<nonce>.tmp`), written with `flush` and `sync_all`, given the original permissions, then atomically renamed into place. Unchanged files are skipped.
7. A compact unified diff is printed to stdout for each changed file.

### Diff output format

```diff
--- src/main.rs
+++ src/main.rs
@@ -10,1 +10,1 @@
-    old_call();
+    new_call();
```

- `--- path` and `+++ path` use the file path as supplied (first spelling for grouped edits).
- One hunk covers the changed middle between common line prefix/suffix. The header is `@@ -oldStart,oldLen +newStart,newLen @@`; `oldStart`/`newStart` are 1-based when the side is non-empty and equal the common prefix length when it is empty.
- Lines begin with a space (context), `-` (removed), or `+` (added). Unchanged files emit no diff.
- When `oldLen * newLen` exceeds 250,000 cells, the diff switches from an LCS matrix to a linear rendering of all removals followed by all additions to keep memory bounded.

## Err

`ripseek err [--warnings] -- <COMMAND>...` runs a command, condenses its output to actionable errors, and preserves its exit code.

### Real-world recipes

```powershell
# Rust
ripseek err -- cargo check --all-targets
ripseek err -- cargo test --no-run
ripseek err --warnings -- cargo clippy --all-targets

# Java
ripseek err -- mvn test
ripseek err -- gradle build

# Node (Windows needs the .cmd shim)
ripseek err -- npm.cmd run build
ripseek err --warnings -- npm.cmd test
```

```bash
# macOS / Linux
ripseek err -- cargo check --all-targets
ripseek err -- mvn test
ripseek err -- npm run build
ripseek err --warnings -- npm test
```

### Flags

| Flag | Description |
| --- | --- |
| `--warnings` | Include warning blocks in the filtered output and treat warning lines as anchors. |
| `-- <COMMAND>...` | Command and arguments to run (required, trailing var-arg; place after `--`). |

### Filtering behavior

- Runs the child with `stdin` set to null, captures stdout and stderr concurrently, merges both streams in arrival order, and decodes lossily as UTF-8.
- Strips ANSI CSI sequences and OSC strings; removes carriage-return progress redraws (keeps the text after the last `\r` on each line); trims trailing whitespace.
- Removes progress bars, percentage lines, spinner characters, and build/download progress noise (`compiling`, `checking`, `building`, `linking`, `finished`, `downloading`, `fetching`, `extracting`, `unpacking`, `resolving`, `updating`, `installing`, `running`, and similar).
- Unless `--warnings` is passed, removes `warning`/`warn` (and `npm warning`/`npm warn`) blocks including indented continuation lines (`-->`, `N |`, `|`, `=`, `--`, `^`, `note:`, `help:`).
- Recognizes actionable anchors: `error[E...]`, `^error` (word boundary or `:`), `\bERROR\b`, `\bTS####\b` (3–5 digits), `Exception`, and `file:line` / `file:line:col` (including Windows drive paths). With `--warnings`, warning lines are anchors too.
- Deduplicates identical anchor lines and consecutive identical lines, groups each anchor with two lines of context, merges overlapping or adjacent ranges, deduplicates identical groups, and prints groups separated by one blank line to stdout.
- If no anchors are recognized, prints the filtered, deduplicated output instead.

### Exit codes for `err`

- Returns the wrapped command's exit code reported by the OS (on Windows, a full process exit code rather than only `0`–`255`; on Unix, a signal termination maps to `128 + signal`).
- Exits `2` if the command cannot be spawned (missing binary, permission denied) or the command list is empty.
- Output may be empty (for example a completely quiet successful command or noise-only output); stdout is still empty and the child's exit code is returned.

## Smart case

Smart-case is the default for both regex and fixed-string searches.

| Pattern | Behavior |
| --- | --- |
| `needle` | Case-insensitive |
| `Needle` | Case-sensitive |
| `-i Needle` | Case-insensitive (explicit override) |
| `-s needle` | Case-sensitive (explicit override) |
| `-F needle` | Literal, case-insensitive |
| `-F Needle` | Literal, case-sensitive |

Escaped characters inside regex patterns are skipped when detecting uppercase literals, so constructs such as `\S` do not force case-sensitive matching; `\\S` still does. `-i` and `-s` conflict. For non-ASCII literals, case-insensitive matching falls back to a Unicode-aware byte regex; ASCII literals use a `memchr` candidate scan.

## Language presets

`-t, --type` filters by extension using built-in presets. Multiple `-t` flags are OR-ed; combining `-t` with `-e` requires both filters to pass. Unknown names exit `2` and print the canonical list.

| Preset | Aliases | Extensions |
| --- | --- | --- |
| `rust` | `rs` | `.rs` |
| `java` | | `.java` |
| `python` | `py` | `.py`, `.pyi` |
| `typescript` | `ts` | `.ts`, `.tsx`, `.mts`, `.cts` |
| `javascript` | `js` | `.js`, `.jsx`, `.mjs`, `.cjs` |
| `go` | | `.go` |
| `c` | | `.c`, `.h` |
| `cpp` | `c++`, `cxx` | `.cpp`, `.cc`, `.cxx`, `.hpp`, `.hh`, `.hxx`, `.h` |
| `csharp` | `cs`, `c#` | `.cs` |
| `ruby` | `rb` | `.rb`, `.rake` |
| `php` | | `.php` |
| `kotlin` | `kt` | `.kt`, `.kts` |
| `swift` | | `.swift` |
| `shell` | `sh`, `bash` | `.sh`, `.bash`, `.zsh`, `.fish` |
| `html` | | `.html`, `.htm` |
| `css` | | `.css` |
| `json` | | `.json` |
| `yaml` | `yml` | `.yaml`, `.yml` |
| `toml` | | `.toml` |
| `markdown` | `md` | `.md`, `.markdown` |
| `sql` | | `.sql` |
| `xml` | | `.xml` |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Search completed, including zero matches. `map` succeeded. `read` succeeded (range-clamp/empty-file warnings do not change the code). `edit` succeeded, including an empty edit array or edits that produced no changes. `err` wrapped a command that exited `0`. |
| `2` | CLI parse/validation errors (unknown flags, missing arguments, conflicting mode flags, invalid thread count, size, type, or glob); invalid regex; missing `map` path; `map`/`search` output write failure; `read` invalid target/range, directory, missing or unreadable file; `edit` read/parse/schema failure, missing/unreadable target, conflict, or commit/write failure; `err` empty command or spawn failure; fatal output failure. |
| Child code (OS-defined) | `err` returns the wrapped command's exit code (on Windows, the full process exit code; on Unix, signal termination maps to `128 + signal`). |

Notable consequences:

- Unlike `grep`, **no matches is exit code `0`**. Scripts should inspect stdout or JSON records rather than relying on exit code `1`.
- `edit` conflicts and validation failures exit `2` and leave all target files untouched.
- `err` uses stdout for rendered errors and preserves the child's status, so it composes directly in CI and agent tool calls.
- On Unix, `err` maps a signal-terminated child to `128 + signal` (for example `SIGKILL` → `137`).

## Cross-platform human recipes

### Windows PowerShell

```powershell
# 1. Orient with a structural map
ripseek map src --max-lines 120

# 2. Find candidate files with a token budget
ripseek -a -l -t rust --max-tokens 1000 "SessionStore" .

# 3. Read the relevant ranges
ripseek read src/session.rs:1-120 src/lib.rs:1-40

# 4. Apply a validated edit batch and review the diff
ripseek edit --patch-file edits.json

# 5. Build and keep only actionable errors
ripseek err -- cargo check --all-targets

# Parse JSONL in PowerShell
ripseek --json -F "needle" src | ForEach-Object { $_ | ConvertFrom-Json }
```

### Windows cmd.exe

```bat
ripseek map src --max-lines 120
ripseek -a -F "needle" src
ripseek read src\main.rs:1-40 Cargo.toml
ripseek edit --patch-file edits.json
ripseek err -- npm.cmd run build
```

In `cmd.exe`, quote patterns with double quotes and pass `.cmd` shims explicitly to `err`.

### macOS and Linux (bash / zsh)

```bash
# 1. Orient with a structural map
ripseek map src --max-lines 120

# 2. Find candidates (single quotes protect regex and literal punctuation)
ripseek -a -l -t rust --max-tokens 1000 'SessionStore' .

# 3. Read relevant ranges in one call
ripseek read src/session.rs:1-120 src/lib.rs:1-40

# 4. Apply a validated edit batch
ripseek edit --patch-file edits.json

# 5. Build and condense errors
ripseek err -- cargo check --all-targets

# Parse JSONL with jq when installed
ripseek --json -F 'needle' src | jq -r 'select(.type == "match") | "\(.path):\(.line):\(.text)"'
```

## Setup

```text
ripseek setup [--global | --project] [--dry-run] [-y, --yes]
```

Safely configures installed AI coding agents (`~/.claude/CLAUDE.md`, `~/.config/opencode/AGENTS.md`, `~/.gemini/GEMINI.md`, `~/.codex/AGENTS.md`) or the current project's `./AGENTS.md` (`--project`) using idempotent `<!-- ripseek:start -->` / `<!-- ripseek:end -->` markers and atomic writes.

| Flag | Default | Description |
| --- | --- | --- |
| `--global` | on (when `--project` is omitted) | Update existing user-level agent directories under `$HOME` / `%USERPROFILE%`. Conflicts with `--project`. |
| `--project` | off | Create or update `./AGENTS.md` in the current directory. Conflicts with `--global`. |
| `--dry-run` | off | Preview planned changes without modifying any files. |
| `-y, --yes` | off | Skip the confirmation prompt before writing. |

### Multi-command workflows

**Onboard to a repository**

```bash
ripseek map . --max-lines 150
ripseek -a -F --max-tokens 2000 "entry_point" src
ripseek read src/main.rs:1-80 src/config.rs:1-60
```

**Refactor safely**

```bash
ripseek -a -l -F "old_shared_helper" .
ripseek read src/a.rs:10-80 src/b.rs:20-90
ripseek edit --patch-file edits.json
ripseek err -- cargo test --no-run
```

**Check generated bundles without blowing context**

```bash
ripseek -a -F "API_KEY" dist
ripseek -a --json -F "API_KEY" dist | jq -c 'select(.type == "match")'
```
