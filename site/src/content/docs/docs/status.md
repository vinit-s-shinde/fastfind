---
title: Project Status & Roadmap
description: Current fastfind v1.0.0 status — verified features, test and security posture, measured Windows benchmarks, pending macOS/Linux CI rows, known limitations, and roadmap.
---

**Current release:** v1.0.0 (2026-12-16) — the 5-in-1 AI coding toolkit.  
**Status page updated:** 2026-12-17.

`fastfind` is usable today on Windows, macOS, and Linux from a release binary or Cargo build. The core search engine, all four subcommands, the test suite, the security checks, and the documentation site are in place. The main open verification item is cross-platform benchmark measurement: Windows has a full mixed-corpus run, while macOS and Linux rows stay explicitly pending until the benchmark workflow runs.

## Status at a glance

| Area | Status | Details |
| --- | --- | --- |
| Core search | Stable | Parallel ignore-aware traversal, byte regex/literal engines, smart-case, all output modes, filters, caps, JSONL, stats |
| `fastfind map` | Stable | Tree-sitter outlines for Rust, Java, Python, TypeScript/TSX, and JavaScript/JSX; text/config reporting; `--json` |
| `fastfind read` | Stable | Batch files/ranges, mmap + lazy line scanning, warnings/errors, JSONL |
| `fastfind edit` | Stable | JSON batch input, unique-match validation, whitespace fallback, atomic temp-file writes, diff, syntax warnings |
| `fastfind err` | Stable | Command wrapper, ANSI/noise filtering, error grouping, warning toggle, exit-code passthrough |
| Tests | Passing | 125 tests (66 unit + 59 integration); `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` clean |
| Benchmarks | Partial coverage | Mixed-corpus Windows run published; macOS and Linux pending the 3-OS GitHub Actions workflow |
| Documentation | Built & verified | Astro + Starlight docs site build with guides, reference, benchmarks, and release pages |
| Security checks | Configured in CI | Weekly `cargo audit`, strict Clippy, and static scan (no network/build scripts, `unsafe` allowlist, Trojan Source, secrets); local fmt/Clippy/tests pass |
| Release assets | Windows + macOS | Tagged releases attach `fastfind.exe` and `fastfind-macos`; Linux builds from source today |
| Configuration / network | None | Offline, config-free, no telemetry or daemons |

## Benchmark coverage

The canonical benchmark corpus is `mixed-heavy-v1`:

- 1,931 files / 66.7 MB total
- 601 source files totaling 1,374,113 lines
- 204 config files
- 1,101 ignored dependency files
- 4 × 5 MB generated/minified files
- 20 binary blobs
- Maximum directory depth 25

**Measured: Windows 11 (8 logical cores).** Highlights from the published run:

| Measurement | fastfind | OS baseline |
| --- | ---: | ---: |
| Warm startup (`--version`, 10-run median) | 9.28 ms · 4.84 MB | `pwsh` 418.75 ms (45.1× slower); Windows PowerShell 5.1 1,440.64 ms (155.2× slower) |
| Full literal count (`-c -F`) | 133.07 ms · 23.62 MB | `findstr` 2,553.41 ms (19.2× slower); `pwsh` `Select-String` 58,789.44 ms (441.8× slower) |
| Extension-filtered literal count (`-c -e rs -F`) | 46.07 ms | — |
| Complex regex count (`-c`) | 170.20 ms | `pwsh` regex 1,532.93 ms (9.0× slower) |
| Agent search (`-a -F`, capped at 100) | 32.43 ms | Early exit; not directly comparable to a full count |
| Count without ignore rules (`-c -F --no-ignore`) | 140.99 ms | Same file set as the OS baselines |
| Structure map (`map --max-lines 300`) | 2,020.94 ms | `findstr` definition regex 1,809.02 ms (1.1× faster approximation, no AST); `pwsh` definition regex 18,908.79 ms (9.4× slower); `pwsh` traversal-only walk 1,511.06 ms |
| Batch read (12 targets) | 10.23 ms | `pwsh` `Get-Content` 569.10 ms (55.6× slower); JSONL read 12.34 ms |

**Pending: macOS and Linux.** `.github/workflows/benchmark.yml` is manual-only and runs the same harness one OS at a time on fresh `windows-latest`, `macos-latest`, and `ubuntu-latest` runners. Its merge job renders and auto-commits `BENCHMARKS.md` and `site/src/data/benchmarks.json`, so pending rows become measured after a workflow run. Until then, their environments remain explicitly pending in `site/src/data/benchmarks.json` and no macOS/Linux numbers are claimed.

**Historical data is labeled.** The legacy 100,000-file Windows/macOS results live in `benches/legacy-benchmarks.json` and the historical section of `BENCHMARKS.md`. They used a different corpus and are not comparable with `mixed-heavy-v1`.

