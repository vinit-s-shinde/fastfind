#!/usr/bin/env python3
"""Cross-platform benchmark harness for fastfind.

The harness has two modes:

    python benches/benchmark.py run   --binary target/release/fastfind
    python benches/benchmark.py merge --input-dir bench-results

``run`` generates a deterministic mixed-size corpus, measures warm startup,
peak memory, search, ``map``, and ``read`` against the host OS built-ins, and
writes one JSON + Markdown result per operating system.

``merge`` combines the per-OS JSON files into a single summary, renders the
root ``BENCHMARKS.md``, and writes ``site/src/data/benchmarks.json`` so the
documentation site and the Markdown report always describe the same run.

Only the Python standard library is required. The script runs unchanged on
Windows, macOS, and Linux GitHub Actions runners.
"""

from __future__ import annotations

import argparse
import ctypes
import json
import os
import platform
import random
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import time
from dataclasses import dataclass, field
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Iterable, Sequence

TOKEN = "TARGET_TOKEN"
REGEX = r"pub\s+async\s+fn\s+handler_\d+"
GREP_REGEX = r"pub[[:space:]]+async[[:space:]]+fn[[:space:]]+handler_[0-9]+"
OS_ORDER = ("windows", "macos", "linux")
LANGUAGE_ORDER = ("rust", "java", "python", "typescript", "javascript")
SOURCE_EXTENSIONS = {
    ".rs": "rust",
    ".java": "java",
    ".py": "python",
    ".ts": "typescript",
    ".tsx": "typescript",
    ".mts": "typescript",
    ".cts": "typescript",
    ".js": "javascript",
    ".jsx": "javascript",
    ".mjs": "javascript",
    ".cjs": "javascript",
}
CONFIG_EXTENSIONS = {".toml", ".yaml", ".yml", ".json"}
IGNORED_DIR_NAMES = {"node_modules", "target", "dist", "build", ".next", "coverage"}
LINE_COUNTS = (500, 800, 1200, 1600, 2200, 3000, 4000, 5000)
LARGE_FILE_BYTES = 5 * 1024 * 1024


@dataclass
class CorpusConfig:
    source_files_per_language: int = 120
    configs_per_kind: int = 60
    ignored_node_modules: int = 800
    ignored_target_files: int = 200
    ignored_dist_files: int = 100
    binary_blobs: int = 20
    binary_bytes: int = 256 * 1024
    large_files: int = 4
    large_file_bytes: int = LARGE_FILE_BYTES
    deep_levels: int = 20
    quick: bool = False

    @classmethod
    def quick_mode(cls) -> "CorpusConfig":
        return cls(
            source_files_per_language=20,
            configs_per_kind=6,
            ignored_node_modules=40,
            ignored_target_files=20,
            ignored_dist_files=10,
            binary_blobs=4,
            binary_bytes=64 * 1024,
            large_files=2,
            large_file_bytes=512 * 1024,
            deep_levels=8,
            quick=True,
        )


@dataclass
class RunResult:
    elapsed_ms: float
    peak_mb: float | None
    code: int
    error: str | None = None

    @property
    def ok(self) -> bool:
        return self.error is None


# ---------------------------------------------------------------------------
# Corpus generation
# ---------------------------------------------------------------------------


def write_text(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)


def pad_comments(lines: list[str], target: int, prefix: str) -> list[str]:
    while len(lines) < target:
        lines.append(f"{prefix} padding line {len(lines) + 1}")
    return lines


def rust_source(index: int, target: int) -> str:
    lines = [
        "use std::collections::HashMap;",
        "use std::sync::Arc;",
        "",
        f"// {TOKEN}: generated rust service {index}",
        f"pub const SERVICE_ID_{index}: usize = {index};",
        "",
        "#[derive(Debug, Clone)]",
        f"pub struct Service{index} {{",
        "    id: usize,",
        "    name: String,",
        "}",
        "",
        f"impl Service{index} {{",
        "    pub fn new(id: usize) -> Self {",
        '        Self { id, name: format!("service-{}", id) }',
        "    }",
        "",
    ]
    block = 0
    while len(lines) < target - 3:
        lines.extend(
            [
                f"    pub async fn handle_request_{block}(&self, request: Request) -> Result<Response, Error> {{",
                f"        // {TOKEN} branch {block}",
                "        let payload = request.payload();",
                f"        let transformed = transform_payload(payload, {block});",
                "        Ok(Response::new(transformed))",
                "    }",
                "",
            ]
        )
        block += 1
    lines.extend(["}", ""])
    return "\n".join(pad_comments(lines, target, "//")) + "\n"


def java_source(index: int, target: int) -> str:
    lines = [
        f"package com.example.pkg{index % 20:02d};",
        "",
        "import java.util.List;",
        "import java.util.Map;",
        "",
        f"// {TOKEN}: generated java service {index}",
        f"public class Service{index} {{",
        "    private final int id;",
        "",
        f"    public Service{index}(int id) {{",
        "        this.id = id;",
        "    }",
        "",
    ]
    block = 0
    while len(lines) < target - 3:
        lines.extend(
            [
                f"    public int handleRequest{block}(int request) {{",
                f"        // {TOKEN} branch {block}",
                f"        int transformed = request + {block};",
                "        return transformed;",
                "    }",
                "",
            ]
        )
        block += 1
    lines.extend(["}", ""])
    return "\n".join(pad_comments(lines, target, "//")) + "\n"


def python_source(index: int, target: int) -> str:
    lines = [
        "from dataclasses import dataclass",
        "from typing import Optional",
        "",
        f'{TOKEN} = "{TOKEN}"',
        "",
        "@dataclass",
        f"class Service{index}:",
        "    id: int",
        "    name: str",
        "",
        "    def handle_request(self, request):",
        f"        # {TOKEN} branch 0",
        "        return request",
        "",
    ]
    block = 1
    while len(lines) < target - 2:
        lines.extend(
            [
                f"    def handle_request_{block}(self, request):",
                f"        # {TOKEN} branch {block}",
                f"        return request + {block}",
                "",
            ]
        )
        block += 1
    return "\n".join(pad_comments(lines, target, "#")) + "\n"


def typescript_source(index: int, target: int) -> str:
    lines = [
        'import { Request, Response } from "./runtime";',
        "",
        f"// {TOKEN}: generated typescript service {index}",
        f"export interface Service{index}Config {{",
        "  id: number;",
        "  name: string;",
        "}",
        "",
        f"export class Service{index} {{",
        "  constructor(private readonly id: number) {}",
        "",
    ]
    block = 0
    while len(lines) < target - 3:
        lines.extend(
            [
                f"  handleRequest{block}(request: Request): Response {{",
                f"    // {TOKEN} branch {block}",
                f"    return transformPayload(request, {block});",
                "  }",
                "",
            ]
        )
        block += 1
    lines.extend(["}", ""])
    return "\n".join(pad_comments(lines, target, "//")) + "\n"


def javascript_source(index: int, target: int) -> str:
    lines = [
        'import { createService } from "./runtime.js";',
        "",
        f"// {TOKEN}: generated javascript service {index}",
        f"export class Service{index} {{",
        "  constructor(id) { this.id = id; }",
        "",
    ]
    block = 0
    while len(lines) < target - 3:
        lines.extend(
            [
                f"  handleRequest{block}(request) {{",
                f"    // {TOKEN} branch {block}",
                f"    return transformPayload(request, {block});",
                "  }",
                "",
            ]
        )
        block += 1
    lines.extend(["}", ""])
    return "\n".join(pad_comments(lines, target, "//")) + "\n"


