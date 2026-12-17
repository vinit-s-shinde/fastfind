---
title: Security & Trust Model
description: Why fastfind is safe to put in agent loops and CI — offline by design, no configuration or telemetry, read-only defaults, validated atomic edits, bounded resource use, and supply-chain checks.
---

`fastfind` is a local, single-binary CLI with no network code, no configuration files, and no background services. Its security model is deliberately small: behavior comes from CLI flags and the files on disk, output contracts are predictable, and only one command can write repository files — after validating the whole batch.

## Posture at a glance

| Area | Guarantee | How it is enforced |
| --- | --- | --- |
| Network | No network calls | No HTTP/network crates; static scan rejects network APIs in `src/` and banned crates in `Cargo.toml` |
| Configuration | No config files, env-driven modes, or profiles | Behavior is determined by flags and files on disk |
| Telemetry & caches | None | Nothing is written outside an explicit `edit`, and no cache or daemon exists |
| Read-only commands | `search`, `map`, and `read` never modify target files | Files are opened for reading only; content search and `map` skip binary/invalid files where required |
| Implicit writes | Only `fastfind edit` writes target files | Batches are validated entirely in memory before any staging or rename |
| Child processes | Only `fastfind err` spawns a process | `Command::new` appears only in `src/err.rs` and runs the explicit command after `--` |
| Build scripts | No `build.rs` | Enforced by the repository security scan |
| `unsafe` code | Minimal, reviewed allowlist | Only memory-map calls in `searcher.rs`/`read.rs` and the generated outline regex literal in `matcher.rs` |
| Diagnostics | stdout is data; diagnostics go to stderr | Errors, warnings, `--stats`, and `edit` syntax warnings never mix into stdout |

## Offline, config-free, and deterministic

- **No config files or hidden state.** There is no `.fastfindrc`, environment variable mode switch, project config, or persisted index. Two runs with the same flags and files behave the same way (parallel output order aside, which `--sort` makes deterministic).
- **No telemetry or update checks.** The binary never phones home.
- **Minimal direct dependencies.** `Cargo.toml` uses `clap`, `ignore`, `memchr`, `memmap2`, `regex`, `serde_json`, `tree-sitter`, and the tree-sitter grammar crates for Rust, Java, Python, TypeScript/TSX, and JavaScript. There is no async runtime, HTTP client, TLS stack, or web framework.

This makes `fastfind` easy to audit and safe to drop into containers, air-gapped CI runners, and agent sandboxes where outbound network access is unavailable.

## Read-only by default

- **Search** (`fastfind [OPTIONS] [PATTERN] [PATH]`) only opens candidate files for reading and writes output to stdout/stderr.
- **`map`** walks the tree, reads files within `--max-filesize`, parses supported sources with tree-sitter, and writes an outline. It never edits files or writes parser caches.
- **`read`** memory-maps or buffers requested files and prints selected lines. It does not create temp files.
- **`err`** is the only subcommand that launches another process. It does not modify repository files itself, but the child command can write build outputs or anything else your user account can write. Treat commands passed to `err` as normal command execution: review them before granting an agent permission to run them.
- **`edit`** is the only `fastfind` command that writes target files, and only after every edit in the batch validates.

## `err` child-process contract

`fastfind err -- <COMMAND>...` is a transparent wrapper around an explicit command:

- The program and its arguments are passed separately to the OS; `fastfind` does not build a shell command string. On Windows, pass batch shims with their extension (`npm.cmd`, `npx.cmd`) after `--`.
- The child's `stdin` is set to **null**, so interactive prompts fail fast instead of hanging an agent or CI job. Commands that need terminal input are not suitable for `err`.
- `stdout` and `stderr` are captured concurrently, merged in arrival order, decoded lossily as UTF-8, filtered, and printed to `fastfind`'s stdout.
- The wrapped command's exit code is returned as-is by the OS (on Unix, a signal termination maps to `128 + signal`). An empty command or spawn failure exits `2`.
- The child inherits your environment, working directory, and privileges. `err` is **not** a sandbox or privilege boundary.

## `edit` write-safety lifecycle

`edit` is built to fail before touching files:

1. **Parse and group.** The payload must be a JSON array of objects with string fields `file`, `search` (non-empty), and `replace`. Files are canonicalized and grouped in first-seen order; missing or unreadable paths are recorded as errors.
2. **Validate in memory.** Each operation runs in order against an in-memory copy. Exact literal occurrences include overlaps, and `search` must match **exactly once**. If there are zero exact matches, a whitespace-normalized fallback is attempted; it must also match exactly once. Conflicts list the count and matching line numbers.
3. **Abort or continue.** Any schema, path, or conflict problem across the whole batch aborts the run with exit code `2` and the message `edit aborted (N problem(s)); no files were modified:` — no temporary files are created and no target is touched.
4. **Syntax check in memory.** Changed files with supported code extensions are reparsed with tree-sitter. Only **newly introduced** `ERROR` lines produce a `warning: <file>: edit introduced syntax error(s) at line(s) ...` on stderr. These warnings are advisory and do not block the write; pre-existing syntax errors are ignored.
5. **Stage atomically.** Each changed file is written to a unique same-directory hidden temp file (`.name.fastfind-<pid>-<nonce>.tmp`) opened with `create_new` (retried up to 100 times on collision). The write performs `write_all`, `flush`, and `sync_all`, copies the original permissions, and closes before any rename.
6. **Commit and report.** Only after every temp file is staged are they renamed onto their targets. Unchanged files are skipped and produce no diff. A compact unified diff is printed to stdout; staged temps are cleaned up if staging or renaming fails.

Scope and caveats:

