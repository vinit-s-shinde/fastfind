# ripseek

> **Blazing-fast file, symbol, and Tree-sitter AST search & structural editing for developers and AI agents.**

[![License: Apache 2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)

**`rip` + `seek`**: `rip` stands for `ripgrep`-class multi-core Rust speed; `seek` stands for precision file, symbol, and Tree-sitter AST node lookup and structural editing.

`ripseek` is a fast, ignore-aware CLI searcher and 5-in-1 coding toolkit (`search`, `map`, `read`, `edit`, `err`) written in Rust. It pairs parallel directory traversal with agent-first output — compact trimmed lines, file lists, per-file counts, and JSONL — plus the flags developers and AI agents actually reach for: token budgets, minified-line truncation, symbol outlines, language presets, globs, context, hidden-file overrides, deterministic sorting, per-file match limits, and scan statistics. Four subcommands (`map`, `read`, `edit`, `err`) add parallel Tree-sitter structure outlines, batch line-addressed reads, validated atomic edits, and condensed build/compiler errors, and `ripseek setup` safely wires the instructions into installed AI coding agents.

Under the hood it scans bytes, reuses per-worker buffers, memory-maps large files, and streams results through a bounded queue so a full-drive search does not balloon memory.

```powershell
ripseek -a "fn main" .
```

One binary (`ripseek`). No config files. Predictable output.

---

## Why ripseek

Windows developers usually choose between built-in tools that are convenient but limited, and general-purpose search tools that are powerful but produce output an agent has to reshape. `ripseek` sits in the middle: a focused search surface whose defaults are tuned for code agents.

| Need | Windows built-ins | macOS built-ins | ripgrep | **ripseek** |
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
| Tree-sitter code map | No | No | No | **`map`** |
| Batch file/range reader | Partial | `sed` / `head` | `-A`/`-B` | **`read`** |
| Validated atomic edits | No | No | `--replace` | **`edit`** |
| Deduplicated error filtering | No | No | `--message-format` | **`err`** |

Ripgrep remains the benchmark for general-purpose search and is an excellent tool. `ripseek` focuses on the agent loop: the few operations that dominate AI-assisted coding are first-class flags and subcommands, with a compact agent result cap enabled by default and an optional output token budget. See [BENCHMARKS.md](BENCHMARKS.md) for the measured mixed-corpus Windows results, pending macOS/Linux rows, methodology, and clearly labeled historical 100,000-file results.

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

### Install

**One-line installer (recommended):**

Windows PowerShell:

```powershell
irm https://raw.githubusercontent.com/vinit-s-shinde/ripseek/main/install.ps1 | iex
```

macOS / Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/vinit-s-shinde/ripseek/main/install.sh | sh
```

The Windows installer places `ripseek.exe` in `%LOCALAPPDATA%\ripseek\bin` and adds it to your user `PATH`. The macOS/Linux installer places the binary at `~/.local/bin/ripseek` and reminds you if `~/.local/bin` is not on `PATH`.

**cargo-binstall:**

```bash
cargo binstall ripseek
```

**Winget (once published):**

```powershell
winget install ripseek
```

**From GitHub Releases (prebuilt binaries for Windows, macOS, and Linux):**

Download the latest release binary from [GitHub Releases](https://github.com/vinit-s-shinde/ripseek/releases/latest):

- **Windows (`x86_64`):** `ripseek.exe`
- **macOS:** `ripseek-macos` (chmod `+x` and place on your `PATH` as `ripseek`)
- **Linux (`x86_64`):** `ripseek-linux` (chmod `+x` and place on your `PATH` as `ripseek`)

### Build from source

**Prerequisite:** a recent stable Rust toolchain (2021 edition). `ripseek` builds on Windows, macOS, and Linux; macOS and Linux also need a working C compiler (`xcode-select --install`, `gcc`, or `clang`) for the tree-sitter grammar crates. On Windows, install Visual Studio C++ Build Tools with the **Desktop development with C++** workload so the MSVC linker is available — see [Building on Windows](#building-on-windows).

```powershell
# From crates.io (compiles from source)
cargo install ripseek

# Install the latest commit directly from GitHub
cargo install --git https://github.com/vinit-s-shinde/ripseek

# Or build from a local checkout
cargo build --release
.\target\release\ripseek.exe --version

# Or install from a local checkout onto your PATH
cargo install --path .
ripseek --help
```

On macOS and Linux:

```bash
# From crates.io (compiles from source)
cargo install ripseek

# Build and install from a local checkout
cargo install --path .
ripseek --version
```

Run your first search (install first, or use `.\target\release\ripseek.exe` on Windows or `./target/release/ripseek` on macOS/Linux):

```powershell
ripseek -a "fn main" src
```

```text
src\main.rs:3:fn main() {
```

Examples below assume `ripseek` is on `PATH` via `cargo install --path .`. `-a` (`--agent`) is the recommended mode for AI agents and scripts. Drop it for normal human-readable output with a timing summary.

---

## Usage

### Search code

```powershell
# Regex search, smart-case by default
ripseek -a "fn\s+main" .

# Literal search: regex metacharacters are not special
ripseek -a -F "foo.bar(" src

# Force case-insensitive or case-sensitive matching
ripseek -a -i "Needle" .
ripseek -a -s "Needle" .
```

### Show surrounding context

```powershell
ripseek -a -F -C 2 "unwrap()" src
```

Context lines use `-` instead of `:` between the path, line number, and text. Human output inserts `--` between disjoint groups. Context lines do not count against `--max-results`, and after-context following the final match is still printed.

### Find by file name

```powershell
ripseek -a -f "Cargo.toml" .
ripseek -a -f -t rust "main" .
```

### List matching files or count hits

```powershell
# Every matching path exactly once — ideal when an agent only needs the file set
ripseek -a -l "unsafe" .

# Matching-line counts per file
ripseek -a -c -t rust "TODO" .
```

```text
src\lib.rs:2
src\searcher.rs:4
```

`-c` counts matching lines, not every occurrence within a line.

### Find files without matches

```powershell
ripseek -a --files-without-match -t rust "TODO" .
```

This reads each candidate file until the first hit and prints the paths that contain no match. Binary files are skipped. `--files-without-match` conflicts with `-f`, `-l`, and `-c`.

### Limit matches per file

```powershell
ripseek -a --max-count 3 "unwrap()" src
ripseek -a -c --max-count 5 -t java "catch" .
```

`--max-count` stops scanning a file after `N` matching lines and moves to the next file. It applies to content and count modes; `-l` and `--files-without-match` already stop at their first match. `--max-count 0` suppresses content and count results.

### Cap output by token budget

```powershell
# Stop after roughly 2,000 output tokens
ripseek -a --max-tokens 2000 "unwrap()" src

# Keep JSONL parseable inside a token budget
ripseek --json --max-tokens 500 -F "needle" .
```

The estimate uses four characters per token and counts the trailing newline. Records are written whole or not at all, so a JSONL stream never ends mid-object. Once the budget is reached, workers receive a stop signal and remaining files are abandoned. With `--sort`, results are collected before rendering, so the budget still truncates output but cannot undo the scan work.

### Truncate minified lines automatically

```powershell
ripseek -a -F "API_KEY" dist
```

In agent mode, any line longer than 200 characters is reduced to a window centered on the match, with `...` on each truncated end. Short lines are only whitespace-trimmed. JSON output always contains the full source line.

### Map definitions with an outline

```powershell
# Every common definition in the repository
ripseek -a --outline

# Only definitions that also match a pattern
ripseek -a --outline -F "Session" src
```

`--outline` recognizes line-leading definitions such as `fn main`, `pub async fn`, `public class Widget`, `private struct Config`, `interface User`, `def run`, `export const`, `enum`, and `trait`. The filter is anchored to the start of the line, so mentions in comments, strings, or ordinary expressions are ignored. When no pattern is supplied, every definition line is shown. A lone argument that names an existing file or directory is treated as the search root, so `ripseek -a --outline src` maps `src`. A supplied pattern is combined with the outline filter using AND; pass an explicit path (for example `ripseek -a --outline class .`) when the first argument is a pattern.

### Control threads, symlinks, and diagnostics

```powershell
# Cap concurrency on a busy machine
ripseek -a -j 4 -t java "class" .

# Follow symbolic links (opt-in)
ripseek -a --follow "needle" .

# Counters go to stderr, so JSONL on stdout stays clean
ripseek --json --stats -F "needle" .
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
ripseek -a -t rust -t ts "fetch" .

# Single extension filter (leading dot is optional)
ripseek -a -e rs "WalkBuilder" .

# Gitignore-style includes and excludes
ripseek -a -g "*.rs" -g "!target/**" "needle" .
```

`-t` and `-e` can be combined; both filters must pass. Type presets are extension-based, not content-based.

### Search hidden or ignored files

```powershell
ripseek -a --hidden -t ts "apiKey" .
ripseek -a --no-ignore -t rust "generated" .
ripseek -a --hidden --no-ignore "secret" .
```

By default, hidden entries and files matched by `.ignore` / `.gitignore` are skipped. `--hidden` and `--no-ignore` are independent overrides.

### AI-agent subcommands

In addition to flat `ripseek <PATTERN> [PATH]` searches, four subcommands cover the rest of the agent loop. Subcommands cannot be combined with flat search flags; use `--` when searching for a literal subcommand word such as `map`.

```powershell
# 1. Structural code map with tree-sitter (parallel walk; respects .gitignore; skips .git, target, node_modules, build, .gradle, binaries)
ripseek map src --max-lines 120
ripseek map . --json --max-filesize 2M

# 2. Batch file and inclusive line-range reader (1-indexed)
ripseek read src/main.rs:1-40 Cargo.toml
ripseek read --json src/main.rs:8-20 src/lib.rs:1

# 3. Validated atomic batch edits from JSON (- or --patch-file)
ripseek edit --patch-file edits.json
'[{"file":"src/main.rs","search":"old()","replace":"new()"}]' | ripseek edit --stdin

# 4. Run a command and show deduplicated actionable errors with 2 lines of context
ripseek err -- cargo check --all-targets
ripseek err --warnings -- npm run build
```

- **`map [PATH]`** walks in parallel, reusing one tree-sitter parser per worker, and extracts imports, classes, interfaces, structs, enums, traits, `impl` blocks, and function/method signatures (with bodies stripped) for Rust, Java, Python, TypeScript, and JavaScript. Unsupported text/config files (`.toml`, `.json`, `.md`, `.astro`) report only path and line count. Files larger than `--max-filesize SIZE` (default `2M`, alias `--max-file-size`) are skipped before reading. Files are prioritized by symbol count, then recency; `--max-lines N` (default `300`) limits output, and `--json` emits one JSON object per file with `symbols`.
- **`read <TARGETS>...`** memory-maps non-empty files (with a buffered fallback) and scans lines lazily with `memchr`, printing `== target ==` headers plus `LINE | CONTENT`. Ranges stop scanning once `END` is reached unless its length must be checked, and only selected lines are decoded as lossy UTF-8. `--json` emits `{"type":"line","path", "line", "text"}` records. Missing files are reported on stderr while remaining targets are still read (exit code `2`); out-of-range slices are clamped with a warning without panicking.
- **`edit`** validates every edit across all target files before writing anything. `search` must match exactly once; if there is no exact match, a whitespace-normalized fallback is tried. Zero or multiple matches abort all writes and report the conflicting line numbers. Successful edits are written atomically via a temp file in the same directory and a rename, checked with tree-sitter for newly introduced syntax errors (warnings only), and shown as a compact unified diff on stdout. Large diffs fall back to a linear `-/+` rendering instead of allocating a huge LCS matrix.
- **`err -- <COMMAND>...`** combines stdout and stderr, strips ANSI escape sequences by scanning bytes with `memchr` (borrowing clean output without allocating and copying only when escapes are removed), progress bars, download/build noise, and repetitive warning blocks unless `--warnings` is passed. Actionable lines (`error[E...]`, `ERROR`, `TS####`, `Exception`, and `file:line:col`) are grouped with two lines of context, deduplicated, and printed to stdout. The wrapped command's exit code is preserved.

### Configure AI coding agents (`ripseek setup`)

`ripseek setup` adds a managed `ripseek` instructions block to AI coding agent instruction files. It is safe by design: it only targets agent directories that already exist, never creates directories for tools you have not installed, preserves existing content and line endings, and writes atomically.

```powershell
# Global mode (default): configure installed agents under $HOME / %USERPROFILE%
ripseek setup --global
ripseek setup -y                 # default --global, skip confirmation

# Project mode: create or update ./AGENTS.md in the current directory
ripseek setup --project
ripseek setup --project --yes

# Preview exact planned changes without touching any file
ripseek setup --global --dry-run
ripseek setup --project --dry-run
```

Global mode detects and updates only agents whose config directory already exists:

| Agent | Directory (must exist) | File |
| --- | --- | --- |
| Claude Code | `~/.claude` | `CLAUDE.md` |
| OpenCode | `~/.config/opencode` | `AGENTS.md` |
| Gemini CLI / Antigravity | `~/.gemini` | `GEMINI.md` |
| Codex CLI | `~/.codex` | `AGENTS.md` |

Project mode targets `./AGENTS.md`, creating it if missing or updating it if present. Managed instructions are wrapped in `<!-- ripseek:start -->` and `<!-- ripseek:end -->` markers. Re-running setup replaces only the text between those markers, preserving surrounding user content and line endings. Files without markers get the block appended after a blank line, and malformed or duplicated markers are refused with exit code `2` before anything is written. `--yes` / `-y` skips the confirmation prompt; `--dry-run` prints the planned changes and modifies nothing.

### Structured output for tooling

```powershell
ripseek -F --json "needle" src
ripseek -l -F --json "needle" .
ripseek -c -F --json "needle" .
```

Each stdout line is a standalone JSON object (JSONL) — no surrounding array, no summary footer.

### Bound the work

```powershell
# Global result cap (agent mode defaults to 100)
ripseek -a -m 50 "needle" .

# Skip files larger than 2 MiB
ripseek -a --max-filesize 2M "binary magic" .

# Deterministic, path-sorted output
ripseek -a --sort -t rust "use std" .

# Per-file cap instead of a global cap
ripseek -a --max-count 2 -t rust "unwrap()" .

# Pin worker threads
ripseek -a -j 8 "needle" .
```

`--sort` switches traversal to a single thread and performs a final path/line sort. It trades throughput for reproducibility. `--max-results` is the global budget; `--max-count` is the per-file budget.

---

## CLI reference

```text
ripseek [OPTIONS] [PATTERN] [PATH]
ripseek map [PATH] [--max-lines N] [--max-filesize SIZE] [--json]
ripseek read <TARGETS>... [--json]
ripseek edit (--stdin | --patch-file <PATH>)
ripseek err [--warnings] -- <COMMAND>...
ripseek setup [--global | --project] [--dry-run] [--yes]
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

Subcommand flags: `map` accepts `--max-lines <N>` (default `300`), `--max-filesize <SIZE>` (default `2M`, alias `--max-file-size`), and `--json`; `read` accepts `--json`; `edit` requires one of `--stdin` or `--patch-file <PATH>`; `err` accepts `--warnings` before `-- <COMMAND>...`; `setup` accepts `--global`, `--project`, `--dry-run`, and `-y` / `--yes` (defaults to `--global`).

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Search completed (including zero matches), or the subcommand succeeded. |
| `2` | Invalid arguments, regex, glob, language type, or size; a fatal output/edit/setup error (including malformed markers); or `read` encountered a missing file. |
| child code | `err` exits with the wrapped command's exit code. |

Unlike `grep`, no matches is still a successful run. Scripts should inspect stdout or JSON records rather than relying on exit code `1`. `edit` conflicts and validation failures exit with code `2` and leave all target files untouched.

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
{"path":"src\\main.rs","line":4,"text":"    let cli = ripseek::Cli::parse();","type":"context"}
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
    CLI["cli.rs<br/>flags · parsing · subcommands · type presets"] --> MATCH["matcher.rs<br/>bytes regex · memchr · smart-case"]
    CLI --> WALK["walker.rs<br/>ignore traversal · globs · threads · symlinks"]
    CLI --> AGENT["map.rs · read.rs · edit.rs · err.rs · setup.rs<br/>AI-agent subcommands"]
    SYNTAX["syntax.rs<br/>tree-sitter grammars · error checks"] --> AGENT
    MATCH --> SEARCH["searcher.rs<br/>mmap · reusable buffers · byte scans"]
    WALK --> SEARCH
    SEARCH --> QUEUE["bounded per-file queue"]
    QUEUE --> OUT["output.rs<br/>human · agent · JSONL · stats"]
```

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Thin entrypoint: parse arguments, call `ripseek::execute`, exit with its status or map errors to exit code `2`. |
| `src/lib.rs` | Public API and orchestration: subcommand dispatch, matcher construction, outline/path inference, mode selection, thread/queue/stop setup, rendering, stats. |
| `src/cli.rs` | Clap `Cli` struct, subcommands (`map`, `read`, `edit`, `err`, `setup`), size/thread parsers, language preset lookup. |
| `src/matcher.rs` | `regex::bytes` regexes, `memchr`/`memmem` literal matching, match offsets, outline pattern, Unicode case fallback, smart-case detection. |
| `src/walker.rs` | `WalkBuilder` + `OverrideBuilder`, parallel/sorted traversal, hidden/ignore handling, symlink following. |
| `src/searcher.rs` | Byte-level scanning, mmap fast path, reusable per-worker buffers, outline filtering, binary/UTF-8 checks, context, caps, stats. |
| `src/output.rs` | Human, `--agent`, and `--json` formatters, token budgets, agent truncation, human summary, stderr stats. |
| `src/syntax.rs` | Shared tree-sitter grammar registry, parsing, signature normalization, error-line detection. |
| `src/map.rs` | Parallel ignore-aware structural walker with per-worker parser reuse, `--max-filesize` read cap, symbol extraction, `--max-lines` prioritization, text/JSON map renderers. |
| `src/read.rs` | Batch target/range parser, `memmap2`/buffered reader, lazy `memchr` line scanner with range early exit, human/JSONL output. |
| `src/edit.rs` | Edit JSON parsing, unique/whitespace-fallback validation, conflict reporting, tree-sitter warning check, atomic temp-file writes, guarded-LCS/linear-fallback unified diff. |
| `src/err.rs` | Child-process capture, byte-based `memchr` ANSI stripping, noise/warning filtering, actionable-error anchoring, context grouping/deduplication, exit-code passthrough. |
| `src/setup.rs` | Safe installed-agent detection, marker-wrapped instruction block insertion/replacement with preserved line endings, dry-run planning, confirmation prompt, staged atomic writes. |
| `tests/` | End-to-end binary suites: shared helpers in `common/mod.rs`, plus `search_tests`, `agent_tests`, `map_tests`, `read_tests`, `edit_tests`, `err_tests`, and `setup_tests`. |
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
- **Bounded subcommand memory.** `map` walks in parallel with one reused tree-sitter parser per worker, skips files above `--max-filesize` before reading, and caps in-flight reads at the limit. `edit`'s unified diff falls back from an LCS matrix to linear `-/+` blocks when `old_len * new_len` exceeds 250,000 cells.
- **Output-aware stopping.** `--max-tokens` is enforced by the renderer on complete records and feeds a shared stop flag back to workers, so a token-capped run does not scan the rest of the tree after the budget is exhausted.
- **Two-dimensional filtering.** `--outline` adds an independent, line-anchored definition matcher. The user pattern selects the text to highlight; the outline matcher selects the lines that are eligible.
- **Ignore-aware traversal.** `.gitignore`, `.ignore`, global git excludes, and parent ignore files are respected by default; `--hidden`, `--no-ignore`, and `--follow` opt out independently.
- **Zero configuration.** Behavior is entirely determined by flags and the files on disk.

The crate is also a library: `ripseek::run(Cli)` executes a parsed invocation, `ripseek::execute(Cli)` returns the process exit code (preserving wrapped-command status for `err`), and the modules are public for integration or reuse.

---

## Performance and scaling

Benchmark results are generated from the shared `site/src/data/benchmarks.json` summary and published in [BENCHMARKS.md](BENCHMARKS.md) and on the [benchmarks page](site/src/pages/benchmarks/index.astro). The current mixed-corpus run (`mixed-heavy-v1`: 1,931 files / 66.7 MB — 601 source files with 1,374,113 lines, 204 configs, 1,101 ignored dependency files, 4 × 5 MB generated/minified files, 20 binary blobs, max depth 25) was measured locally on Windows 11 (8 logical cores); macOS and Linux remain pending the first run of the cross-platform GitHub Actions matrix.

| Measurement (Windows) | ripseek | OS baseline |
| --- | ---: | ---: |
| Warm startup (`--version`, 10-run median) | 9.28 ms · 4.8 MB | pwsh 418.75 ms (45.1× slower); Windows PowerShell 5.1 1,440.64 ms (155.2× slower) |
| Full literal count (`-c -F`) | 133.07 ms · 23.6 MB | findstr 2,553.41 ms (19.2× slower); pwsh `Select-String` 58,789.44 ms (441.8× slower) |
| Extension-filtered literal count (`-c -e rs -F`) | 46.07 ms · 7.4 MB | — |
| Complex regex count (`-c`) | 170.20 ms · 17.4 MB | pwsh regex 1,532.93 ms (9.0× slower) |
| Agent search (`-a -F`, capped at 100) | 32.43 ms · 6.4 MB | Early exit; not directly comparable to a full count |
| Count without ignore rules (`-c -F --no-ignore`) | 140.99 ms · 19.4 MB | Same file set as the OS baselines |
| Structure map (`map --max-lines 300`) | 2,020.94 ms · 70.5 MB | findstr definition regex 1,809.02 ms (1.1× faster approximation, no AST); pwsh definition regex 18,908.79 ms (9.4× slower); pwsh traversal-only walk 1,511.06 ms |
| Batch read (`read <12 targets>`) | 10.23 ms · 5.1 MB | pwsh `Get-Content` 569.10 ms (55.6× slower); JSONL read 12.34 ms · 5.1 MB |

The OS built-in baselines are not ignore-aware and scan `node_modules/`, `target/`, and `dist/`; the `--no-ignore` row shows the like-for-like file set. The previous 100,000-file Windows/macOS numbers are kept as clearly labeled historical data in [BENCHMARKS.md](BENCHMARKS.md) and are not comparable with the mixed-corpus tables. The implementation gets its throughput from:

- Parallel traversal across logical CPUs using the `ignore` crate, with `-j` to cap concurrency.
- `memchr` / `memmem` SIMD-backed substring search for fixed strings.
- `regex::bytes` for pattern searches without per-line UTF-8 validation in count/list modes.
- Automatic `memmap2` scanning for files above 64 KiB, avoiding `BufReader` copies.
- Reusable per-worker line buffers, so count/list scans allocate no `String` per line.
- Streaming reads for small files and early exits for `-l`, `--files-without-match`, and `--max-count`.
- A bounded per-file queue with a dedicated output consumer, replacing unbounded result accumulation.
- Parallel `map` traversal with a reused tree-sitter parser per worker and `--max-filesize` (default `2M`) to keep oversized generated files out of memory.
- A speed-focused release profile (`opt-level = 3`, fat LTO, one codegen unit, stripped) that compiles the tree-sitter grammar crates for size (`opt-level = "z"`).
- `--max-filesize` and `-t` to skip generated, vendored, or binary blobs.

### Benchmark harness

The repository ships two benchmark layers:

**End-to-end cross-platform benchmark** — `benches/benchmark.py` generates a deterministic mixed corpus and measures warm startup, search, `map`, `read`, and peak memory against OS built-ins. `run` writes per-OS JSON and Markdown to `bench-results/`; `merge` combines the per-OS files into the canonical `site/src/data/benchmarks.json` summary and regenerates `BENCHMARKS.md`:

```powershell
# Build the release binary first
cargo build --release

# Full run (use python3 on macOS/Linux; --quick for a smoke run)
python benches/benchmark.py run --binary target/release/ripseek

# Merge per-OS results into BENCHMARKS.md + site/src/data/benchmarks.json
python benches/benchmark.py merge --input-dir bench-results
```

`.github/workflows/benchmark.yml` is manual-only (`workflow_dispatch`). It builds and runs the same harness one OS at a time (`max-parallel: 1`, each on its own fresh `windows-latest`, `macos-latest`, or `ubuntu-latest` VM) to reduce cross-job noise. Each OS job uploads `bench-results/<os>.json` and `.md`; a merge job downloads all artifacts, renders `BENCHMARKS.md` and `site/src/data/benchmarks.json`, uploads the report artifact, and auto-commits the updated report and site JSON back to the branch so the site deploy picks them up. The commit uses `GITHUB_TOKEN`, so it does not trigger other workflows; `release.yml` and `security.yml` also ignore site-only and benchmark-data-only pushes. Until a platform has run, its environment is kept in the shared JSON as explicitly pending.

**Criterion micro-benchmarks** remain wired into Cargo:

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

`benches/search_bench.rs` generates a synthetic repository with ignored noise, benchmarks a raw parallel walk, and, when `target/release/ripseek` exists, compares it with a `ripseek -c` CLI invocation. Criterion writes HTML and estimates under `target/criterion/`.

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

- **72 unit tests** cover size/thread parsing, language presets, subcommand parsing, smart-case, literal matching (ASCII, Unicode, invalid UTF-8), match offsets, the outline definition pattern, byte regex matching, extension/type filters, per-file caps, files-without-match, binary/UTF-8 scan behavior, token estimates, agent truncation, byte formatting, tree-sitter parsing/error detection, symbol extraction across Rust/Java/Python/TypeScript/JavaScript, map hard-skip/prioritization, read range parsing/clamping/raw line scanning/CRLF lossy decoding, edit validation/conflict/whitespace fallback/diff/large-diff fallback/syntax warnings, error filtering/grouping/CRLF/disjoint groups/empty-command rejection/byte-based ANSI stripping, and setup block creation/append/marker replacement/CRLF preservation/malformed-marker refusal/agent-directory detection.
- **66 integration tests** exercise the compiled binary against temporary directories: fixed strings, context grouping, JSONL schemas, binary and non-UTF-8 files, CRLF handling, globs, size limits, max-result early exit, parallel output contiguity, sorted determinism, hidden/ignored overrides, file lists, counts, language presets, `--max-count`, `--files-without-match`, `--stats`, `-j`, `--follow`, the large-file mmap path, `--max-tokens` (including parallel worker shutdown), match-centered agent truncation, patternless/patterned `--outline`, plus `map` extraction/skips/JSON/limits/size caps/parallel determinism/empty-single-missing paths/case-insensitive hard skips, `read` batching/clamping/missing files/JSON/empty-single-line/CRLF/invalid UTF-8/malformed targets/JSON escaping, `edit` atomic success/conflict abort/whitespace fallback/stdin/syntax warnings/sequential path spellings/ambiguous whitespace/missing files/empty-noop/preexisting syntax errors/invalid schema/non-UTF-8 abort, `err` filtering/deduplication/warnings/exit-code preservation/spawn failure/noise-only output/quiet failures/merged-split groups/stdout+stderr/ANSI-TS-file-line anchors, and `setup` global agent detection/idempotency/CRLF marker replacement/project create-update/default-global/dry-run/confirmation prompt/malformed-marker refusal/no-agent no-op.

GitHub Actions runs the test suite on `windows-latest`, `macos-latest`, and `ubuntu-latest` and creates a GitHub Release with platform binaries when a `v*` tag is pushed (`.github/workflows/release.yml`). The cross-platform benchmark matrix runs manually on `windows-latest`, `macos-latest`, and `ubuntu-latest` one OS at a time (`.github/workflows/benchmark.yml`), then auto-commits the merged report and site data. `.github/workflows/security.yml` runs weekly `cargo audit`, strict Clippy, and a static scan for unexpected build scripts, network APIs, secret patterns, unsafe sprawl, and Trojan Source characters. Site-only and benchmark-data-only pushes are ignored by `release.yml` and `security.yml` so updating docs or benchmark output does not re-run Rust builds or scans.

---

## Building on Windows

`ripseek` targets Rust 2021 and builds on Windows, macOS, and Linux. On macOS and Linux the tree-sitter grammar crates compile small C sources, so `xcode-select --install` (macOS) or `gcc`/`clang` (Linux) must be available. On Windows, the MSVC toolchain needs a linker:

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
ripseek/
├── README.md
├── BENCHMARKS.md              # generated benchmark report (mixed corpus + historical legacy)
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── netlify.toml               # Netlify build config for the Astro docs site
├── .github/
│   └── workflows/
│       ├── release.yml        # Windows + macOS + Linux tests, artifacts, tagged release
│       ├── benchmark.yml      # manual 3-OS benchmark matrix + auto-commit merge job
│       └── security.yml       # cargo audit, clippy, static security scan
├── src/
│   ├── main.rs                # thin CLI entrypoint
│   ├── lib.rs                 # public API, search orchestration, subcommand dispatch
│   ├── cli.rs                 # Clap flags, subcommands, sizes, threads, language presets
│   ├── matcher.rs             # bytes regex / literal / smart-case engine
│   ├── walker.rs              # ignore-aware traversal, threads, symlinks
│   ├── searcher.rs            # mmap/byte scanning, buffers, context, caps
│   ├── output.rs              # human / agent / JSONL renderers and stats
│   ├── syntax.rs              # tree-sitter grammar registry and error checks
│   ├── map.rs                 # parallel structural code map (symbols, size cap, limits, JSON)
│   ├── read.rs                # batch file/range line reader
│   ├── edit.rs                # validated atomic search/replace with guarded diff
│   ├── err.rs                 # filtered, grouped command error output
│   └── setup.rs               # safe AI agent instruction-file setup
├── benches/
│   ├── benchmark.py           # cross-platform benchmark harness (run + merge)
│   ├── legacy-benchmarks.json # historical 100k-file results data source
│   ├── search.rs              # literal/regex, count/content, mmap/buffered
│   └── search_bench.rs        # synthetic repo walk and CLI comparison
├── tests/
│   ├── common/
│   │   └── mod.rs             # shared TestDir and CLI test helpers
│   ├── search_tests.rs        # core search, filters, traversal, binary handling
│   ├── agent_tests.rs         # agent mode, context, JSON, caps, outline, counts
│   ├── map_tests.rs           # ripseek map
│   ├── read_tests.rs          # ripseek read
│   ├── edit_tests.rs          # ripseek edit
│   ├── err_tests.rs           # ripseek err
│   └── setup_tests.rs         # ripseek setup
└── site/                      # Astro + Starlight docs site (shared benchmark JSON + pages)
```

---

## Roadmap

- Publish macOS and Linux mixed-corpus benchmark rows once the cross-platform workflow runs in CI.
- Optional per-file memory cap for pathological single files.
- Additional encodings (UTF-16) behind an opt-in flag.
- Symlink cycle diagnostics and traversal-boundary controls.
- Release checksums on GitHub Releases.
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
- **Search never edits.** Flat search and the `map`/`read`/`err` subcommands are read-only; `edit` is the only command that writes files, and it validates the entire patch before atomically replacing any target.
- **Tree-sitter maps cover five language families.** `map` parses Rust, Java, Python, TypeScript/TSX, and JavaScript/JSX; other supported text/config files report only path and line count. Signature extraction is structural but intentionally outline-level, not a full symbol index.
- **Edit matching is literal and uniqueness-enforced.** The exact search text must occur once; a whitespace-normalized fallback is attempted only when the exact search is absent. `edit` does not apply fuzzy or semantic refactors. Syntax warnings from tree-sitter do not block writes.
- **`err` filters output heuristically.** It recognizes common compiler/runtime error anchors and strips common build/download/progress noise; unusual command output without recognized anchors falls back to cleaned filtered output. Use `--warnings` to keep warning blocks.
- **`--sort` is single-threaded** by design, even when `-j` is given. Use it when determinism matters more than throughput.
- **Stats use stderr.** `--stats` never contaminates stdout or JSONL.
- **Mmap assumes stable files.** Truncating or rewriting a file during a memory-mapped scan has the same undefined-read caveat as other mmap-based search tools.

---

**Repository:** [github.com/vinit-s-shinde/ripseek](https://github.com/vinit-s-shinde/ripseek)

## License

Licensed under the [Apache License, Version 2.0](LICENSE). See [LICENSE](LICENSE) for the full text.

Copyright © 2026 the ripseek contributors.

Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
