---
title: Troubleshooting & FAQ
description: Fix fastfind install, build, search, map, read, edit, err, and benchmark issues with symptom-driven answers.
---

Most `fastfind` surprises come from one of four things: an ignored or hidden file that was skipped on purpose, an agent-mode default cap, a shell quoting/path quirk, or an exit-code convention that differs from `grep`. Use this page to diagnose by symptom.

## Installation and build issues

### `linker 'link.exe' not found` on Windows

The MSVC Rust target needs a working linker. Install **Visual Studio 2022 Build Tools** with the **Desktop development with C++** workload and reopen the terminal. Alternatively, point Cargo at the `rust-lld` linker with a Windows SDK/xwin sysroot for the current session; see [Installation & Platform Setup](/docs/installation/#windows) and the README's [Building on Windows](https://github.com/vinit-s-shinde/fastfind#building-on-windows) section.

`cargo check` and `cargo clippy` can also need linking for build-script dependencies, so apply the same environment to every Cargo command.

### C compiler errors while building tree-sitter grammars

The tree-sitter grammar crates compile small C sources.

- **macOS:** run `xcode-select --install`.
- **Linux (Debian/Ubuntu):** install `build-essential`.
- **Linux (Fedora/RHEL):** install the Development Tools group and `gcc`/`clang`.
- **Windows:** install the MSVC C++ build tools as above, or use a compatible LLVM-MinGW/Mingw toolchain.

### `fastfind` is not recognized / command not found

- Confirm the binary exists: `fastfind --version`.
- Cargo installs into `~/.cargo/bin` (macOS/Linux) or `%USERPROFILE%\.cargo\bin` (Windows). Add that directory to `PATH` and reopen the terminal.
- If you installed with `cargo install --path .`, run the command from a shell where Cargo's bin directory is on `PATH`, or invoke `./target/release/fastfind` directly.
- On Windows, use `fastfind.exe` if your shell does not resolve extensionless names.

### There is no Linux prebuilt binary on the v1.0.0 release

The v1.0.0 release assets target Windows and macOS. Build from source on Linux with Cargo and a C compiler; see [Installation & Platform Setup](/docs/installation/#linux).

## Search issues

### The command prints nothing but exits `0`

That is intentional. Unlike `grep`, a completed search exits `0` even when there are zero matches. Inspect stdout or JSONL records instead of checking for exit code `1`.

If you expected matches, check:

1. **Ignore rules:** `.gitignore`, `.ignore`, global git excludes, and parent ignore files are respected, and hidden files are skipped by default. Try `fastfind -a --hidden --no-ignore "needle" .` in a scoped directory.
2. **Smart-case:** a pattern containing an uppercase letter becomes case-sensitive. Use `-i` to force case-insensitive matching.
3. **Regex vs literal:** `-F` treats the pattern as literal text. Without `-F`, characters such as `.`, `(`, `+`, and `?` are regex syntax.
4. **Filters:** `-e`, `-t`, `-g`, and `--max-filesize` must all pass. Language presets are extension-based.
5. **Symlinks:** symlinks are not followed unless you pass `--follow`.
6. **Early exits and caps:** `-l`, `--files-without-match`, `--max-count`, `--max-results`, and `--max-tokens` can stop scanning or hide additional matches. Agent mode caps results at 100 unless you pass `-m`.
7. **Binary/UTF-8 content:** content mode skips files with NUL bytes or invalid UTF-8; count and list modes scan bytes directly. See the exact mode rules in [CLI Reference](/docs/cli-reference/).

### `fastfind` says a subcommand cannot be used with search flags

`map`, `read`, `edit`, and `err` are subcommands and cannot be combined with flat search flags. To search for the literal word `map` (or another subcommand name), use `--`:

```bash
fastfind -a -- "map" .
```

### Invalid regex, glob, type, size, or thread count

These fail fast with exit code `2`:

- Quote patterns for your shell (`"fn\s+main"` in PowerShell, `'fn\s+main'` in bash/zsh) or use `-F` for literal identifiers.
- Use a valid built-in type name (`-t rust`, `-t ts`, etc.); an unknown name exits `2` and lists the valid names.
- Sizes are unsigned integers with an optional case-insensitive suffix: `B`, `K`/`KB`/`KiB`, `M`/`MB`/`MiB`, `G`/`GB`/`GiB`. Decimals are not accepted.
- `-j` must be a positive integer; `--sort` always runs single-threaded.

### Why were files in `node_modules/`, `target/`, or `dist/` skipped?

`search` respects ignore files by default. Use `--no-ignore` and/or `--hidden` when you need those files, and scope the search root so you do not scan an entire dependency tree accidentally. `map` intentionally hard-skips `.git`, `target`, `node_modules`, `build`, and `.gradle` below the root even with custom ignore rules.

### Results are in a different order on each run

Parallel searches emit results as workers finish; order is nondeterministic. Use `--sort` for deterministic path/line order. Sorting collects results and runs single-threaded, trading throughput for reproducibility.

### Lines are shortened with `...` in the output

Agent mode (`-a`) trims surrounding whitespace and shortens any display line longer than 200 characters to a window centered on the first match. JSON output always contains the full source line. Drop `-a` to see full lines.

### Counts do not match the number of occurrences I can see

`-c` counts matching **lines**, not every occurrence on a line. `-l` and `--files-without-match` stop reading a file at the first match, so their counters in `--stats` reflect observed work rather than a complete scan. `--max-count` is a per-file cap; `--max-results` is global.

### `--max-tokens` stopped output early or removed the timing footer

That is expected. The budget is an estimate of roughly four characters per token including the trailing newline. Records are emitted whole or not at all, and once the budget is reached workers receive a stop signal. The human footer is suppressed whenever `--max-tokens` is set. Under `--sort`, results were already collected, so the budget truncates output but cannot stop scanning early.

### `--stats` output is missing from stdout

`--stats` writes its five counter lines to **stderr** so stdout and JSONL stay clean. Redirect stderr separately when you want to capture or display it:

```bash
fastfind --json --stats -F "needle" . > matches.jsonl 2> stats.txt
```

## `map` issues

### A file is missing from the map

`map` only reports files it recognizes:

- **Parsed code:** `.rs`, `.java`, `.py`, `.pyi`, `.ts`, `.mts`, `.cts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`.
- **Text/config (path + line count only):** `.toml`, `.json`, `.md`, `.astro`.
- **Omitted:** every other extension, binary files (NUL bytes), invalid UTF-8 files, and files larger than `--max-filesize` (default `2M`).

Hidden entries and ignored paths follow `ignore` defaults, and `.git`, `target`, `node_modules`, `build`, and `.gradle` directories below the walk root are always skipped.

### A file appears with `supported: false`

It is a recognized text/config file (`.toml`, `.json`, `.md`, `.astro`). `map` reports its `line_count` and an empty `symbols` array, but does not parse it with tree-sitter. `supported: true` files with no declarations also have an empty `symbols` array.

### The map has fewer symbols than expected

Check `--max-lines` (default `300`) and `--max-filesize` (default `2M`). In text mode, `--max-lines` counts rendered lines including file headers; in JSON mode it counts file objects. `map` extracts outline-level imports, types, and signatures; it is not a full symbol or reference index. Function/method bodies are intentionally stripped.

### `findstr` or PowerShell shows definition lines faster than `map`

Those comparisons use a line regex approximation without AST parsing, body stripping, or signature extraction. See [Comparison & When to Use fastfind](/docs/comparison/) for what each tool is actually doing.

## `read` issues

### Warnings appear but the exit code is `0`

Out-of-range and empty-file conditions are warnings, not errors, so valid content still exits `0`:

```text
warning: <path>: file is empty; no lines to print
warning: <path>: start line N is beyond end of file (M lines)
warning: <path>: end line N exceeds file length (M lines); clamped to M
```

A start past EOF prints no lines for that target.

### `read` exits `2` but printed some earlier files

`read` processes targets in argument order. Missing files, directories, unreadable files, and malformed targets are reported on stderr and make the command exit `2`, but valid targets still print. This lets a wrapper show the partial result while surfacing which target failed.

### A Windows path with a range is parsed incorrectly

Ranges are detected only from the **last** `:` and only when the suffix is non-empty digits/dashes (`:LINE` or `:START-END`). A drive path by itself (`C:\work\file.rs`) stays a path. Quote the whole target when it includes a range:

```powershell
fastfind read "C:\work\app\main.rs:2-4"
```

Ranges are 1-indexed and inclusive; `START` must be `>= 1`, `END >= 1`, and `START <= END`.

### Text has weird characters or CRLF line endings

Selected lines are decoded as lossy UTF-8. A trailing `\r` is removed from newline-terminated lines (CRLF); a final line without a newline follows `str::lines` behavior. Human output includes `== target ==` headers and `LINE | TEXT` rows; `--json` omits headers.

## `edit` issues

### `edit aborted (N problem(s)); no files were modified:`

This is the all-or-nothing safety guarantee. No target was written and every problem is listed. Common causes:

- **Conflict: search matched multiple times.** `search` must resolve to exactly one occurrence after earlier edits in the batch are applied. Overlapping occurrences count separately.
- **`search not found (0 matches)`.** The exact literal text was absent and the whitespace-normalized fallback also found no match.
- **Whitespace-normalized fallback matched multiple times.** The fallback turns whitespace runs into `\s+` and can span line breaks; make the search text more specific.
- **Missing or unreadable file.** Paths are canonicalized and grouped; fix the file path and rerun.

### `invalid edit JSON` or schema errors

The payload must be a JSON array of objects with string fields `file`, non-empty `search`, and `replace` (`replace` may be empty to delete text). Unknown extra fields are ignored. An empty array is a success no-op. Malformed JSON, a non-array root, non-object items, missing/non-string fields, and empty `search` exit `2` before any write. Provide exactly one of `--patch-file <PATH>` or `--stdin`.

### `warning: <file>: edit introduced syntax error(s) at line(s) ...`

The edit was written, but a tree-sitter syntax check found a newly introduced `ERROR` node in a supported file. Existing syntax errors are ignored, and warnings do not block the write. Review the diff and warnings; fix the edit before running tests.

### No diff is shown for a file

Unchanged files are skipped. If a replacement produces identical content, no temp file is created and no diff is printed.

### Are partial writes possible?

Changed files are staged to unique same-directory temp files (`.name.fastfind-<pid>-<nonce>.tmp`), written, flushed, synced, given the original permissions, and then renamed into place. The whole batch is validated in memory before any staging begins; validation/conflict failures never reach the write phase. On commit failure, staged temp files are cleaned up and the command exits `2`.

## `err` issues

### `failed to run 'npm': ...` on Windows

Windows batch shims such as `npm`, `npx`, and `yarn` must include their `.cmd` extension when spawned directly:

```powershell
fastfind err -- npm.cmd run build
```

Also ensure the command is placed after `--`. Running `fastfind err` with no command exits `2` with `err requires a command after --`.

### The wrapped command failed, but `err` printed nothing

`err` filters progress/build noise and prints output only if something remains. A quiet command or one that emitted only noise produces no stdout, while the child's exit code is still returned. Add `--warnings` if warning blocks were filtered out. Interactive commands that wait on stdin will not work because the child's stdin is set to null.

### Some expected errors are missing, or odd output is missing

`err` groups recognized anchors (`error[E...]`, `error:`/`ERROR`, `TS####`, `Exception`, and `file:line[:col]`) with two lines of context and deduplicates them. If no anchors are recognized, it falls back to the cleaned, deduplicated filtered output. For unusual tool formats, run the original command directly if you need every line.

### The exit code does not match the wrapped command

`err` returns the wrapped command's exit code as reported by the OS. On Unix, signal termination maps to `128 + signal`. Spawn failures, wait failures, and an empty command exit `2`.

## `edit`, `read`, and safety FAQ

### Does any command edit files implicitly?

No. Flat search, `map`, `read`, and `err` are read-only from `fastfind`'s side. `edit` is the only command that writes files, and only after validating the entire batch. (`err` runs the command you explicitly pass after `--`; that child command may write build outputs.)

### Does `fastfind` make network calls or read config files?

No. There are no network calls, no config files, no daemons, and no background caches. Behavior is determined by CLI flags and the files on disk. See [Security & Trust Model](/docs/security/).

### How do I get machine-readable output?

Use `--json` for search, `map`, and `read`. Each stdout line is a standalone JSON object (JSONL). `edit` emits unified diff text and takes JSON input; `err` emits filtered text. Field-by-field schemas and exit codes are in [JSON Output & Tooling Schemas](/docs/json-schemas/).

### Why is exit code `2` used instead of `1`?

`1` is reserved for non-error "did not find" conventions in tools like `grep`, but `fastfind` treats a completed search with zero matches as success (`0`). CLI validation, regex/glob errors, missing `map` paths, and target/runtime failures use `2`. Wrapper `err` returns the child's exit code.

## Benchmark and CI FAQ

### Why do the benchmarks only show Windows numbers?

The current mixed-corpus run was measured locally on Windows. The repository includes a manual cross-platform benchmark workflow that runs one OS at a time on `windows-latest`, `macos-latest`, and `ubuntu-latest` and auto-commits the merged report and site data; macOS and Linux stay explicitly marked as pending until that workflow runs. See [Benchmarks](/benchmarks/) and [Project Status & Roadmap](/docs/status/).

### Why are there two sets of benchmark numbers?

The mixed-corpus (`mixed-heavy-v1`) tables use the current 1,931-file / 66.7 MB corpus (sources, configs, ignored dependency trees, 5 MB generated/minified files, deep nesting, and binary blobs). The older 100,000-file Windows/macOS results are kept only as clearly labeled historical data and are not comparable with the current corpus.

### How do I reproduce the benchmarks?

Build a release binary, run `python benches/benchmark.py run --binary target/release/fastfind` (use `python3` where needed), then `python benches/benchmark.py merge --input-dir bench-results`. You can also manually dispatch `.github/workflows/benchmark.yml`, which runs the same harness on all three operating systems and auto-commits the merged outputs. See [Contributing & Development](/docs/contributing/) for the full workflow.

### Why do OS built-ins look slower on the search table?

`findstr` and PowerShell `Select-String` are not ignore-aware, so their timings scan `node_modules/`, `target/`, and `dist/` too. The `--no-ignore` row in the benchmark tables shows `fastfind` on the same file set for a like-for-like comparison.

Still stuck? Check the [CLI Reference](/docs/cli-reference/) for exact flag behavior and schemas, or open an issue with the command, platform, and full stdout/stderr at [github.com/vinit-s-shinde/fastfind](https://github.com/vinit-s-shinde/fastfind).