See [Benchmarks](/benchmarks/) for the full tables and methodology, and [BENCHMARKS.md](https://github.com/vinit-s-shinde/fastfind/blob/main/BENCHMARKS.md) for the generated report.

## Implemented features

- **Search:** regex and fixed-string matching, smart-case, `-e` extension and repeatable `-t` language presets, globs, hidden/ignore/symlink overrides, `--follow`, `--max-filesize`, `--max-count`, `--max-results`, `--sort`, `--outline`, `--agent`, `--max-tokens`, `--json`, `--stats`, context lines, file-name search, files-with-matches, files-without-match, and per-file counts.
- **Map:** parallel tree-sitter symbol extraction with bodies stripped, import/class/interface/struct/enum/trait/impl/function/method kinds, text/config reporting (`supported: false`), hard-skipped dependency/build directories, size cap, prioritization, `--max-lines`, and JSONL.
- **Read:** batch targets and 1-indexed inclusive ranges, single-line reads, Windows drive-path handling, memory-mapped reads with buffered fallback, lazy line scanning, clamped-range warnings, partial-output error semantics, and JSONL.
- **Edit:** JSON array input via `--stdin` or `--patch-file`, canonical path grouping, exact-match uniqueness, whitespace fallback, aggregated conflict reporting, all-or-nothing validation, tree-sitter syntax warnings, same-directory temp-file staging with flush/sync/permissions, rename commit, and unified diff with bounded LCS fallback.
- **Err:** explicit command after `--`, child stdin null, concurrent stdout/stderr capture, byte-level ANSI stripping, progress/noise filtering, warning-block removal (overridable with `--warnings`), actionable error anchors with two context lines, deduplication, fallback cleaned output, and exit-code passthrough.
- **Documentation & tooling:** shared benchmark JSON with typed site wrapper, generated `BENCHMARKS.md`, release data/pages, documentation site, cross-platform benchmark harness (`run`/`merge`), Criterion benches, and three GitHub Actions workflows.

## Roadmap

The items below come from the project roadmap. They are directions, not guaranteed delivery dates.

| Item | Status | Notes |
| --- | --- | --- |
| Publish macOS and Linux mixed-corpus rows | Ready for CI | Workflow matrix, merge job, and auto-commit are in place; results must come from real runs |
| Prebuilt Linux binaries and checksums | Planned | v1.0.0 tags attach Windows/macOS assets; Linux currently builds from source |
| Optional per-file memory cap | Exploring | Protects against pathological single files after the global size filter |
| Additional encodings (UTF-16) behind opt-in flag | Exploring | Default remains UTF-8/byte-oriented for speed and safety |
| Symlink cycle diagnostics and traversal-boundary controls | Exploring | `--follow` exists; current behavior relies on walker loop detection |
| crates.io publication with stable library API | Planned | The crate exposes `execute`/`run` and public modules; API needs stabilization before publishing |

## Known limitations

- **UTF-8 text for content output:** content searches skip files with NUL bytes or invalid UTF-8; count/list modes scan raw bytes and binary detection can stop early when a scan exits at the first hit.
- **Line-oriented matching:** patterns cannot span lines, and `-c` counts matching lines, not per-line occurrences.
- **Extension-based presets:** `-t` filters by extension only; it does not inspect content or shebangs.
- **Map is an outline, not a semantic index:** it covers six tree-sitter grammar variants across five language families, strips function bodies, does not follow symlinks, and reports other recognized text/config files only with a line count.
- **Edit is literal and uniqueness-enforced:** no regex, fuzzy, or semantic refactoring; tree-sitter syntax warnings are advisory and do not block writes; each rename is atomic but the batch is not a crash-transaction across files.
- **Err is heuristic:** it targets common compiler/runtime/test output formats; `stdin` is null so interactive commands will not work.
- **Sorting trades concurrency for determinism:** `--sort` is single-threaded, and token budgets cannot stop scanning early under `--sort`.
- **Token budgets are estimates:** roughly four characters per token, counted on complete records; records are never split.
- **Mmap assumptions:** memory-mapped scans assume files are not concurrently truncated or rewritten.
- **Status page & docs scope:** documentation describes v1.0.0 behavior on Windows/macOS/Linux shells; macOS/Linux benchmark numbers are not yet published.

See [Troubleshooting & FAQ](/docs/troubleshooting/), [Design Decisions](/docs/design-decisions/), and the README limitations section for details.

## How to help

- **Run the benchmark workflow:** maintainers can manually dispatch `.github/workflows/benchmark.yml`; its merge job auto-commits the merged `BENCHMARKS.md` and `site/src/data/benchmarks.json` so pending rows become measured.
- **Report issues with context:** include `fastfind --version`, OS/shell, exact command, stdout/stderr, and exit code. See [Troubleshooting & FAQ](/docs/troubleshooting/) first.
- **Contribute code, tests, or docs:** see [Contributing & Development](/docs/contributing/) for local checks, test layout, site build steps, and the PR checklist.
- **Review security-sensitive changes:** see [Security & Trust Model](/docs/security/) for the offline design, `edit` write lifecycle, `err` child-process contract, and CI checks.
- **Check release history:** [Releases & Changelog](/docs/releases/), [/releases/](/releases/), and the individual release pages for v1.0.0 and v0.1.0.
