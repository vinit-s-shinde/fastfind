# fastfind Benchmarks

Head-to-head benchmarks run on clean GitHub Actions runners (`windows-latest` and `macos-latest`) against a **100,000+ file complex corpus**:
- **50,000** multi-language source files (`.rs`, `.java`, `.py`, `.ts`, 200 lines each)
- **50,000** `.gitignore`-excluded `node_modules` files (200 lines each)
- **10** large ~2 MB source files (exercising `memmap2` zero-copy scanning)
- **20** binary `.dat` files (verifying clean binary skipping)

Workflow: [`.github/workflows/benchmark.yml`](.github/workflows/benchmark.yml) · Run: [#49346418353](https://github.com/vinit-s-shinde/fastfind/actions/runs/49346418353)

---

## Windows (`windows-latest`)

| Tool | Mode | Time (ms) | Comparison vs `fastfind` |
| --- | --- | ---: | --- |
| **fastfind** | `-c -F` (count, literal) | **3,028.32 ms** | **1.0x (baseline)** |
| **fastfind** | `-c` (complex regex) | **2,769.53 ms** | — |
| **fastfind** | `-c -e rs -F` (ext filter) | **484.49 ms** | **6.3x faster** (filtered) |
| **fastfind** | `-a -F` (agent, capped 100) | **11.82 ms** | **3,827x faster** than `findstr` |
| PowerShell | `Get-ChildItem \| Select-String` | 16,856.22 ms | **5.6x slower** |
| `findstr` | `/S /N /C` | 45,237.65 ms | **14.9x slower** |

---

## macOS (`macos-latest`)

| Tool | Mode | Time (ms) | Comparison vs `fastfind` |
| --- | --- | ---: | --- |
| **fastfind** | `-c -F` (count, literal) | **8,183.21 ms** | **1.0x (baseline)** |
| **fastfind** | `-c` (complex regex) | **6,345.14 ms** | — |
| **fastfind** | `-c -e rs -F` (ext filter) | **551.93 ms** | **14.8x faster** (filtered) |
| **fastfind** | `-a -F` (agent, capped 100) | **10.94 ms** | **1,307x faster** than `grep -rnF` |
| `grep` | `-rnF` (literal) | 14,308.33 ms | **1.7x slower** |
| `grep` | `-rnE` (regex) | 28,431.99 ms | **4.5x slower** (vs regex) |

---

## Running Micro-Benchmarks Locally

```powershell
cargo bench
```
