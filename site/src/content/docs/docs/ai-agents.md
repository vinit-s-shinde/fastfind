---
title: AI Agent Integration
description: Add ripseek to AGENTS.md, GEMINI.md, or CLAUDE.md so OpenCode, Antigravity, Claude Code, and Codex use it automatically — with copy-paste workflows, JSON schemas, and exit-code handling.
---

AI coding agents burn context and time on shell searches, full-file reads, blind writes, and noisy build logs. `ripseek` gives every agent loop step a compact, predictable primitive:

- `ripseek -a` for search with a hard result cap and optional token budget
- `ripseek map` for a structural outline before reading bodies
- `ripseek read` for batched, line-addressed reads
- `ripseek edit` for validated atomic search-and-replace
- `ripseek err --` for deduplicated compiler, test, and build errors

All five search/edit commands are deterministic, config-free, offline, and read-only except `edit`, which writes only after the entire batch validates.

## Automatic agent setup (`ripseek setup`)

Instead of editing instruction files by hand, run `ripseek setup`:

```bash
# Preview which installed agent configs would be created or updated
ripseek setup --dry-run

# Configure installed global agent directories (~/.claude, ~/.config/opencode, ~/.gemini, ~/.codex)
ripseek setup

# Or write/update ./AGENTS.md in the current project repository
ripseek setup --project
```