SOURCE_BUILDERS = {
    "rust": (".rs", rust_source),
    "java": (".java", java_source),
    "python": (".py", python_source),
    "typescript": (".ts", typescript_source),
    "javascript": (".js", javascript_source),
}


def toml_config(index: int) -> str:
    lines = [
        f"# {TOKEN}: generated toml configuration {index}",
        "[service]",
        f'name = "service-{index}"',
        f"port = {8000 + index}",
        'host = "127.0.0.1"',
        "enabled = true",
        "",
        "[limits]",
        "max_connections = 1024",
        "request_timeout_ms = 30000",
        "max_body_bytes = 10485760",
        "",
        "[features]",
        "search = true",
        "map = true",
        "read = true",
        "edit = true",
        "err = true",
        "",
        "[logging]",
        'level = "info"',
        "format = \"json\"",
        "",
    ]
    return "\n".join(pad_comments(lines, 50, "#")) + "\n"


def yaml_config(index: int) -> str:
    lines = [
        f"# {TOKEN}: generated yaml configuration {index}",
        "service:",
        f"  name: service-{index}",
        f"  port: {9000 + index}",
        "  host: 127.0.0.1",
        "  enabled: true",
        "limits:",
        "  max_connections: 1024",
        "  request_timeout_ms: 30000",
        "  max_body_bytes: 10485760",
        "features:",
        "  search: true",
        "  map: true",
        "  read: true",
        "  edit: true",
        "  err: true",
        "logging:",
        "  level: info",
        "  format: json",
        "",
    ]
    return "\n".join(pad_comments(lines, 50, "#")) + "\n"


def json_config(index: int) -> str:
    payload = {
        "_token": TOKEN,
        "service": {
            "name": f"service-{index}",
            "port": 7000 + index,
            "host": "127.0.0.1",
            "enabled": True,
        },
        "limits": {
            "max_connections": 1024,
            "request_timeout_ms": 30000,
            "max_body_bytes": 10485760,
        },
        "features": {"search": True, "map": True, "read": True, "edit": True, "err": True},
        "logging": {"level": "info", "format": "json"},
        "notes": [f"generated configuration note {number}" for number in range(12)],
    }
    text = json.dumps(payload, indent=2) + "\n"
    return text