- **All-or-nothing validation, per-file atomic replacement.** Validation never writes, and each rename atomically replaces its target. A mid-commit operating-system error could leave files renamed before the failure in place while remaining staged temp files are cleaned up; keep work in version control and review the diff.
- **Literal, uniqueness-enforced edits.** `edit` is not a regex or semantic refactor. The whitespace fallback can span line breaks; make `search` specific when whitespace is ambiguous.
- **Advisory syntax warnings.** Tree-sitter parsing is best-effort and only checks supported extensions for newly introduced error lines. Always run your compiler and tests (`fastfind err -- cargo test`) after applying edits.
- **No directory fsync.** `sync_all` flushes the temporary file, not the parent directory metadata; the design protects against partial-file replacement, not against every power-loss scenario.

See [JSON Output & Tooling Schemas](/docs/json-schemas/) for the exact input and diff formats.

## Resource bounds and failure containment

| Control | Bound |
| --- | --- |
| `--max-filesize` (search and `map`, default `2M` for `map`) | Files above the limit are skipped before reading; `map` rechecks the cap while reading so a growing file is still rejected |
| `-m, --max-results` and `--max-count` | Global and per-file output caps; `-a` defaults the global cap to `100` |
| `--max-tokens` | Complete rendered records only; workers receive a stop signal once the budget is reached (not under `--sort`) |
| `-j, --threads` | Explicit worker count (`>= 1`); parallel scans use a bounded queue of `max(4 × workers, 8)` file batches |
| `read` | Memory-maps non-empty files with a buffered fallback and stops ranged scans at `END`; invalid targets are isolated per target |
| `map` | Reused per-worker parser, size cap, NUL/UTF-8 rejection, and hard skips of `.git`, `target`, `node_modules`, `build`, `.gradle` below the root |
| `edit` diff | LCS matrix capped at 250,000 cells, falling back to linear all-removals-then-all-additions rendering |

These are output and memory-safety bounds, not a full sandbox. `--hidden`, `--no-ignore`, and `--follow` deliberately widen the scan; `--follow` can traverse outside the search root, and memory-mapped scans assume files are not truncated or rewritten concurrently (the same caveat as other mmap-based grep tools). Scope roots and options deliberately, especially when an agent chooses them.

`fastfind` is also not a secret scanner or output sanitizer: it will faithfully display whatever text matches, including secrets or terminal escape sequences from untrusted files. Use safe log viewers for untrusted content and avoid printing sensitive matches into shared logs.

## Supply-chain and CI checks

Two workflows guard the repository:

- **`.github/workflows/security.yml`** runs on code/workflow pushes and pull requests (site-only, README, `BENCHMARKS.md`, `bench-results/`, and `netlify.toml` changes are ignored), version tags, weekly on Monday at 06:00 UTC, and on manual dispatch:
  - **`dependency-audit`** regenerates the lockfile and runs `cargo audit` against the RustSec advisory database.
  - **`static-security-scan`** runs `cargo clippy --all-targets -- -D warnings` and a static Python scan over `src`, `tests`, `benches`, and `.github`.
- **`.github/workflows/release.yml`** runs the test suite and release build on `windows-latest` and `macos-latest` for code/workflow pushes and pull requests (same path ignores) and on manual dispatch, uploads artifacts, and attaches binaries to GitHub Releases on `v*` tags.

`.github/workflows/benchmark.yml` is manual-only, runs one OS at a time on fresh runners, and auto-commits only `BENCHMARKS.md` and `site/src/data/benchmarks.json` using `GITHUB_TOKEN`; that push does not trigger `release.yml` or `security.yml`.

The static scan checks for:

- No root `build.rs` (arbitrary compile-time execution).
- No banned network/async crates in `Cargo.toml`: `reqwest`, `ureq`, `hyper`, `tokio`, `curl`, `socket2`, `winhttp`, `openssl`.
- No Trojan Source bidirectional control characters and no accidental hardcoded secret patterns.
- In `src/`: no network APIs (`std::net`, `TcpStream`, `TcpListener`, `UdpSocket`), no `include_bytes!`, and `Command::new` only in `src/err.rs`.
- `unsafe` usages are limited to the reviewed allowlist (`MmapOptions::new().map` in `searcher.rs` and `read.rs`, plus the `OUTLINE_PATTERN` regex literal in `matcher.rs`); comments are ignored.

## Hardening checklist for agents and CI

1. **Pin and verify.** Install from a tagged release or a reviewed checkout, and record `fastfind --version` in build logs.
2. **Scope scans.** Prefer a project subdirectory over broad roots; avoid combining `--hidden --no-ignore --follow` unless auditing deliberately. Use `--max-filesize` for generated trees.
3. **Bound output.** Use `-a` with `-m` or `--max-tokens`, and `-j` on shared runners.
4. **Treat `edit` as a code review event.** Inspect the printed unified diff and any stderr syntax warnings, then run tests. Keep edit batches small enough to review.
5. **Treat `err` as command execution.** Grant agents only commands they should already be allowed to run; never interpolate untrusted text into the command after `--`.
6. **Parse structured output.** Read JSONL with a real JSON parser and remember that zero matches exits `0`; do not rely on grep-style exit `1`. Expect stats and warnings on stderr.
7. **Re-audit dependency changes.** Any new crate must pass `cargo audit`, Clippy, and the static scan; update this page and the allowlist only with explicit review.

## Reporting vulnerabilities

If you find a security issue, report it privately to the maintainers — for example through GitHub's private vulnerability reporting on [vinit-s-shinde/fastfind](https://github.com/vinit-s-shinde/fastfind) — rather than opening a public issue with exploit details. Include the `fastfind --version` output, platform, minimal reproduction, and potential impact. See [Contributing & Development](/docs/contributing/) for the normal development workflow and [Design Decisions](/docs/design-decisions/) for the rationale behind these constraints.
