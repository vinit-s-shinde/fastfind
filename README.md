# fastfind

**Multi-core code search built for developers and AI coding agents.**

[![License: Apache 2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)

`fastfind` is a fast, ignore-aware CLI searcher written in Rust. It pairs parallel directory traversal with agent-first output — compact trimmed lines, file lists, per-file counts, and JSONL — plus the flags agents actually reach for: token budgets, minified-line truncation, symbol outlines, language presets, globs, context, hidden-file overrides, deterministic sorting, per-file match limits, and scan statistics.

Under the hood it scans bytes, reuses per-worker buffers, memory-maps large files, and streams results through a bounded queue so a full-drive search does not balloon memory.

```powershell
fastfind -a "fn main" .
```

One binary. No config files. Predictable output.

---

## Why fastfind

Windows developers usually choose between built-in tools that are convenient but limited, and general-purpose search tools that are powerful but produce output an agent has to reshape. `fastfind` sits in the middle: a focused search surface whose defaults are tuned for code agents.

| Need | Windows built-ins | macOS built-ins | ripgrep | **fastfind** |
| --- | --- | --- | --- | --- |
| Multi-core content search | No | No (`grep`/`find` single-threaded) | Yes | **Yes** |
| Ignore-aware traversal (`.gitignore`, `.ignore`) | No | No | Yes | **Yes** |
| Smart-case by default | No | No (`-i` opt-in) | Opt-in | **Yes** |
| Agent-sized, whitespace-trimmed output | No | No | Compose flags | **Built-in `-a`** |
| Minified-line truncation around the match | No | No | No | **Built-in with `-a`** |
| Token-budgeted output | No | No | Compose `--max-count` | **`--max-tokens`** |
| Symbol-definition outline | No | No | No | **`--outline`** |
| File lists / per-file counts | Partial | `grep -l` / `grep -c` | `-l` / `-c` | **`-l` / `-c`** |
| Built-in JSONL records | No | No | Yes | **Yes** |
| Language presets | No | No | `-t` | **`-t`** |
| Context lines | `Select-String` | `grep -C` | `-C` | **`-C`** |
| Deterministic sorted results | `Sort-Object` | Pipe to `sort` | `--sort` | **`--sort`** |
| Worker-thread control | No | No | `-j` | **`-j`** |
| Memory-mapped large files | No | No | `--mmap` opt-in | **Automatic above 64 KiB** |
| Per-file match limit | No | `grep -m` | `-m` | **`--max-count`** |
| Scan statistics | No | No | `--stats` | **`--stats`** |
| Bounded result memory | No | No | Yes | **Bounded queue** |

Ripgrep remains the benchmark for general-purpose search and is an excellent tool. `fastfind` focuses on the agent loop: the few operations that dominate AI-assisted coding are first-class flags, with a compact agent result cap enabled by default and an optional output token budget. See [BENCHMARKS.md](BENCHMARKS.md) for 100,000-file Windows & macOS head-to-head results.

### Built for token budgets

- `-a` trims whitespace, suppresses the summary footer, and caps results at 100 by default.
- `-a` also shortens lines longer than 200 characters to a match-centered `...snippet...` window, so one minified bundle cannot consume the whole context window.
- `--max-tokens` estimates output at roughly four characters per token and stops after the last complete record that fits. The human summary is suppressed so the budget is not quietly exceeded.
- `--outline` keeps only common definition lines (`fn`, `function`, `class`, `struct`, `interface`, `def`, `export`, `enum`, `trait`) for a quick map of an unfamiliar repository.
- `-l` answers *which files contain this symbol?* in one path per file.
- `-c` answers *how many hits per file?* without dumping every matching line.
- `--json` emits one self-contained record per line, ready for a tool call or a pipe.
- `--max-count` bounds output per file, not just globally.
- `--stats` reports files scanned, files matched, matching lines, bytes searched, and elapsed time on stderr.

### Built for trust

- Binary files are detected by NUL bytes before their results are committed. Content mode also rejects invalid UTF-8 per file; count and list modes scan bytes directly and can search non-UTF-8 text.
- `--sort` produces a deterministic path/line order, which makes snapshots and diffs stable.
- Smart-case behaves the way developers expect: lowercase searches ignore case; a pattern with uppercase letters becomes case-sensitive.
- Invalid regexes, globs, types, sizes, and thread counts fail fast with exit code `2`.

---

## Quick start

**Prerequisite:** a recent stable Rust toolchain (2021 edition). The project is developed Windows-first and portable to macOS and Linux. On Windows, the MSVC target also needs a working linker — see [Building on Windows](#building-on-windows).

```powershell
# Build from the repository root
cargo build --release
.\target\release\fastfind.exe --version

# Install the latest commit directly from GitHub
cargo install --git https://github.com/vinit-s-shinde/fastfind

# Or install from a local checkout onto your PATH
cargo install --path .
fastfind --help
```

Run your first search (install first, or use `.\target\release\fastfind.exe`):

```powershell
fastfind -a "fn main" src
```

```text
src\main.rs:3:fn main() {
```

Examples below assume `fastfind` is on `PATH` via `cargo install --path .`. `-a` (`--agent`) is the recommended mode for AI agents and scripts. Drop it for normal human-readable output with a timing summary.

---

## Usage

### Search code

```powershell
# Regex search, smart-case by default
fastfind -a "fn\s+main" .

# Literal search: regex metacharacters are not special
fastfind -a -F "foo.bar(" src

# Force case-insensitive or case-sensitive matching
fastfind -a -i "Needle" .
fastfind -a -s "Needle" .
```

### Show surrounding context

```powershell
fastfind -a -F -C 2 "unwrap()" src
```

Context lines use `-` instead of `:` between the path, line number, and text. Human output inserts `--` between disjoint groups. Context lines do not count against `--max-results`, and after-context following the final match is still printed.

### Find by file name

```powershell
fastfind -a -f "Cargo.toml" .
fastfind -a -f -t rust "main" .
```

### List matching files or count hits

```powershell
# Every matching path exactly once — ideal when an agent only needs the file set
fastfind -a -l "unsafe" .

# Matching-line counts per file
fastfind -a -c -t rust "TODO" .
```

```text
src\lib.rs:2
src\searcher.rs:4
```

`-c` counts matching lines, not every occurrence within a line.

### Find files without matches

```powershell
fastfind -a --files-without-match -t rust "TODO" .
```

This reads each candidate file until the first hit and prints the paths that contain no match. Binary files are skipped. `--files-without-match` conflicts with `-f`, `-l`, and `-c`.

### Limit matches per file

```powershell
fastfind -a --max-count 3 "unwrap()" src
fastfind -a -c --max-count 5 -t java "catch" .
```

`--max-count` stops scanning a file after `N` matching lines and moves to the next file. It applies to content and count modes; `-l` and `--files-without-match` already stop at their first match. `--max-count 0` suppresses content and count results.

### Cap output by token budget

```powershell
# Stop after roughly 2,000 output tokens
fastfind -a --max-tokens 2000 "unwrap()" src

# Keep JSONL parseable inside a token budget
fastfind --json --max-tokens 500 -F "needle" .
```

The estimate uses four characters per token and counts the trailing newline. Records are written whole or not at all, so a JSONL stream never ends mid-object. Once the budget is reached, workers receive a stop signal and remaining files are abandoned. With `--sort`, results are collected before rendering, so the budget still truncates output but cannot undo the scan work.

### Truncate minified lines automatically

```powershell
fastfind -a -F "API_KEY" dist
```

In agent mode, any line longer than 200 characters is reduced to a window centered on the match, with `...` on each truncated end. Short lines are only whitespace-trimmed. JSON output always contains the full source line.

### Map definitions with an outline

```powershell
# Every common definition in the repository
fastfind -a --outline

# Only definitions that also match a pattern
fastfind -a --outline -F "Session" src
```

`--outline` recognizes line-leading definitions such as `fn main`, `pub async fn`, `public class Widget`, `private struct Config`, `interface User`, `def run`, `export const`, `enum`, and `trait`. The filter is anchored to the start of the line, so mentions in comments, strings, or ordinary expressions are ignored. When no pattern is supplied, every definition line is shown. A lone argument that names an existing file or directory is treated as the search root, so `fastfind -a --outline src` maps `src`. A supplied pattern is combined with the outline filter using AND; pass an explicit path (for example `fastfind -a --outline class .`) when the first argument is a pattern.

### Control threads, symlinks, and diagnostics

```powershell
# Cap concurrency on a busy machine
fastfind -a -j 4 -t java "class" .

# Follow symbolic links (opt-in)
fastfind -a --follow "needle" .

# Counters go to stderr, so JSONL on stdout stays clean
fastfind --json --stats -F "needle" .
```

`-j` defaults to logical CPUs and is ignored by `--sort`, which is always single-threaded. `--follow` is off by default to avoid cycles and surprising traversal outside the search root. `--stats` prints:

```text
files scanned: 76701
files matched: 12910
matching lines: 12910312
bytes searched: 1.42 GiB (1524629504 bytes)
elapsed: 184.84 ms
```

Counters reflect work actually performed. `-l` stops a file at its first hit, so its matching-line total counts observed matches, not every occurrence in that file.

### Filter by language, extension, or glob

```powershell
# Built-in language presets (repeatable; types are OR-ed together)
fastfind -a -t rust -t ts "fetch" .

# Single extension filter (leading dot is optional)
fastfind -a -e rs "WalkBuilder" .

# Gitignore-style includes and excludes
fastfind -a -g "*.rs" -g "!target/**" "needle" .
```

`-t` and `-e` can be combined; both filters must pass. Type presets are extension-based, not content-based.

### Search hidden or ignored files

```powershell
fastfind -a --hidden -t ts "apiKey" .
fastfind -a --no-ignore -t rust "generated" .
fastfind -a --hidden --no-ignore "secret" .
```

By default, hidden entries and files matched by `.ignore` / `.gitignore` are skipped. `--hidden` and `--no-ignore` are independent overrides.

### Structured output for tooling

```powershell
fastfind -F --json "needle" src
fastfind -l -F --json "needle" .
fastfind -c -F --json "needle" .
```

Each stdout line is a standalone JSON object (JSONL) — no surrounding array, no summary footer.

### Bound the work

```powershell
# Global result cap (agent mode defaults to 100)
fastfind -a -m 50 "needle" .

# Skip files larger than 2 MiB
fastfind -a --max-filesize 2M "binary magic" .

# Deterministic, path-sorted output
fastfind -a --sort -t rust "use std" .

# Per-file cap instead of a global cap
fastfind -a --max-count 2 -t rust "unwrap()" .

# Pin worker threads
fastfind -a -j 8 "needle" .
```

`--sort` switches traversal to a single thread and performs a final path/line sort. It trades throughput for reproducibility. `--max-results` is the global budget; `--max-count` is the per-file budget.

---

## CLI reference

```text
fastfind [OPTIONS] [PATTERN] [PATH]
```

| Flag | Default | Description |
| --- | --- | --- |
| `<PATTERN>` | required unless `--outline` | Regex or literal text to search for. |
| `<PATH>` | `.` | Directory or file to search. With `--outline`, a lone existing path is inferred as the search root. |
| `-e, --ext <EXT>` | none | Filter by one file extension (case-insensitive; leading `.` optional). |
| `-t, --type <TYPE>` | none | Filter by built-in language preset. Repeatable; multiple types are OR-ed. |
| `-f, --files` | off | Search file names/paths instead of file contents. Conflicts with `-l`, `-c`, and `--files-without-match`. |
| `-l, --files-with-matches` | off | Print each matching path once. Conflicts with `-f`, `-c`, and `--files-without-match`. |
| `-c, --count` | off | Print matching-line counts per file. Conflicts with `-f`, `-l`, and `--files-without-match`. |
| `--files-without-match` | off | Print paths of files with no match. Conflicts with `-f`, `-l`, and `-c`. |
| `-a, --agent` | off | Compact `path:line:trimmed_text` output, no summary, default cap of 100. Lines over 200 characters are truncated around the match. |
| `--max-tokens <N>` | none | Approximate token budget (~4 chars/token). Emits complete records only, stops workers when reached, and suppresses the human summary. |
| `--outline` | off | Show only line-leading symbol definitions. Pattern is optional; a supplied pattern is AND-ed with the outline filter. Conflicts with `-f`. |
| `-m, --max-results <N>` | unlimited (100 with `-a`) | Global result cap. Content mode counts matches; file modes count file records. |
| `--max-count <N>` | none | Stop scanning each file after `N` matching lines. Applies to content and count modes. |
| `-j, --threads <N>` | logical CPUs | Worker-thread count. Must be at least 1. Ignored by `--sort`. |
| `-F, --fixed-strings` | off | Treat the pattern as a literal string instead of a regex. |
| `-i, --ignore-case` | off | Force case-insensitive search. Conflicts with `-s`. |
| `-s, --case-sensitive` | off | Force case-sensitive search. Conflicts with `-i`. |
| `-C, --context <N>` | `0` | Show `N` lines before and after each match in content mode. |
| `--json` | off | Emit newline-delimited JSON records; suppresses the summary. |
| `--max-filesize <SIZE>` | none | Skip files larger than `SIZE`. Accepts `B`, `K`, `M`, `G` (binary units). Alias: `--max-file-size`. |
| `-g, --glob <GLOB>` | none | Include/exclude glob. Prefix with `!` to exclude. Repeatable. |
| `--hidden` | off | Include hidden files and directories. |
| `--no-ignore` | off | Do not respect `.ignore`, `.gitignore`, global git excludes, or parent ignore files. |
| `--follow` | off | Follow symbolic links during traversal. |
| `--sort` | off | Sort by path and line. Single-threaded, deterministic. |
| `--stats` | off | Print scan counters to stderr. |
| `-h, --help` | | Print help. |
| `-V, --version` | | Print version. |

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Search completed. This includes zero matches. |
| `2` | Invalid arguments, regex, glob, language type, or size; or a fatal output error. |

Unlike `grep`, no matches is still a successful run. Scripts should inspect stdout or JSON records rather than relying on exit code `1`.

---

## Output formats

### Human-readable (default)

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

Matches use `:`, context lines use `-`, and `--` separates disjoint context groups. The footer reports elapsed time and is suppressed in agent and JSON modes. It reads `N matches found` for content searches, `N files found` for `-f` / `-l` / `--files-without-match`, and `N matches found in M files` for `-c`. With `--stats`, a separate counter block is written to stderr.

### Agent (`-a`)

```text
src\ctx.txt:2-one
src\ctx.txt:3:match here
src\ctx.txt:4-three
```

Whitespace around the matched text is trimmed, there is no footer, and results are capped at 100 by default. Raise the cap with an explicit `-m`. Lines longer than 200 characters become `...snippet...` windows centered on the match. Add `--max-tokens` for a second, output-size cap.

### JSONL (`--json`)

```json
{"path":"src\\main.rs","line":3,"text":"fn main() {","type":"match"}
{"path":"src\\main.rs","line":4,"text":"    let cli = fastfind::Cli::parse();","type":"context"}
{"path":"src\\main.rs","type":"file"}
{"path":"src\\main.rs","count":1,"type":"count"}
```

| `type` | Fields | Emitted by |
| --- | --- | --- |
| `match` | `path`, `line`, `text` | Content search |
| `context` | `path`, `line`, `text` | Content search with `-C` |
| `file` | `path` | `-f` file-name search, `-l` files-with-matches, `--files-without-match` |
| `count` | `path`, `count` | `-c` count mode |

`text` preserves the source line after newline/CRLF trimming. Agent mode additionally trims leading and trailing whitespace for display.

---

## Smart case

Smart-case is the default. No flag is needed for the common case.

| Pattern | Behavior |
| --- | --- |
| `needle` | Case-insensitive |
| `Needle` | Case-sensitive |
| `-i Needle` | Case-insensitive (explicit override) |
| `-s needle` | Case-sensitive (explicit override) |
| `-F needle` | Literal, case-insensitive |
| `-F Needle` | Literal, case-sensitive |

Escaped characters inside regex patterns are ignored when detecting uppercase literals, so constructs such as `\S` do not accidentally force case-sensitive matching. `-i` and `-s` are mutually exclusive.

---

## Language presets

`-t, --type` filters by extension using built-in presets. Multiple `-t` flags are OR-ed; combining `-t` with `-e` requires both filters to pass.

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

Unknown types fail with exit code `2` and print the list of supported names.

---

## Architecture

```mermaid
flowchart LR
    CLI["cli.rs<br/>flags · parsing · type presets"] --> MATCH["matcher.rs<br/>bytes regex · memchr · smart-case"]
    CLI --> WALK["walker.rs<br/>ignore traversal · globs · threads · symlinks"]
    MATCH --> SEARCH["searcher.rs<br/>mmap · reusable buffers · byte scans"]
    WALK --> SEARCH
    SEARCH --> QUEUE["bounded per-file queue"]
    QUEUE --> OUT["output.rs<br/>human · agent · JSONL · stats"]
```

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Thin entrypoint: parse arguments, call `fastfind::run`, map errors to exit code `2`. |
| `src/lib.rs` | Public API and orchestration: matcher construction, outline/path inference, mode selection, thread/queue/stop setup, rendering, stats. |
| `src/cli.rs` | Clap `Cli` struct, size/thread parsers, language preset lookup. |
| `src/matcher.rs` | `regex::bytes` regexes, `memchr`/`memmem` literal matching, match offsets, outline pattern, Unicode case fallback, smart-case detection. |
| `src/walker.rs` | `WalkBuilder` + `OverrideBuilder`, parallel/sorted traversal, hidden/ignore handling, symlink following. |
| `src/searcher.rs` | Byte-level scanning, mmap fast path, reusable per-worker buffers, outline filtering, binary/UTF-8 checks, context, caps, stats. |
| `src/output.rs` | Human, `--agent`, and `--json` formatters, token budgets, agent truncation, human summary, stderr stats. |
| `tests/cli_tests.rs` | End-to-end binary tests for every flag and edge case. |
| `benches/search.rs` | Literal vs regex, count vs content, mmap vs buffered. |
| `benches/search_bench.rs` | Synthetic-repo walk and CLI count benchmarks. |

### Design invariants

- **Parallel by default, bounded by design.** Workers spread files across logical CPUs; `-j` caps them. Non-sorted runs stream per-file batches through a bounded channel to a dedicated output thread, so a full-drive scan does not accumulate one allocation per result in memory.
- **Bytes on the hot path.** Regexes are compiled as `regex::bytes::Regex` and literals use `memchr`/`memmem`. Count and list modes never convert lines to `String`; content mode validates UTF-8 only because it must render text.
- **Reusable worker state.** Each walker thread owns a scratch line buffer that grows to the largest line it has seen and is reused for subsequent files. Per-line `String`/`Vec` allocation is eliminated from count, `-l`, and `--files-without-match` scans.
- **Memory-mapped large files.** Files above 64 KiB are scanned through a zero-copy `memmap2` mapping with newline positions found by `memchr`; smaller files use a reusable `BufReader` buffer. Mapping failure falls back to buffered reads.
- **Per-file atomic output.** Hits are buffered per file and sent as one batch, so binary detection can discard a file's results and parallel context groups never interleave.
- **A single result budget.** Results are reserved with an atomic counter. Content mode claims one slot per match; file modes claim one per file. Context lines never consume slots, and trailing context is flushed after the final match. `--max-count` adds an independent per-file cap.
- **Agent-first defaults.** `-a` trims text, drops the summary footer, caps results at 100 unless `-m` is given, and shortens lines over 200 characters to a match-centered window.
- **Output-aware stopping.** `--max-tokens` is enforced by the renderer on complete records and feeds a shared stop flag back to workers, so a token-capped run does not scan the rest of the tree after the budget is exhausted.
- **Two-dimensional filtering.** `--outline` adds an independent, line-anchored definition matcher. The user pattern selects the text to highlight; the outline matcher selects the lines that are eligible.
- **Ignore-aware traversal.** `.gitignore`, `.ignore`, global git excludes, and parent ignore files are respected by default; `--hidden`, `--no-ignore`, and `--follow` opt out independently.
- **Zero configuration.** Behavior is entirely determined by flags and the files on disk.

The crate is also a library: `fastfind::run(Cli)` executes a parsed invocation, and the modules are public for integration or reuse.

---

## Performance and scaling

This repository ships a benchmark harness but does not publish benchmark numbers yet, so treat speed claims qualitatively. The implementation gets its throughput from:

- Parallel traversal across logical CPUs using the `ignore` crate, with `-j` to cap concurrency.
- `memchr` / `memmem` SIMD-backed substring search for fixed strings.
- `regex::bytes` for pattern searches without per-line UTF-8 validation in count/list modes.
- Automatic `memmap2` scanning for files above 64 KiB, avoiding `BufReader` copies.
- Reusable per-worker line buffers, so count/list scans allocate no `String` per line.
- Streaming reads for small files and early exits for `-l`, `--files-without-match`, and `--max-count`.
- A bounded per-file queue with a dedicated output consumer, replacing unbounded result accumulation.
- `--max-filesize` and `-t` to skip generated, vendored, or binary blobs.

### Benchmark harness

Two criterion suites are wired into Cargo:

```powershell
# Build benchmarks without running them (useful in CI)
cargo bench --no-run

# Literal vs regex, count vs content, mmap vs buffered
cargo bench --bench search

# Synthetic 1,000-file repository walk and CLI count comparison
cargo bench --bench search_bench
```

`benches/search.rs` generates an 8 MiB corpus under `target/bench-data/` and compares:

| Group | Measurements |
| --- | --- |
| `literal_vs_regex` | `-F`-style literal vs `regex::bytes` search |
| `count_vs_content` | `-c` count-only vs full matching-line construction |
| `mmap_vs_buffered` | forced `memmap2` vs `BufReader` on the same file |

`benches/search_bench.rs` generates a synthetic repository with ignored noise, benchmarks a raw parallel walk, and, when `target/release/fastfind.exe` exists, compares it with a `fastfind -c` CLI invocation. Criterion writes HTML and estimates under `target/criterion/`.

The main trade-offs are explicit: `--sort` disables parallel traversal; content mode must validate UTF-8 to render text; `-c` reads each candidate file to the end unless `--max-count` stops it; and memory-mapped scans assume the underlying file is not truncated concurrently, the same trade-off other grep-class tools make.

---

## Testing and quality

The project is expected to stay warning-free and fully tested:

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo bench --no-run
```

At the time of writing:

- **32 unit tests** cover size/thread parsing, language presets, CLI conflicts, smart-case, literal matching (ASCII, Unicode, invalid UTF-8), match offsets, the outline definition pattern, byte regex matching, extension/type filters, per-file caps, files-without-match, binary/UTF-8 scan behavior, token estimates, agent truncation, and byte formatting.
- **38 integration tests** exercise the compiled binary against temporary directories: fixed strings, context grouping, JSONL schemas, binary and non-UTF-8 files, CRLF handling, globs, size limits, max-result early exit, parallel output contiguity, sorted determinism, hidden/ignored overrides, file lists, counts, language presets, `--max-count`, `--files-without-match`, `--stats`, `-j`, `--follow`, the large-file mmap path, `--max-tokens` (including parallel worker shutdown), match-centered agent truncation, and patternless/patterned `--outline`.

GitHub Actions runs the suite on `windows-latest` and `macos-latest`, uploads release artifacts, and creates a GitHub Release with platform binaries when a `v*` tag is pushed.

---

## Building on Windows

`fastfind` targets Rust 2021 and is developed Windows-first. The MSVC toolchain needs a linker:

```powershell
rustc -Vv
cargo -V
cargo build --release
```

If Cargo reports `linker 'link.exe' not found`:

1. Install **Visual Studio 2022 Build Tools** with the **Desktop development with C++** workload, then reopen the terminal; or
2. Point Cargo at `rust-lld` with a Windows SDK/xwin sysroot by setting `RUSTFLAGS` (`-C linker=...\rust-lld.exe`) and `LIB` (CRT, UCRT, and UM library directories) for the session.

The second option is useful on machines where only the Rust toolchain is installed (including some CI images). It is environment setup, not project configuration — no repository files need to change.

`cargo check` and `cargo clippy` can still require linking for proc-macro build scripts in this dependency set, so verify with the same environment you use for tests.

---

## Project layout

```text
fastfind/
├── README.md
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── .github/
│   └── workflows/
│       └── release.yml        # Windows + macOS tests, artifacts, tagged release
├── src/
│   ├── main.rs                # thin CLI entrypoint
│   ├── lib.rs                 # public API and search orchestration
│   ├── cli.rs                 # Clap flags, sizes, threads, language presets
│   ├── matcher.rs             # bytes regex / literal / smart-case engine
│   ├── walker.rs              # ignore-aware traversal, threads, symlinks
│   ├── searcher.rs            # mmap/byte scanning, buffers, context, caps
│   └── output.rs              # human / agent / JSONL renderers and stats
├── benches/
│   ├── search.rs              # literal/regex, count/content, mmap/buffered
│   └── search_bench.rs        # synthetic repo walk and CLI comparison
└── tests/
    └── cli_tests.rs           # end-to-end binary tests
```

---

## Roadmap

- Reproducible benchmark results on a published reference corpus.
- Optional per-file memory cap for pathological single files.
- Additional encodings (UTF-16) behind an opt-in flag.
- Symlink cycle diagnostics and traversal-boundary controls.
- Prebuilt Linux binaries and checksums on GitHub Releases.
- crates.io publication with a stable library API.

---

## Limitations

- **UTF-8 text only for content output.** Content searches skip NUL bytes and invalid UTF-8 without partial results. Count, `-l`, and `--files-without-match` scan raw bytes and can search non-UTF-8 text.
- **Streaming binary detection.** Scanning can stop early: `-l` returns at the first hit, `--max-count` can stop before later bytes, and `--max-results` can end a content scan before a later binary byte is seen. In those cases a file may be reported even though later bytes are binary.
- **Line-oriented.** Patterns cannot match across line boundaries, and `-c` counts matching lines rather than total occurrences.
- **Global cap.** `--max-results` is global, not per file. Agent mode applies a default of 100; use an explicit `-m` to change it. `-m 0` returns no results.
- **Per-file cap.** `--max-count 0` suppresses content/count results. `-l` and `--files-without-match` stop at the first match regardless.
- **Token budgets are estimates.** `--max-tokens` assumes roughly four characters per token and counts complete rendered records, so actual model tokenization can differ. It never splits a line or JSON object to hit the number exactly. Sorted output is rendered after collection, so the budget cannot stop the scan early.
- **Extension-based type presets.** `-t` does not inspect file contents or shebangs.
- **Symlinks are not followed by default.** Use `--follow`; cycles are handled by the walker, but traversal can leave the search root.
- **Read-only.** `fastfind` never edits or replaces files.
- **`--sort` is single-threaded** by design, even when `-j` is given. Use it when determinism matters more than throughput.
- **Stats use stderr.** `--stats` never contaminates stdout or JSONL.
- **Mmap assumes stable files.** Truncating or rewriting a file during a memory-mapped scan has the same undefined-read caveat as other mmap-based search tools.

---

**Repository:** [github.com/vinit-s-shinde/fastfind](https://github.com/vinit-s-shinde/fastfind)

## License

Licensed under the [Apache License, Version 2.0](LICENSE). See [LICENSE](LICENSE) for the full text.

Copyright © 2026 the fastfind contributors.

Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