def write_minified_js(path: Path, size: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    head = f'(function(){{var {TOKEN}="{TOKEN}";var modules={{}};'
    tail = "})();\n"
    with path.open("w", encoding="utf-8", newline="\n") as handle:
        handle.write(head)
        written = len(head)
        block = 0
        while written < size - len(tail) - 8192:
            pieces = []
            for offset in range(1000):
                number = block + offset
                pieces.append(f"var m{number}=function(a){{return a+{number};}};")
            chunk = "".join(pieces)
            handle.write(chunk)
            written += len(chunk)
            block += 1000
        remaining = size - written - len(tail)
        if remaining > 0:
            handle.write('var pad="' + ("x" * max(0, remaining - 12)) + '";')
        handle.write(tail)


def write_generated_typescript(path: Path, size: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="\n") as handle:
        written = 0
        index = 0
        while written < size:
            line = f"export function generated{index}(value: number): number {{ return value + {index}; }} // {TOKEN}\n"
            handle.write(line)
            written += len(line)
            index += 1


def write_generated_javascript(path: Path, size: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="\n") as handle:
        written = 0
        index = 0
        while written < size:
            line = f"export function generated{index}(value) {{ return value + {index}; }} // {TOKEN}\n"
            handle.write(line)
            written += len(line)
            index += 1


def write_generated_json(path: Path, size: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="\n") as handle:
        handle.write('{"items":[')
        written = 10
        index = 0
        while written < size - 32:
            piece = json.dumps({"id": index, "token": TOKEN, "value": index * 3})
            if index:
                handle.write(",")
                written += 1
            handle.write(piece)
            written += len(piece)
            index += 1
        handle.write("]}\n")


def write_binary_blob(path: Path, size: int, seed: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    rng = random.Random(seed)
    payload = bytearray(rng.getrandbits(8) for _ in range(size))
    marker = b"\x00\x01\x02" + TOKEN.encode("ascii") + b"\x00"
    for offset in range(0, max(1, size - len(marker)), max(1, size // 4)):
        payload[offset : offset + len(marker)] = marker
    path.write_bytes(payload)


def generate_corpus(root: Path, config: CorpusConfig) -> dict[str, Any]:
    if root.exists():
        shutil.rmtree(root)
    root.mkdir(parents=True, exist_ok=True)

    write_text(
        root / ".gitignore",
        "node_modules/\ntarget/\ndist/\nbuild/\n.next/\ncoverage/\n*.log\n",
    )
    write_text(root / "Cargo.toml", toml_config(0))
    write_text(root / "package.json", json_config(0))
    write_text(root / "pyproject.toml", toml_config(1))
    write_text(root / "tsconfig.json", json_config(1))

    source_files: list[dict[str, Any]] = []
    file_index = 0
    for language in LANGUAGE_ORDER:
        extension, builder = SOURCE_BUILDERS[language]
        for item in range(config.source_files_per_language):
            target_lines = LINE_COUNTS[item % len(LINE_COUNTS)]
            package = item % 20
            module = (item // 20) % 20
            path = root / "src" / language / f"pkg_{package:02d}" / f"mod_{module:02d}" / f"service_{file_index:04d}{extension}"
            write_text(path, builder(file_index, target_lines))
            source_files.append(
                {
                    "path": path.relative_to(root).as_posix(),
                    "language": language,
                    "lines": target_lines,
                }
            )
            file_index += 1

    for kind, builder in (("toml", toml_config), ("yaml", yaml_config), ("json", json_config)):
        for item in range(config.configs_per_kind):
            write_text(root / "config" / kind / f"config_{item:03d}.{kind}", builder(item))

    # Deep nesting: a config at every level and a source file at the leaf.
    deep = root / "src" / "deep"
    for level in range(1, config.deep_levels + 1):
        deep = deep / f"level_{level:02d}"
        write_text(deep / "config.toml", toml_config(level))
    deep_leaf = deep / "leaf.ts"
    write_text(deep_leaf, typescript_source(9_001, 500))
    source_files.append(
        {"path": deep_leaf.relative_to(root).as_posix(), "language": "typescript", "lines": 500}
    )
    write_text(deep / "node_modules" / "ignored" / "bundle.js", javascript_source(9_002, 200))

    # Ignored dependency trees.
    for package in range(config.ignored_node_modules // 20):
        for item in range(20):
            path = root / "node_modules" / f"pkg_{package:02d}" / "dist" / f"bundle_{item:02d}.js"
            body = "\n".join(
                f'export function ignored_{package}_{item}_{line}() {{ return "{TOKEN}"; }}'
                for line in range(100)
            )
            write_text(path, body + "\n")
    for item in range(config.ignored_target_files):
        path = root / "target" / "debug" / "build" / f"out_{item:04d}.rs"
        body = "\n".join(
            f"// {TOKEN}: ignored target artifact {item} line {line}" for line in range(50)
        )
        write_text(path, body + "\n")
    for item in range(config.ignored_dist_files):
        path = root / "dist" / "assets" / f"chunk_{item:04d}.js"
        body = "\n".join(
            f'export const chunk_{item}_{line} = "{TOKEN}";' for line in range(40)
        )
        write_text(path, body + "\n")

    # Large generated/minified files exercise the mmap path and agent truncation.
    generated = root / "src" / "generated"
    large_writers = [
        ("bundle.min.js", write_minified_js),
        ("generated.ts", write_generated_typescript),
        ("generated.js", write_generated_javascript),
        ("generated.json", write_generated_json),
    ]
    for filename, writer in large_writers[: config.large_files]:
        writer(generated / filename, config.large_file_bytes)

    # Binary blobs are intentionally visible so search must detect NUL bytes.
    for item in range(config.binary_blobs):
        write_binary_blob(
            root / "assets" / f"blob_{item:02d}.dat",
            config.binary_bytes,
            seed=1000 + item,
        )

    corpus = inspect_corpus(root, config)
    corpus["sourceFilesList"] = source_files
    corpus["readTargets"] = select_read_targets(source_files, root, config)
    return corpus


def inspect_corpus(root: Path, config: CorpusConfig) -> dict[str, Any]:
    total_files = 0
    total_bytes = 0
    ignored_files = 0
    ignored_bytes = 0
    source_files = 0
    source_lines = 0
    source_bytes = 0
    config_files = 0
    large_files = 0
    large_bytes = 0
    binary_files = 0
    binary_bytes = 0
    max_depth = 0
    large_threshold = max(256 * 1024, int(config.large_file_bytes * 0.9))
    languages: dict[str, dict[str, int]] = {
        language: {"files": 0, "lines": 0, "bytes": 0} for language in LANGUAGE_ORDER
    }

    for dirpath, dirnames, filenames in os.walk(root):
        # Keep the walk deterministic and avoid following ignored dependency trees
        # twice when computing counts: they are still counted, just not sorted.
        dirnames.sort()
        for filename in sorted(filenames):
            path = Path(dirpath) / filename
            try:
                size = path.stat().st_size
            except OSError:
                continue
            relative = path.relative_to(root)
            parts = set(relative.parts[:-1])
            total_files += 1
            total_bytes += size
            max_depth = max(max_depth, len(relative.parts))
            suffix = path.suffix.lower()

            if parts & IGNORED_DIR_NAMES:
                ignored_files += 1
                ignored_bytes += size
                continue
            if suffix in SOURCE_EXTENSIONS and "generated" not in parts:
                language = SOURCE_EXTENSIONS[suffix]
                try:
                    with path.open("r", encoding="utf-8", errors="replace") as handle:
                        line_count = sum(1 for _ in handle)
                except OSError:
                    line_count = 0
                source_files += 1
                source_lines += line_count
                source_bytes += size
                languages[language]["files"] += 1
                languages[language]["lines"] += line_count
                languages[language]["bytes"] += size
                continue
            if suffix in CONFIG_EXTENSIONS and size < 1024 * 1024:
                config_files += 1
                continue
            if size >= large_threshold:
                large_files += 1
                large_bytes += size
                continue
            if suffix in {".dat", ".bin"}:
                binary_files += 1
                binary_bytes += size

    return {
        "name": "mixed-heavy-v1",
        "generatedAt": utc_now(),
        "sourceFiles": source_files,
        "sourceLines": source_lines,
        "sourceBytes": source_bytes,
        "configFiles": config_files,
        "ignoredFiles": ignored_files,
        "ignoredBytes": ignored_bytes,
        "largeFiles": large_files,
        "largeBytes": large_bytes,
        "binaryFiles": binary_files,
        "binaryBytes": binary_bytes,
        "totalFiles": total_files,
        "totalBytes": total_bytes,
        "maxDepth": max_depth,
        "lineRange": "500–5,000",
        "largeFileSize": (
            f"{config.large_file_bytes // (1024 * 1024)} MB"
            if config.large_file_bytes >= 1024 * 1024
            else f"{config.large_file_bytes // 1024} KB"
        ),
        "languages": languages,
        "quick": config.quick,
    }


def select_read_targets(
    source_files: Sequence[dict[str, Any]], root: Path, config: CorpusConfig
) -> list[dict[str, Any]]:
    targets: list[dict[str, Any]] = []
    per_language = 2
    for language in LANGUAGE_ORDER:
        candidates = [
            item
            for item in source_files
            if item["language"] == language and not item["path"].startswith("src/deep/")
        ]
        for item in candidates[:per_language]:
            lines = int(item["lines"])
            start = max(1, lines // 3)
            end = min(lines, start + 79)
            targets.append({"path": item["path"], "start": start, "end": end})
    deep_leaf = "src/deep/" + "/".join(f"level_{n:02d}" for n in range(1, config.deep_levels + 1)) + "/leaf.ts"
    targets.append({"path": deep_leaf, "start": 100, "end": 180})
    config_path = "config/toml/config_000.toml"
    if (root / config_path).exists():
        targets.append({"path": config_path, "start": 1, "end": 50})
    return targets


# ---------------------------------------------------------------------------
# Process measurement
# ---------------------------------------------------------------------------


class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
    _fields_ = [
        ("cb", ctypes.c_ulong),
        ("PageFaultCount", ctypes.c_ulong),
        ("PeakWorkingSetSize", ctypes.c_size_t),
        ("WorkingSetSize", ctypes.c_size_t),
        ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
        ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
        ("PagefileUsage", ctypes.c_size_t),
        ("PeakPagefileUsage", ctypes.c_size_t),
    ]


def peak_working_set_windows(pid: int) -> float | None:
    if os.name != "nt":
        return None
    try:
        process_query_information = 0x0400
        process_vm_read = 0x0010
        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        psapi = ctypes.WinDLL("psapi", use_last_error=True)
        kernel32.OpenProcess.argtypes = [ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong]
        kernel32.OpenProcess.restype = ctypes.c_void_p
        kernel32.CloseHandle.argtypes = [ctypes.c_void_p]
        kernel32.CloseHandle.restype = ctypes.c_int
        handle = kernel32.OpenProcess(
            process_query_information | process_vm_read, False, pid
        )
        if not handle:
            return None
        try:
            counters = PROCESS_MEMORY_COUNTERS()
            counters.cb = ctypes.sizeof(PROCESS_MEMORY_COUNTERS)
            psapi.GetProcessMemoryInfo.argtypes = [
                ctypes.c_void_p,
                ctypes.POINTER(PROCESS_MEMORY_COUNTERS),
                ctypes.c_ulong,
            ]
            psapi.GetProcessMemoryInfo.restype = ctypes.c_int
            if not psapi.GetProcessMemoryInfo(
                handle, ctypes.byref(counters), counters.cb
            ):
                return None
            return counters.PeakWorkingSetSize / (1024 * 1024)
        finally:
            kernel32.CloseHandle(handle)
    except Exception:
        return None


def normalize_ru_maxrss(value: int) -> float:
    if sys.platform == "darwin":
        return value / (1024 * 1024)
    return value / 1024


def run_once(cmd: Sequence[str], cwd: Path, timeout: int) -> RunResult:
    started = time.perf_counter()
    try:
        process = subprocess.Popen(
            list(cmd),
            cwd=str(cwd),
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    except OSError as error:
        return RunResult(0.0, None, 1, f"{cmd[0]}: {error}")

    peak_mb: float | None = None
    code = 1
    error: str | None = None
    try:
        if os.name == "nt":
            process.wait(timeout=timeout)
            code = process.returncode if process.returncode is not None else 1
            peak_mb = peak_working_set_windows(process.pid)
        else:
            pid, status, usage = os.wait4(process.pid, 0)
            if hasattr(os, "waitstatus_to_exitcode"):
                code = os.waitstatus_to_exitcode(status)
            else:  # pragma: no cover - Python < 3.9 fallback
                code = os.WEXITSTATUS(status) if os.WIFEXITED(status) else 128 + os.WTERMSIG(status)
            process.returncode = code
            peak_mb = normalize_ru_maxrss(usage.ru_maxrss)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()
        error = f"timed out after {timeout}s"
    except OSError as caught:
        error = str(caught)
    elapsed_ms = (time.perf_counter() - started) * 1000.0
    return RunResult(elapsed_ms, peak_mb, code, error)


def benchmark_case(
    case: dict[str, Any],
    cwd: Path,
    runs: int,
    timeout: int,
    warmups: int = 1,
) -> dict[str, Any]:
    for _ in range(warmups):
        warm = run_once(case["command"], cwd, timeout)
        if not warm.ok:
            return {
                **case,
                "ok": False,
                "error": warm.error,
                "medianMs": None,
                "peakMemoryMb": None,
                "runsMs": [],
            }

    times: list[float] = []
    peaks: list[float] = []
    codes: list[int] = []
    errors: list[str] = []
    for _ in range(runs):
        result = run_once(case["command"], cwd, timeout)
        if result.ok:
            times.append(result.elapsed_ms)
            if result.peak_mb is not None:
                peaks.append(result.peak_mb)
            codes.append(result.code)
        else:
            errors.append(result.error or "unknown error")

    if not times:
        return {
            **case,
            "ok": False,
            "error": "; ".join(errors) or "no successful runs",
            "medianMs": None,
            "peakMemoryMb": None,
            "runsMs": [],
        }

    return {
        **case,
        "ok": True,
        "medianMs": round(statistics.median(times), 2),
        "minMs": round(min(times), 2),
        "maxMs": round(max(times), 2),
        "runsMs": [round(value, 2) for value in times],
        "peakMemoryMb": round(max(peaks), 2) if peaks else None,
        "exitCode": codes[-1] if codes else None,
        "errors": errors,
    }


# ---------------------------------------------------------------------------
# Benchmark definitions
# ---------------------------------------------------------------------------


def resolve_binary(raw: str) -> Path:
    path = Path(raw)
    if not path.is_absolute():
        path = (Path.cwd() / path).resolve()
    if not path.exists():
        raise SystemExit(f"fastfind binary not found: {path}")
    return path


def host_os() -> str:
    system = platform.system().lower()
    if system.startswith("win"):
        return "windows"
    if system == "darwin":
        return "macos"
    return "linux"


def runner_label() -> str:
    return os.environ.get("ImageOS") or os.environ.get("RUNNER_OS") or platform.platform()


def cpu_label() -> str:
    system = platform.system()
    try:
        if system == "Linux":
            with open("/proc/cpuinfo", "r", encoding="utf-8", errors="replace") as handle:
                for line in handle:
                    if line.lower().startswith("model name"):
                        return line.split(":", 1)[1].strip()
        elif system == "Darwin":
            output = subprocess.check_output(
                ["sysctl", "-n", "machdep.cpu.brand_string"],
                text=True,
                stderr=subprocess.DEVNULL,
            )
            return output.strip()
        elif system == "Windows":
            output = subprocess.check_output(
                [
                    "powershell",
                    "-NoLogo",
                    "-NoProfile",
                    "-Command",
                    "(Get-CimInstance Win32_Processor | Select-Object -First 1).Name",
                ],
                text=True,
                stderr=subprocess.DEVNULL,
                timeout=20,
            )
            if output.strip():
                return output.strip()
    except Exception:
        pass
    return platform.processor() or platform.machine() or "unknown CPU"


def rust_version() -> str:
    try:
        return subprocess.check_output(
            ["rustc", "--version"], text=True, stderr=subprocess.DEVNULL
        ).strip()
    except Exception:
        return "unknown"


def fastfind_version(binary: Path) -> str:
    try:
        return subprocess.check_output(
            [str(binary), "--version"], text=True, stderr=subprocess.DEVNULL
        ).strip()
    except Exception:
        return "unknown"


def powershell_command() -> list[str] | None:
    pwsh = shutil.which("pwsh")
    if pwsh:
        return [pwsh, "-NoLogo", "-NoProfile", "-Command"]
    powershell = shutil.which("powershell")
    if powershell:
        return [powershell, "-NoLogo", "-NoProfile", "-Command"]
    return None


def startup_cases(binary: Path) -> list[dict[str, Any]]:
    cases: list[dict[str, Any]] = [
        {
            "id": "fastfind_version",
            "tool": "fastfind",
            "mode": "--version",
            "command": [str(binary), "--version"],
            "family": "startup",
            "baseline": True,
        }
    ]
    if host_os() == "windows":
        shell = powershell_command()
        if shell:
            tool = "pwsh" if Path(shell[0]).name.lower().startswith("pwsh") else "powershell"
            cases.append(
                {
                    "id": f"{tool}_startup",
                    "tool": tool,
                    "mode": "-NoProfile -Command exit",
                    "command": [*shell, "exit"],
                    "family": "startup",
                    "baseline": False,
                    "compareTo": "fastfind_version",
                }
            )
        if shutil.which("powershell") and not any(
            item["id"] == "powershell_startup" for item in cases
        ):
            cases.append(
                {
                    "id": "powershell_startup",
                    "tool": "powershell",
                    "mode": "-NoProfile -Command exit",
                    "command": [
                        shutil.which("powershell") or "powershell",
                        "-NoLogo",
                        "-NoProfile",
                        "-Command",
                        "exit",
                    ],
                    "family": "startup",
                    "baseline": False,
                    "compareTo": "fastfind_version",
                }
            )
    else:
        cases.append(
            {
                "id": "grep_startup",
                "tool": "grep",
                "mode": "--version",
                "command": ["grep", "--version"],
                "family": "startup",
                "baseline": False,
                "compareTo": "fastfind_version",
            }
        )
    return cases


def search_cases(binary: Path) -> list[dict[str, Any]]:
    cases: list[dict[str, Any]] = [
        {
            "id": "ff_agent",
            "tool": "fastfind",
            "mode": "-a -F (agent, capped 100)",
            "command": [str(binary), "-a", "-F", TOKEN, "."],
            "family": "agent",
            "baseline": True,
            "compareTo": "ff_count_literal",
            "note": "Early-exit mode; compare with the full count row, not as identical work.",
        },
        {
            "id": "ff_count_literal",
            "tool": "fastfind",
            "mode": "-c -F (count, literal)",
            "command": [str(binary), "-c", "-F", TOKEN, "."],
            "family": "literal",
            "baseline": True,
        },
        {
            "id": "ff_count_literal_no_ignore",
            "tool": "fastfind",
            "mode": "-c -F --no-ignore",
            "command": [str(binary), "-c", "-F", TOKEN, "--no-ignore", "."],
            "family": "literal_full",
            "baseline": True,
            "note": "Same file set as the OS built-ins: ignored dependency trees included.",
        },
        {
            "id": "ff_count_regex",
            "tool": "fastfind",
            "mode": "-c (complex regex)",
            "command": [str(binary), "-c", REGEX, "."],
            "family": "regex",
            "baseline": True,
        },
        {
            "id": "ff_count_ext",
            "tool": "fastfind",
            "mode": "-c -e rs -F (extension filter)",
            "command": [str(binary), "-c", "-e", "rs", "-F", TOKEN, "."],
            "family": "ext",
            "baseline": True,
        },
    ]

    if host_os() == "windows":
        cases.extend(
            [
                {
                    "id": "findstr_literal",
                    "tool": "findstr",
                    "mode": "/S /N /C (literal)",
                    "command": ["findstr", "/S", "/N", f"/C:{TOKEN}", "*"],
                    "family": "literal",
                    "baseline": False,
                    "compareTo": "ff_count_literal",
                    "note": "Not ignore-aware; scans node_modules and target too.",
                },
            ]
        )
        shell = powershell_command()
        if shell:
            tool = "pwsh" if Path(shell[0]).name.lower().startswith("pwsh") else "powershell"
            cases.append(
                {
                    "id": f"{tool}_literal",
                    "tool": tool,
                    "mode": "Get-ChildItem | Select-String",
                    "command": [
                        *shell,
                        "Get-ChildItem -LiteralPath . -Recurse -File -ErrorAction SilentlyContinue | Select-String -SimpleMatch -Pattern 'TARGET_TOKEN' -ErrorAction SilentlyContinue",
                    ],
                    "family": "literal",
                    "baseline": False,
                    "compareTo": "ff_count_literal",
                    "note": "Not ignore-aware; scans node_modules and target too.",
                }
            )
            cases.append(
                {
                    "id": f"{tool}_regex",
                    "tool": tool,
                    "mode": "Get-ChildItem | Select-String -Pattern",
                    "command": [
                        *shell,
                        "Get-ChildItem -LiteralPath . -Recurse -File -ErrorAction SilentlyContinue | Select-String -Pattern 'pub\\s+async\\s+fn\\s+handler_\\d+' -ErrorAction SilentlyContinue",
                    ],
                    "family": "regex",
                    "baseline": False,
                    "compareTo": "ff_count_regex",
                    "note": "Not ignore-aware; scans node_modules and target too.",
                }
            )
    else:
        cases.extend(
            [
                {
                    "id": "grep_literal",
                    "tool": "grep",
                    "mode": "-rcF (literal count)",
                    "command": ["grep", "-rcF", TOKEN, "."],
                    "family": "literal",
                    "baseline": False,
                    "compareTo": "ff_count_literal",
                    "note": "Not ignore-aware; scans node_modules and target too.",
                },
                {
                    "id": "grep_regex",
                    "tool": "grep",
                    "mode": "-rcE (regex count)",
                    "command": ["grep", "-rcE", GREP_REGEX, "."],
                    "family": "regex",
                    "baseline": False,
                    "compareTo": "ff_count_regex",
                    "note": "Not ignore-aware; scans node_modules and target too.",
                },
            ]
        )
    return cases


def map_cases(binary: Path) -> list[dict[str, Any]]:
    cases: list[dict[str, Any]] = [
        {
            "id": "ff_map_text",
            "tool": "fastfind",
            "mode": "map --max-lines 300",
            "command": [str(binary), "map", ".", "--max-lines", "300"],
            "family": "map",
            "baseline": True,
        },
        {
            "id": "ff_map_json",
            "tool": "fastfind",
            "mode": "map --json --max-lines 300",
            "command": [str(binary), "map", ".", "--json", "--max-lines", "300"],
            "family": "map_json",
            "baseline": True,
        },
    ]

    if host_os() == "windows":
        cases.append(
            {
                "id": "findstr_definitions",
                "tool": "findstr",
                "mode": "/S /N /R definition regex",
                "command": [
                    "findstr",
                    "/S",
                    "/N",
                    "/R",
                    "/C:^pub fn",
                    "/C:^class ",
                    "/C:^def ",
                    "/C:^export ",
                    "/C:^interface ",
                    "/C:^struct ",
                    "/C:^enum ",
                    "/C:^trait ",
                    "/C:^impl ",
                    "*",
                ],
                "family": "map",
                "baseline": False,
                "compareTo": "ff_map_text",
                "note": "Line-oriented approximation; no AST, no signatures, no bodies stripped.",
            }
        )
        shell = powershell_command()
        if shell:
            tool = "pwsh" if Path(shell[0]).name.lower().startswith("pwsh") else "powershell"
            cases.append(
                {
                    "id": f"{tool}_definitions",
                    "tool": tool,
                    "mode": "Get-ChildItem | Select-String definition regex",
                    "command": [
                        *shell,
                        "Get-ChildItem -LiteralPath . -Recurse -File -ErrorAction SilentlyContinue | Select-String -Pattern '^\\s*(pub\\s+)?(async\\s+)?(fn|class|struct|interface|enum|trait|impl|def|function)\\b' -ErrorAction SilentlyContinue",
                    ],
                    "family": "map",
                    "baseline": False,
                    "compareTo": "ff_map_text",
                    "note": "Line-oriented approximation; no AST, no signatures, no bodies stripped.",
                }
            )
            cases.append(
                {
                    "id": f"{tool}_walk",
                    "tool": tool,
                    "mode": "Get-ChildItem -Recurse -File",
                    "command": [
                        *shell,
                        "Get-ChildItem -LiteralPath . -Recurse -File -ErrorAction SilentlyContinue",
                    ],
                    "family": "walk",
                    "baseline": True,
                    "note": "Traversal-only baseline: no parsing or symbol extraction.",
                }
            )
    else:
        cases.append(
            {
                "id": "grep_definitions",
                "tool": "grep",
                "mode": "-rnE definition regex",
                "command": [
                    "grep",
                    "-rnE",
                    r"^[[:space:]]*(pub[[:space:]]+)?(async[[:space:]]+)?(fn|class|struct|interface|enum|trait|impl|def|function)[[:space:]]",
                    ".",
                ],
                "family": "map",
                "baseline": False,
                "compareTo": "ff_map_text",
                "note": "Line-oriented approximation; no AST, no signatures, no bodies stripped.",
            }
        )
        cases.append(
            {
                "id": "find_walk",
                "tool": "find",
                "mode": "-type f",
                "command": ["find", ".", "-type", "f"],
                "family": "walk",
                "baseline": True,
                "note": "Traversal-only baseline: no parsing or symbol extraction.",
            }
        )
    return cases


def read_cases(binary: Path, targets: Sequence[dict[str, Any]]) -> list[dict[str, Any]]:
    specs = [f"{target['path']}:{target['start']}-{target['end']}" for target in targets]
    cases: list[dict[str, Any]] = [
        {
            "id": "ff_read_text",
            "tool": "fastfind",
            "mode": f"read <{len(specs)} targets>",
            "command": [str(binary), "read", *specs],
            "family": "read",
            "baseline": True,
        },
        {
            "id": "ff_read_json",
            "tool": "fastfind",
            "mode": f"read --json <{len(specs)} targets>",
            "command": [str(binary), "read", "--json", *specs],
            "family": "read_json",
            "baseline": True,
        },
    ]

    if host_os() == "windows":
        shell = powershell_command()
        if shell:
            tool = "pwsh" if Path(shell[0]).name.lower().startswith("pwsh") else "powershell"
            entries = ", ".join(
                f"@{{ Path = '{target['path']}'; Start = {target['start']}; End = {target['end']} }}"
                for target in targets
            )
            script = (
                f"$targets = @({entries}); "
                "foreach ($target in $targets) { "
                "Get-Content -LiteralPath $target.Path -ErrorAction SilentlyContinue | "
                "Select-Object -Skip ($target.Start - 1) -First ($target.End - $target.Start + 1) }"
            )
            cases.append(
                {
                    "id": f"{tool}_read",
                    "tool": tool,
                    "mode": "Get-Content | Select-Object",
                    "command": [*shell, script],
                    "family": "read",
                    "baseline": False,
                    "compareTo": "ff_read_text",
                    "note": "One shell process; each file is read with Get-Content.",
                }
            )
    else:
        lines = ["while IFS='|' read -r path start end; do sed -n \"${start},${end}p\" \"$path\"; done <<'EOF'"]
        lines.extend(
            f"{target['path']}|{target['start']}|{target['end']}" for target in targets
        )
        lines.append("EOF")
        cases.append(
            {
                "id": "sed_read",
                "tool": "sed",
                "mode": "sed -n START,ENDp (loop)",
                "command": ["bash", "-c", "\n".join(lines)],
                "family": "read",
                "baseline": False,
                "compareTo": "ff_read_text",
                "note": "One shell process; one sed invocation per file.",
            }
        )
    return cases


# ---------------------------------------------------------------------------
# Run mode
# ---------------------------------------------------------------------------


def utc_now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def environment_info(binary: Path) -> dict[str, Any]:
    return {
        "os": host_os(),
        "runner": runner_label(),
        "platform": platform.platform(),
        "machine": platform.machine(),
        "cpu": cpu_label(),
        "cpuCount": os.cpu_count(),
        "rustc": rust_version(),
        "fastfind": fastfind_version(binary),
        "python": platform.python_version(),
        "generatedAt": utc_now(),
        "runUrl": os.environ.get("BENCHMARK_RUN_URL"),
        "commit": os.environ.get("GITHUB_SHA"),
    }


def run_benchmarks(
    binary: Path,
    corpus_root: Path,
    corpus: dict[str, Any],
    runs: int,
    startup_runs: int,
    timeout: int,
) -> dict[str, Any]:
    environment = environment_info(binary)
    startup = [
        benchmark_case(case, corpus_root, startup_runs, timeout)
        for case in startup_cases(binary)
    ]
    search = [
        benchmark_case(case, corpus_root, runs, timeout)
        for case in search_cases(binary)
    ]
    map_results = [
        benchmark_case(case, corpus_root, runs, timeout)
        for case in map_cases(binary)
    ]
    read_results = [
        benchmark_case(case, corpus_root, runs, timeout)
        for case in read_cases(binary, corpus["readTargets"])
    ]

    corpus_public = {key: value for key, value in corpus.items() if key not in {"sourceFilesList", "readTargets"}}
    return {
        "schemaVersion": 1,
        "os": environment["os"],
        "label": {"windows": "Windows", "macos": "macOS", "linux": "Linux"}[environment["os"]],
        "runner": environment["runner"],
        "environment": environment,
        "corpus": corpus_public,
        "startup": startup,
        "search": search,
        "map": map_results,
        "read": read_results,
        "runs": runs,
        "startupRuns": startup_runs,
        "generatedAt": utc_now(),
    }


def cmd_run(args: argparse.Namespace) -> int:
    binary = resolve_binary(args.binary)
    config = CorpusConfig.quick_mode() if args.quick else CorpusConfig()
    if args.source_files_per_language:
        config.source_files_per_language = args.source_files_per_language
    corpus_root = Path(args.corpus_dir).resolve()
    output_dir = Path(args.output_dir).resolve()
    output_dir.mkdir(parents=True, exist_ok=True)

    marker = corpus_root / ".benchmark-corpus.json"
    regenerate = args.force_generate or not marker.exists()
    if args.skip_generate:
        if not corpus_root.exists():
            raise SystemExit(f"corpus directory does not exist: {corpus_root}")
        corpus = json.loads(marker.read_text(encoding="utf-8"))
    elif regenerate:
        print(f"Generating corpus in {corpus_root} ...", file=sys.stderr)
        started = time.perf_counter()
        corpus = generate_corpus(corpus_root, config)
        write_text(marker, json.dumps(corpus, indent=2) + "\n")
        print(
            f"Corpus ready: {corpus['totalFiles']:,} files, "
            f"{corpus['totalBytes'] / (1024 * 1024):.1f} MB in "
            f"{time.perf_counter() - started:.1f}s",
            file=sys.stderr,
        )
    else:
        corpus = json.loads(marker.read_text(encoding="utf-8"))

    print(
        f"Benchmarking {binary} on {host_os()} "
        f"({args.runs} runs, {args.startup_runs} startup runs) ...",
        file=sys.stderr,
    )
    result = run_benchmarks(
        binary=binary,
        corpus_root=corpus_root,
        corpus=corpus,
        runs=args.runs,
        startup_runs=args.startup_runs,
        timeout=args.timeout,
    )

    json_path = output_dir / f"{result['os']}.json"
    markdown_path = output_dir / f"{result['os']}.md"
    single = summarize([result], include_pending=False)
    write_text(json_path, json.dumps(result, indent=2) + "\n")
    write_text(markdown_path, render_markdown(single))
    print(f"Wrote {json_path}", file=sys.stderr)
    print(f"Wrote {markdown_path}", file=sys.stderr)
    if args.print_markdown:
        print(render_markdown(single))
    return 0


# ---------------------------------------------------------------------------
# Summary + Markdown rendering
# ---------------------------------------------------------------------------


def default_corpus() -> dict[str, Any]:
    return {
        "name": "mixed-heavy-v1",
        "sourceFiles": 601,
        "sourceLines": 1372000,
        "configFiles": 200,
        "ignoredFiles": 1100,
        "largeFiles": 4,
        "binaryFiles": 20,
        "totalFiles": 1925,
        "totalBytes": 100 * 1024 * 1024,
        "maxDepth": 20,
        "lineRange": "500–5,000",
        "largeFileSize": "5 MB",
        "languages": {
            "rust": {"files": 120, "lines": 274000, "bytes": 11 * 1024 * 1024},
            "java": {"files": 120, "lines": 274000, "bytes": 11 * 1024 * 1024},
            "python": {"files": 120, "lines": 274000, "bytes": 11 * 1024 * 1024},
            "typescript": {"files": 121, "lines": 274500, "bytes": 11 * 1024 * 1024},
            "javascript": {"files": 120, "lines": 274000, "bytes": 11 * 1024 * 1024},
        },
    }


def load_legacy() -> dict[str, Any] | None:
    candidates = [
        Path(__file__).with_name("legacy-benchmarks.json"),
        Path.cwd() / "benches" / "legacy-benchmarks.json",
    ]
    for candidate in candidates:
        if candidate.exists():
            try:
                return json.loads(candidate.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError):
                return None
    return None


def summarize(
    results: Sequence[dict[str, Any]],
    legacy: dict[str, Any] | None = None,
    include_pending: bool = True,
) -> dict[str, Any]:
    by_os: dict[str, dict[str, Any]] = {}
    for result in results:
        current = by_os.get(result["os"])
        if current is None or result.get("generatedAt", "") >= current.get("generatedAt", ""):
            by_os[result["os"]] = result

    environments: list[dict[str, Any]] = []
    for os_name in OS_ORDER:
        result = by_os.get(os_name)
        if result is None:
            if not include_pending:
                continue
            environments.append(
                {
                    "os": os_name,
                    "label": {"windows": "Windows", "macos": "macOS", "linux": "Linux"}[os_name],
                    "runner": {
                        "windows": "windows-latest",
                        "macos": "macos-latest",
                        "linux": "ubuntu-latest",
                    }[os_name],
                    "status": "pending",
                }
            )
        else:
            measured = {**result, "status": "measured"}
            for key in ("startup", "search", "map", "read"):
                rows = [dict(row) for row in measured.get(key, [])]
                for row in rows:
                    row["relative"] = relative_label(row, rows)
                measured[key] = rows
            environments.append(measured)

    measured = [env for env in environments if env["status"] == "measured"]
    corpus = measured[0]["corpus"] if measured else default_corpus()
    return {
        "schemaVersion": 1,
        "generatedAt": utc_now(),
        "corpus": corpus,
        "environments": environments,
        "legacy": legacy,
    }


def fmt_ms(value: float | None) -> str:
    if value is None:
        return "—"
    return f"{value:,.2f} ms"


def fmt_mb(value: float | None) -> str:
    if value is None:
        return "—"
    return f"{value:,.1f} MB"


def row_by_id(rows: Sequence[dict[str, Any]], row_id: str | None) -> dict[str, Any] | None:
    if not row_id:
        return None
    for row in rows:
        if row.get("id") == row_id:
            return row
    return None


def relative_label(row: dict[str, Any], rows: Sequence[dict[str, Any]]) -> str:
    target_id = row.get("compareTo")
    if not target_id and not row.get("baseline"):
        for candidate in rows:
            if candidate.get("baseline") and candidate.get("family") == row.get("family"):
                target_id = candidate.get("id")
                break
    if not target_id:
        return "baseline"
    target = row_by_id(rows, target_id)
    if not target or target.get("medianMs") is None or row.get("medianMs") is None:
        return "—"
    if row["medianMs"] <= 0:
        return "—"
    ratio = target["medianMs"] / row["medianMs"]
    if ratio >= 1:
        return f"{ratio:,.1f}× faster"
    return f"{1 / ratio:,.1f}× slower"


def command_label(row: dict[str, Any]) -> str:
    command = row.get("commandLabel")
    if command:
        return str(command)
    raw = row.get("command")
    if isinstance(raw, (list, tuple)):
        return " ".join(str(part) for part in raw)
    return str(raw or "")


def render_rows(rows: Sequence[dict[str, Any]], include_command: bool = False) -> list[str]:
    headers = ["Tool", "Mode", "Median", "Relative", "Peak memory"]
    if include_command:
        headers.insert(2, "Command")
    separator = ["---"] * len(headers)
    for index in range(len(headers) - 3, len(headers)):
        separator[index] = "---:"
    lines = [
        "| " + " | ".join(headers) + " |",
        "| " + " | ".join(separator) + " |",
    ]
    for row in rows:
        tool = f"**{row['tool']}**" if row.get("tool") == "fastfind" else row.get("tool", "?")
        mode = f"`{row.get('mode', '')}`"
        values = [tool, mode]
        if include_command:
            values.append(f"`{command_label(row)}`")
        values.extend(
            [
                fmt_ms(row.get("medianMs")),
                row.get("relative") or relative_label(row, rows),
                fmt_mb(row.get("peakMemoryMb")),
            ]
        )
        lines.append("| " + " | ".join(values) + " |")
    return lines


def render_environment(env: dict[str, Any]) -> list[str]:
    label = env.get("label", env.get("os", "?"))
    runner = env.get("runner", "unknown runner")
    if env.get("status") != "measured":
        return [
            f"## {label} (`{runner}`)",
            "",
            "Pending the first mixed-corpus workflow run. The workflow benchmarks this operating system on every run and uploads the JSON result.",
            "",
        ]

    environment = env.get("environment", {})
    lines = [
        f"## {label} (`{runner}`)",
        "",
        f"- **CPU:** {environment.get('cpu', 'unknown')} ({environment.get('cpuCount', '?')} logical cores)",
        f"- **Toolchain:** {environment.get('rustc', 'unknown')} · {environment.get('fastfind', 'fastfind')}",
        f"- **Measured:** {env.get('generatedAt', 'unknown')}",
        "",
        "### Startup and memory",
        "",
        "Ten warm runs of `fastfind --version` versus the host shell or `grep --version`. Median wall-clock time; peak memory is the OS-reported peak working set (Windows) or maximum RSS (Unix).",
        "",
    ]
    lines.extend(render_rows(env.get("startup", [])))
    lines.extend(["", "### Search", ""])
    lines.extend(render_rows(env.get("search", [])))
    lines.extend(
        [
            "",
            "> `fastfind` rows respect `.gitignore` unless `--no-ignore` is shown. The OS built-ins are not ignore-aware, so their timings include `node_modules/`, `target/`, and `dist/`. Agent mode (`-a`) stops after the default 100-result cap, so compare it with the full count row as a different workload.",
            "",
            "### Map",
            "",
        ]
    )
    lines.extend(render_rows(env.get("map", [])))
    lines.extend(
        [
            "",
            "> `map` output is capped at 300 lines/symbols. The line-oriented baselines find definitions but do not parse an AST, strip bodies, or emit signatures.",
            "",
            "### Read",
            "",
        ]
    )
    lines.extend(render_rows(env.get("read", [])))
    lines.extend(
        [
            "",
            "> `read` targets are multiple files and inclusive 1-indexed slices. The OS baselines use one shell process and one reader invocation per file.",
            "",
        ]
    )
    return lines


def render_markdown(summary: dict[str, Any]) -> str:
    corpus = summary.get("corpus", default_corpus())
    languages = corpus.get("languages", {})
    total_mb = corpus.get("totalBytes", 0) / (1024 * 1024)
    source_lines = corpus.get("sourceLines", 0)
    lines = [
        "# fastfind Benchmarks",
        "",
        "Cross-platform, end-to-end benchmarks generated by [`benches/benchmark.py`](benches/benchmark.py) locally and on GitHub Actions runners. The same JSON summary drives this file and the [benchmarks page](site/src/pages/benchmarks/index.astro).",
        "",
        f"**Generated:** {summary.get('generatedAt', 'unknown')} · **Corpus:** `{corpus.get('name', 'mixed-heavy-v1')}`",
        "",
        "## Test corpus",
        "",
        "| Metric | Value |",
        "| --- | ---: |",
        f"| Source files | {corpus.get('sourceFiles', 0):,} |",
        f"| Source lines | {source_lines:,} |",
        f"| Config files (50 lines each) | {corpus.get('configFiles', 0):,} |",
        f"| Ignored dependency files | {corpus.get('ignoredFiles', 0):,} |",
        f"| Large generated/minified files | {corpus.get('largeFiles', 0):,} × {corpus.get('largeFileSize', '5 MB')} |",
        f"| Binary blobs | {corpus.get('binaryFiles', 0):,} |",
        f"| Total files | {corpus.get('totalFiles', 0):,} |",
        f"| Total size | {total_mb:,.1f} MB |",
        f"| Maximum directory depth | {corpus.get('maxDepth', 0)} |",
        "",
        "| Language | Files | Lines |",
        "| --- | ---: | ---: |",
    ]
    display_names = {
        "rust": "Rust",
        "java": "Java",
        "python": "Python",
        "typescript": "TypeScript",
        "javascript": "JavaScript",
    }
    for language in LANGUAGE_ORDER:
        stats = languages.get(language, {})
        lines.append(
            f"| {display_names.get(language, language)} | {stats.get('files', 0):,} | {stats.get('lines', 0):,} |"
        )
    lines.extend(
        [
            "",
            "The corpus mixes 50-line TOML/YAML/JSON configs, 500–5,000-line Rust/Java/Python/TypeScript/JavaScript sources, 5 MB minified and generated files, deep directory nesting, `.gitignore`d `node_modules/`, `target/`, and `dist/` trees, and binary `.dat` blobs. Ignored files contain the search token, so an ignore-aware tool must skip them to get the correct result.",
            "",
            "## Methodology",
            "",
            "- **Warm startup:** one warm-up run, then ten runs; the median wall-clock time is reported.",
            "- **Search, map, read:** one warm-up run, then the configured number of runs (default three); the median is reported.",
            "- **Peak memory:** `PeakWorkingSetSize` on Windows and `ru_maxrss` from `wait4` on macOS/Linux. Values are per measured process; shell baselines include the shell process.",
            "- **End-to-end commands:** every row includes process startup, traversal, matching, and output formatting. Output is discarded to `/dev/null` (or `NUL`) so the comparison is not dominated by terminal rendering.",
            "- **OS built-ins are not ignore-aware:** `findstr`, PowerShell `Select-String`, and `grep -r` scan `node_modules/`, `target/`, and `dist/` too. The `fastfind --no-ignore` row shows the same file set for a like-for-like throughput comparison.",
            "- **`-a` is an early-exit mode:** it stops at 100 results by default, so its time is not directly comparable to a full-corpus count.",
            "- **Runners vary:** hardware and runner load change between machines; GitHub-hosted runners also share hosts. Treat small differences as noise and compare orders of magnitude, not single-digit percentages.",
            "",
        ]
    )

    for env in summary.get("environments", []):
        lines.extend(render_environment(env))

    legacy = summary.get("legacy")
    if legacy:
        lines.extend(
            [
                "## Previous published run",
                "",
                f"{legacy.get('label', 'Previous benchmark run')} — kept for historical comparison. These numbers use a different corpus and are **not** comparable with the mixed-corpus tables above.",
                "",
            ]
        )
        if legacy.get("runUrl"):
            lines.append(f"Run: {legacy['runUrl']}")
            lines.append("")
        for env in legacy.get("environments", []):
            lines.append(f"### {env.get('label', env.get('os', '?'))}")
            lines.append("")
            lines.append("| Tool | Mode | Time | Comparison |")
            lines.append("| --- | --- | ---: | --- |")
            for row in env.get("rows", []):
                lines.append(
                    f"| {row.get('tool', '?')} | `{row.get('mode', '')}` | {row.get('time', '—')} | {row.get('comparison', '—')} |"
                )
            lines.append("")

    lines.extend(
        [
            "## Reproduce locally",
            "",
            "```bash",
            "# Build the release binary",
            "cargo build --release",
            "",
            "# Full run (Windows, macOS, or Linux)",
            "python3 benches/benchmark.py run --binary target/release/fastfind",
            "",
            "# Quick smoke run while editing the harness",
            "python3 benches/benchmark.py run --binary target/release/fastfind --quick",
            "",
            "# Merge per-OS results and regenerate BENCHMARKS.md + site data",
            "python3 benches/benchmark.py merge --input-dir bench-results",
            "```",
            "",
            "On Windows, use `python` if `python3` is not on `PATH`. The GitHub Actions workflow runs the same commands on `windows-latest`, `macos-latest`, and `ubuntu-latest`, then uploads each OS result as an artifact.",
            "",
            "## Data files",
            "",
            "- `bench-results/<os>.json` — raw per-OS measurements (workflow artifact).",
            "- `site/src/data/benchmarks.json` — merged summary consumed by the documentation site.",
            "- `BENCHMARKS.md` — this report, rendered from the same summary.",
            "",
        ]
    )
    return "\n".join(lines)


def cmd_merge(args: argparse.Namespace) -> int:
    input_dir = Path(args.input_dir).resolve()
    if not input_dir.exists():
        raise SystemExit(f"input directory does not exist: {input_dir}")

    results: list[dict[str, Any]] = []
    for path in sorted(input_dir.glob("*.json")):
        if path.name in {"summary.json"}:
            continue
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            print(f"Skipping {path}: {error}", file=sys.stderr)
            continue
        if isinstance(data, dict) and "os" in data and "environment" in data:
            results.append(data)
    if not results:
        raise SystemExit(f"no per-OS benchmark JSON files found in {input_dir}")

    summary = summarize(results, legacy=load_legacy())
    markdown = render_markdown(summary)

    markdown_path = Path(args.markdown).resolve()
    write_text(markdown_path, markdown)
    print(f"Wrote {markdown_path}", file=sys.stderr)

    site_data_path = Path(args.site_data).resolve()
    write_text(site_data_path, json.dumps(summary, indent=2) + "\n")
    print(f"Wrote {site_data_path}", file=sys.stderr)

    summary_path = input_dir / "summary.json"
    write_text(summary_path, json.dumps(summary, indent=2) + "\n")
    print(f"Wrote {summary_path}", file=sys.stderr)
    return 0


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)

    run = subparsers.add_parser("run", help="Generate the corpus and benchmark the host OS")
    run.add_argument("--binary", default="target/release/fastfind", help="Path to the fastfind binary")
    run.add_argument(
        "--corpus-dir",
        default=os.environ.get("FASTFIND_BENCH_CORPUS", "target/bench-corpus"),
        help="Corpus directory (default: target/bench-corpus)",
    )
    run.add_argument(
        "--output-dir",
        default="bench-results",
        help="Directory for per-OS JSON and Markdown results",
    )
    run.add_argument("--runs", type=int, default=3, help="Timed runs per search/map/read case")
    run.add_argument("--startup-runs", type=int, default=10, help="Timed runs for startup")
    run.add_argument("--timeout", type=int, default=600, help="Per-command timeout in seconds")
    run.add_argument("--quick", action="store_true", help="Generate a small corpus for smoke testing")
    run.add_argument(
        "--source-files-per-language",
        type=int,
        default=0,
        help="Override the source file count per language",
    )
    run.add_argument("--skip-generate", action="store_true", help="Reuse an existing corpus")
    run.add_argument("--force-generate", action="store_true", help="Regenerate the corpus")
    run.add_argument("--print-markdown", action="store_true", help="Print the per-OS Markdown report")
    run.set_defaults(func=cmd_run)

    merge = subparsers.add_parser("merge", help="Merge per-OS JSON results and regenerate reports")
    merge.add_argument("--input-dir", default="bench-results", help="Directory containing per-OS JSON files")
    merge.add_argument("--markdown", default="BENCHMARKS.md", help="Markdown report path")
    merge.add_argument(
        "--site-data",
        default="site/src/data/benchmarks.json",
        help="Site JSON summary path",
    )
    merge.set_defaults(func=cmd_merge)

    return parser


def main(argv: Sequence[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