`ripseek setup` only touches directories that already exist on disk in `--global` mode (it never creates folders for tools you haven't installed), wraps instructions in `<!-- ripseek:start -->` / `<!-- ripseek:end -->` markers so re-runs update cleanly in place, and writes atomically via temp-file + rename.

## Ready-to-copy instructions snippet

Add the block below to `AGENTS.md` (OpenCode, Codex, and other AGENTS-aware tools), `GEMINI.md` (Antigravity / Gemini CLI), or `CLAUDE.md` (Claude Code). It works as-is for all three; place it in the repository root or in the tool's global instructions file.

````markdown
## Code & File Search (ripseek)

The `ripseek` CLI is installed globally on `PATH`. Use it instead of `findstr`,
`grep`, `Select-String`, `Get-ChildItem -Recurse`, or directory-listing shell
commands for code search, file discovery, structure maps, and batch reads.

### Search

- Regex search (smart-case by default): `ripseek -a "<pattern>" <path>`
- Literal string (fastest): `ripseek -a -F "<text>" <path>`
- Filter by extension or type: `ripseek -a -e rs "<pattern>" .` / `ripseek -a -t rust "<pattern>" .`
- Search file names: `ripseek -a -f "<name>" .`
- List matching files only: `ripseek -a -l "<pattern>" .`
- Count matching lines per file: `ripseek -a -c "<pattern>" .`
- Files without a match: `ripseek -a --files-without-match "<pattern>" .`
- Exact text with context: `ripseek -a -F -C 2 "<text>" .`
- Search hidden/ignored files: `ripseek -a --hidden --no-ignore "<pattern>" .`
- Cap output: add `--max-tokens 4000` (or `-m 50` for a stricter result cap).
- Deterministic order: add `--sort`.
- Stats: add `--stats` (counters go to stderr, stdout stays parseable).
- JSONL for wrappers: add `--json`.

### Subcommands

- Structure map (tree-sitter, no function bodies): `ripseek map <path> --max-lines 120`
- JSON map: `ripseek map <path> --json --max-filesize 2M`
- Batch read files/ranges (1-indexed inclusive): `ripseek read src/main.rs:1-40 Cargo.toml`
- JSON lines: `ripseek read --json src/main.rs:8-20 src/lib.rs:1`
- Atomic edits: `ripseek edit --patch-file edits.json` or pipe JSON via
  `ripseek edit --stdin` with
  `[{"file":"...","search":"...","replace":"..."}]` (search must match uniquely).
- Condense errors: `ripseek err -- cargo check --all-targets`
  (add `--warnings` to keep warnings; the wrapped command's exit code is preserved).
  On Windows, pass `.cmd` shims explicitly: `ripseek err -- npm.cmd run build`.

### Rules

- Pass one `PATH` per `ripseek` search invocation; run separate calls for multiple roots.
- Use `--` before a literal subcommand word (`map`, `read`, `edit`, `err`) or a pattern starting with `-`.
- Prefer `-F` for literal identifiers and punctuation; quote patterns for your shell.
- Exit code `0` includes zero matches. Inspect stdout or JSON records instead of treating
  empty output as an error.
- Exit code `2` means invalid arguments, a missing read target, or (for `edit`) a conflict
  that aborted the whole batch; no files were modified.
- Use `ripseek edit` only after uniquely identifying the exact text to change, and
  inspect the printed unified diff plus any stderr syntax warnings.
````

## Five-command agent loop

### 1. Orient with a structural map

```bash
ripseek map src --max-lines 120
```

```bash
# Strict JSONL for a wrapper: one object per file with symbols[] and line numbers
ripseek map . --json --max-filesize 2M
```

Read imports, classes, traits, structs, enums, and signatures without loading function bodies into context. Files sort by symbol count, then recency. `map` covers Rust, Java, Python, TypeScript/TSX, and JavaScript/JSX; `.toml`, `.json`, `.md`, and `.astro` appear with `supported: false` and only a line count.

### 2. Search with a budget

```bash
ripseek -a -t rust --max-tokens 2000 "Session" .
ripseek -a -F -l "old_shared_helper" .
```

Agent mode trims whitespace, drops the summary, caps results at 100, truncates minified lines longer than 200 characters around the match, and stops emitting complete records once the token estimate is reached. Add `-m 40` for a stricter result cap or `-c` for per-file counts.

### 3. Read only what matters

```bash
ripseek read src/session.rs:40-120 src/lib.rs:1-25
ripseek read --json src/session.rs:40-120 src/lib.rs:1-25
```

One call replaces multiple shell reads and avoids dumping whole files. Ranges are 1-indexed and inclusive; `END` past EOF is clamped with a stderr warning.

### 4. Edit deterministically

Write `edits.json`:

```json
[
  { "file": "src/session.rs", "search": "old_call()", "replace": "new_call()" },
  { "file": "src/lib.rs", "search": "Session::new()", "replace": "Session::with_config(cfg)" }
]
```

```bash
ripseek edit --patch-file edits.json
```

All edits are validated in memory before any write. A missing or ambiguous `search` aborts the whole batch with exit code `2` and reports conflicting line numbers. Successful edits are written via same-directory temp files, fsynced, and atomically renamed; compact unified diffs go to stdout and newly introduced tree-sitter syntax errors are printed as warnings on stderr.

### 5. Verify with condensed errors

```bash
ripseek err -- cargo check --all-targets
ripseek err -- cargo test --no-run
ripseek err --warnings -- npm run build
```

ANSI codes, progress noise, repetitive warnings (unless `--warnings`), and duplicate errors are stripped. Actionable anchors are grouped with two lines of context, and the command's exit code is preserved.

## Per-tool setup

### OpenCode

OpenCode reads project `AGENTS.md` and global instructions at `~/.config/opencode/AGENTS.md`. Paste the snippet into either file, or merge it with existing instructions (the "Code & File Search (ripseek)" section).

Copy-paste workflow for an OpenCode task:

```bash
# Discover structure, search candidates, and read only the needed slices
ripseek map . --max-lines 150
ripseek -a -t rust -l "TODO" .
ripseek read src/main.rs:1-120
```

- OpenCode can call the shell for `ripseek`; include the one-path-per-call rule in `AGENTS.md` so it does not retry with multiple roots.
- For scripted tool wrappers, use `ripseek -a --json` and parse each stdout line; add `--stats` only when you want stderr counters.
- On Windows, OpenCode shells should call `ripseek.exe` or `ripseek` on `PATH`, and `npm.cmd`/`npx.cmd` after `err --`.

### Antigravity

Antigravity loads workspace rules from `GEMINI.md` (and global instructions from `~/.gemini/GEMINI.md`). Add the snippet under a rules or instructions section in `GEMINI.md`.

Copy-paste workflow for an Antigravity task:

```bash
ripseek map src --max-lines 120
ripseek -a --max-tokens 3000 "createContext" .
ripseek read src/api/client.ts:1-80 src/api/types.ts:1-60
```

- Keep the guardrail that exit code `0` includes zero matches; the agent should return "no matches" from empty stdout rather than retrying.
- Antigravity's file-edit tool can be used for edits; if you prefer `ripseek edit`, place the JSON payload in a workspace file and run `ripseek edit --patch-file edits.json` so the unified diff is visible.
- For Node builds in `err`, remember `npm.cmd` on Windows and `npm` on macOS/Linux.

### Claude Code

Claude Code reads `CLAUDE.md` from the repository root and `~/.claude/CLAUDE.md` globally. Paste the snippet into `CLAUDE.md`.

Optional `.claude/settings.json` allow-list for read/search commands:

```json
{
  "permissions": {
    "allow": [
      "Bash(ripseek:*)"
    ]
  }
}
```

If you want edits to remain approval-gated, omit `Bash(ripseek:*)` from the blanket allow list or deny `ripseek edit` explicitly; only `ripseek edit` writes files.

Copy-paste workflow for a Claude Code refactor:

```bash
ripseek -a -l -F "old_shared_helper" .
ripseek read src/a.rs:10-80 src/b.rs:20-90
ripseek edit --patch-file edits.json
ripseek err -- cargo test --no-run
```

- Claude Code's Edit tool is fine for single-file edits; use `ripseek read` ranges when you need several slices in one call, and `ripseek edit` when you want an all-or-nothing multi-file batch with unique-match guarantees.
- Add `--warnings` to `err` only when warning text is actionable for the task.

### Codex CLI

Codex CLI reads `AGENTS.md` (repository root or nested directories) and global instructions at `~/.codex/AGENTS.md`. Paste the snippet into `AGENTS.md`.

Copy-paste workflow for Codex CLI:

```bash
ripseek map src --max-lines 120
ripseek -a -F "SessionStore" src --max-tokens 3000
ripseek read src/session.rs:1-140
ripseek edit --patch-file edits.json
ripseek err -- cargo check --all-targets
```

- In the default `read-only` sandbox, `search`, `map`, `read`, and `err` work without modification; `edit` requires a workspace-write sandbox (or approval) because it replaces files.
- `err` runs a child command; in a restricted sandbox ensure the wrapped compiler/test command is permitted.
- Use `--` after `err` and before `npm.cmd` on Windows.

### Human developers on Windows, macOS, and Linux

**Windows PowerShell**

```powershell
ripseek map src --max-lines 120
ripseek -a -F "TODO" src
ripseek read src\main.rs:1-40 Cargo.toml
ripseek edit --patch-file edits.json
ripseek err -- cargo check --all-targets
ripseek err -- npm.cmd run build
```

**Windows cmd.exe**

```bat
ripseek map src --max-lines 120
ripseek -a -F "TODO" src
ripseek read src\main.rs:1-40 Cargo.toml
ripseek edit --patch-file edits.json
ripseek err -- npm.cmd run build
```

**macOS / Linux (bash, zsh)**

```bash
ripseek map src --max-lines 120
ripseek -a -F 'TODO' src
ripseek read src/main.rs:1-40 Cargo.toml
ripseek edit --patch-file edits.json
ripseek err -- cargo check --all-targets
```

For detailed installation by platform, see [Overview & Quick Start](/docs/), and for every flag and schema see the [CLI Reference](/docs/cli-reference/).

## JSON schemas for wrappers

### Search (`ripseek --json ...`)

One JSON object per line, no footer (footer is suppressed for JSON):

| `type` | Fields |
| --- | --- |
| `match` | `{"path": string, "line": number, "text": string, "type": "match"}` |
| `context` | `{"path": string, "line": number, "text": string, "type": "context"}` |
| `file` | `{"path": string, "type": "file"}` |
| `count` | `{"path": string, "count": number, "type": "count"}` |

### Map (`ripseek map --json ...`)

One JSON object per file (capped at `--max-lines` file objects):

```json
{"type":"file","path":"src/lib.rs","language":"rust","line_count":640,"supported":true,"symbols":[{"kind":"function","line":42,"name":"run","signature":"pub fn run(&self) -> Result<(), String>"}]}
```

- `symbols[].kind`: `import`, `class`, `interface`, `struct`, `enum`, `trait`, `impl`, `function`, or `method`.
- `symbols[].name` is optional; `signature` is always present.
- `supported: false` means the file is text/config (`.toml`, `.json`, `.md`, `.astro`) and has no symbols.

### Read (`ripseek read --json ...`)

One JSON object per selected line, with no headers:

```json
{"type":"line","path":"src/main.rs","line":1,"text":"fn main() {"}
```

### Edit input and output

Input (`--patch-file` or `--stdin`): a JSON array of objects with required string fields `file`, non-empty `search`, and `replace` (empty allowed). An empty array is a no-op. Output on stdout is unified diff text (`---`, `+++`, `@@`, and `-`/`+`/context lines); warnings and abort diagnostics go to stderr.

### Err output

`err` has no JSON flag. Stdout is plain filtered text; stderr is used only by `ripseek` itself for fatal spawn/argument errors. Stats and warnings never contaminate structured output from search/read/map.

### Stats (stderr only)

`--stats` adds five stderr lines: `files scanned`, `files matched`, `matching lines`, `bytes searched: <human> (<N> bytes)`, and `elapsed: <X.XX> ms`. Parse stdout only for data; parse stderr only if you opt into stats.

## Exit-code handling

| Code | When | Wrapper guidance |
| --- | --- | --- |
| `0` | Search finished (even with zero matches), `map`/`read`/`edit` succeeded (or read had only range/empty warnings), `err` child exited `0`. | Success. For search, inspect stdout/JSON to distinguish hits from zero matches. |
| `2` | CLI parse/validation error, bad regex/glob/type/size/thread, missing `map` path, `read` invalid/missing/directory target, `edit` malformed payload/missing file/conflict/commit failure, `err` spawn failure or empty command, output failure. | Failure. Show stderr. `edit` made no changes; `read` may have emitted earlier valid targets before exiting `2`. |
| any other non-zero | Only `err` returns the wrapped command's exit code; on Unix, signal termination becomes `128 + signal`. | Treat as the child command's failure; preserve the code when propagating to CI or the user. |

Important rules for agent wrappers:

- Do not rely on exit code `1` to mean "no matches"; `ripseek` search returns `0` for zero matches, matching the design of a successful query.
- For `edit`, exit `2` means no files were modified. If exit is `0`, show or inspect the stdout diff; stderr may still contain non-blocking tree-sitter syntax warnings.
- For `read`, exit `2` can include partial valid output from earlier targets; surface stderr to see which target failed.

## Platform tips and guardrails

- **One `PATH` per search.** Passing multiple roots fails; split into multiple calls or search from a common parent.
- **Subcommand words and leading dashes.** Use `--` before a literal subcommand word (`map`, `read`, `edit`, `err`) in search mode, and before patterns that begin with `-`.
- **Quoting.** PowerShell uses double quotes around regexes (`"fn\s+main"`); bash/zsh should use single quotes (`'fn\s+main'`). PowerShell backtick escapes differ from shell backslashes, so quote patterns deliberately.
- **Windows `.cmd` shims.** `ripseek err -- npm.cmd run build`; the same applies to `npx.cmd`, `yarn.cmd`, and `gradle.bat`.
- **Windows drive paths with `read`.** Wrap in quotes: `ripseek read "C:\work\app\main.rs:2-4"`. The suffix parser only consumes a trailing numeric range.
- **Prefer `-F` for identifiers.** Literal search avoids regex escaping, uses the `memchr` fast path, and is safest for symbols with `.`, `(`, `[`, or `$`.
- **Use `--max-tokens` with `-a`.** It bounds context growth and signals workers to stop once the budget is reached. Under `--sort`, the budget truncates output but scans still complete first.
- **`--stats` goes to stderr.** It never breaks JSONL on stdout.
- **`--sort` is deterministic but single-threaded.** Use it for snapshots/diffs; omit it for throughput.
- **Cap concurrency on shared machines.** `-j 4` limits worker threads while builds or tests run.
- **Scope hidden/ignored overrides.** `--hidden --no-ignore` can surface secrets and dependency trees; use only when the task requires it.
- **`map` coverage.** Only six grammar variants are parsed (Rust, Java, Python, TypeScript, TSX, JavaScript); binary/unknown files are skipped and `.toml`/`.json`/`.md`/`.astro` show only line counts. Hard-skipped directories (`.git`, `target`, `node_modules`, `build`, `.gradle`) cannot be mapped.
- **`edit` safety.** Search text must be unique; the whitespace-normalized fallback runs only after an exact miss and can span line breaks. Review conflicts, diffs, and syntax warnings; `edit` does not do fuzzy or semantic refactors and aborting never leaves partial writes.
- **`read` semantics.** Ranges are inclusive and 1-indexed; `END` past EOF is clamped with a warning, `START` past EOF emits nothing with a warning. Missing/invalid files set exit code `2` while valid targets still print.
- **`err` semantics.** The child's stdin is null, so interactive commands that wait for input will not work. Filtering is heuristic: recognized anchors get two lines of context; output without recognized anchors falls back to cleaned filtered lines. Use `--warnings` to keep warning blocks, and preserve the returned exit code.
- **Offline by design.** `ripseek` makes no network calls and reads no config files; behavior is fully determined by flags and the files on disk.
