# lz4r

[![Crates.io](https://img.shields.io/crates/v/lz4r.svg)](https://crates.io/crates/lz4r)
[![docs.rs](https://docs.rs/lz4r/badge.svg)](https://docs.rs/lz4r)
[![CI](https://github.com/jafreck/lz4r/actions/workflows/ci.yml/badge.svg)](https://github.com/jafreck/lz4r/actions/workflows/ci.yml)
[![Release](https://github.com/jafreck/lz4r/actions/workflows/release.yml/badge.svg)](https://github.com/jafreck/lz4r/actions/workflows/release.yml)
[![codecov](https://codecov.io/gh/jafreck/lz4r/branch/main/graph/badge.svg)](https://codecov.io/gh/jafreck/lz4r)
[![LZ4: 1.10.0](https://img.shields.io/badge/LZ4-1.10.0-orange.svg)](https://github.com/lz4/lz4/releases/tag/v1.10.0)
[![MSRV 1.85+](https://img.shields.io/badge/rustc-1.85+-orange.svg)](Cargo.toml)
[![License: GPL-2.0-only](https://img.shields.io/badge/license-GPL--2.0--only-blue.svg)](LICENSE)

A pure-Rust port of **[LZ4 1.10.0](https://github.com/lz4/lz4)** — providing the full LZ4 compression library (block, high-compression, streaming frame format, file I/O, and optional C-ABI staticlib) alongside a drop-in `lz4` CLI binary, with no C toolchain or system `liblz4` dependency.

- **Bit-for-bit C parity:** Produces byte-identical compressed output to reference C LZ4 1.10.0 across all compression modes (`lz4`, `lz4hc` levels 1–12) and frame configurations.
- **Complete library surface:** Includes raw block (`compress_default`, `compress_fast`, `decompress_safe`, streaming `Lz4Stream`), high-compression (`hc`), streaming LZ4 Frame (`LZ4F` with checksums, dictionaries, and legacy streams), and `std::io::{Read, Write}` wrappers (`Lz4ReadFile`, `Lz4WriteFile`).
- **Drop-in `lz4` CLI:** Ships the `lz4` command-line utility (with `unlz4`, `lz4cat`, and `lz4c` alias detection, benchmarking, frame listing, and optional `multithread` / `recursive` features).
- **Optional C-ABI staticlib:** Enabling `--features c-abi` exports `LZ4_compress_default`, `LZ4_compress_fast`, `LZ4_decompress_safe`, and `LZ4_compress_HC` as `liblz4.a` for drop-in linking with C/C++ consumers such as `lzbench`.

## Quickstart

Requires Rust `>= 1.85` (2021 edition).

### Library Usage

Add `lz4r` to your project (note: the Cargo package is `lz4r` and the Rust library crate name is `lz4`):

```sh
cargo add lz4r
```

```rust
use std::io::{Cursor, Read, Write};
use lz4::block::{compress_bound, compress_default, decompress_safe};
use lz4::file::{Lz4ReadFile, Lz4WriteFile};
use lz4::frame::{ContentChecksum, FrameInfo, Preferences};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = b"hello world hello world hello world";

    // 1. Raw LZ4 block compression & decompression
    let mut compressed = vec![0u8; compress_bound(input.len() as i32) as usize];
    let n = compress_default(input, &mut compressed).unwrap();
    compressed.truncate(n);

    let mut decoded = vec![0u8; input.len()];
    let decoded_len = decompress_safe(&compressed, &mut decoded).unwrap();
    assert_eq!(&decoded[..decoded_len], input);

    // 2. Streaming LZ4 frame I/O (HC level 9 + content checksum)
    let prefs = Preferences {
        compression_level: 9,
        frame_info: FrameInfo {
            content_checksum_flag: ContentChecksum::Enabled,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut writer = Lz4WriteFile::open(Vec::new(), Some(&prefs))?;
    writer.write_all(input)?;
    let frame_bytes = writer.finish()?;

    let mut reader = Lz4ReadFile::open(Cursor::new(&frame_bytes))?;
    let mut roundtrip = Vec::new();
    reader.read_to_end(&mut roundtrip)?;
    assert_eq!(roundtrip, input);
    Ok(())
}
```

See [docs.rs/lz4r](https://docs.rs/lz4r) and [`docs/api-reference.md`](docs/api-reference.md) for the full API reference.

### CLI Usage

Install from crates.io or build the release binary from source:

```sh
cargo install lz4r --locked --features multithread,recursive
# or build from source:
cargo build --release --locked --features multithread,recursive --bin lz4
```

Run `lz4` directly:

```sh
lz4 --version
lz4 input.txt input.txt.lz4           # compress
lz4 -d input.txt.lz4 restored.txt     # decompress
lz4 -9 input.txt -c | lz4 -d          # high-compression streaming via stdio
lz4 -l input.txt.lz4                  # inspect frame metadata
lz4 -b1 -e9 input.txt                 # benchmark levels 1..9
```

### Cargo Features

| Feature | Description |
| --- | --- |
| `multithread` | Multi-threaded frame compression pipeline (mirrors `LZ4IO_MULTITHREAD`) |
| `recursive` | Recursive directory traversal in the CLI (mirrors `UTIL_ENABLE_RECURSIVE_SEARCH`) |
| `realtime-priority` | Raises process priority during CLI benchmarking (`setpriority`) |
| `c-abi` | Exports `LZ4_compress_default`, `LZ4_compress_fast`, `LZ4_decompress_safe`, and `LZ4_compress_HC` as a C-compatible `staticlib` (`liblz4.a`) |

## Migration Provenance

`lz4r` was ported from upstream C [lz4/lz4](https://github.com/lz4/lz4) `v1.10.0` ([`ebb370ca8`](https://github.com/lz4/lz4/commit/ebb370ca83af193212df4dcbadcc5d87bc0de2f0)) using **[AAMF](https://github.com/jafreck/AAMF)** (Automated Architecture Migration Framework, powered by Claude Sonnet 4.6).

| Metric | Value |
| --- | --- |
| Upstream baseline | [lz4/lz4](https://github.com/lz4/lz4) `v1.10.0` (`ebb370ca8`) |
| Rust codebase | 59 `.rs` files under `src/`, ~26.3k lines (library + CLI + C-ABI shim) |
| Checksum substitution | Vendored `xxhash.c` replaced by `xxhash-rust` (bit-identical XXH32/XXH64) |
| Verification | 2,642 passing tests (unit, integration, e2e, and doctests), 4 `cargo-fuzz` targets, and byte-identical C `lzbench` corpus verification |

See [`docs/migration-summary.md`](docs/migration-summary.md) and [`docs/decision-log.md`](docs/decision-log.md) for the complete module mapping and architectural decisions.

## Benchmarks

Apples-to-apples throughput benchmarks use [inikep/lzbench](https://github.com/inikep/lzbench) (`v2.2.1`) to run both the reference C LZ4 implementation and `lz4r` through the **exact same timing loop**, eliminating harness differences.

`liblz4.a` is built with `RUSTFLAGS="-C panic=abort" cargo build --release --features c-abi` and linked into `lzbench-rust` in place of `lz4.o` and `lz4hc.o`. Measured on an Apple M2 Max (12-core, 64 GB RAM, macOS arm64, Clang 17.0.0) across all 12 files of the Silesia corpus. Compressed output sizes are **100% byte-for-byte identical** across every file and every level.

### Summary (Silesia Corpus — 120 Data Points)

| Codec | Compress Δ vs C | Decompress Δ vs C |
| --- | ---: | ---: |
| `lz4` (fast, default) | −1% to −15% | +5% to −38% |
| `lz4hc -1` | +1% to −4% | +12% to −21% |
| `lz4hc -4` | −14% to −22% | +11% to −26% |
| `lz4hc -8` | −13% to −21% | +10% to −24% |
| `lz4hc -12` | −5% to −9% | +11% to −22% |

Averaged across all 120 data points (5 codecs × 12 files × compress + decompress), `lz4r` is ~10% slower than C (`−9.9%` compress mean, `−9.7%` decompress mean).

<details>
<summary>Per-file <code>lz4</code> default throughput (MB/s) on Silesia</summary>

| File | C compress | Rust compress | Δ | C decomp | Rust decomp | Δ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `webster` | 623 | 588 | −6% | 4,258 | 3,730 | −12% |
| `mozilla` | 906 | 819 | −10% | 4,943 | 4,114 | −17% |
| `mr` | 882 | 823 | −7% | 4,917 | 4,610 | −6% |
| `dickens` | 554 | 515 | −7% | 4,050 | 4,258 | +5% |
| `x-ray` | 2,718 | 2,339 | −14% | 18,083 | 14,872 | −18% |
| `ooffice` | 838 | 751 | −10% | 4,465 | 3,620 | −19% |
| `xml` | 1,131 | 1,119 | −1% | 5,240 | 4,251 | −19% |
| `samba` | 872 | 857 | −2% | 5,185 | 4,594 | −11% |
| `nci` | 1,440 | 1,413 | −2% | 7,051 | 5,550 | −21% |
| `sao` | 948 | 810 | −15% | 6,988 | 4,310 | −38% |
| `reymont` | 498 | 481 | −3% | 3,561 | 3,744 | +5% |
| `osdb` | 864 | 810 | −6% | 4,792 | 3,794 | −21% |

</details>

See [`docs/benchmark-results.md`](docs/benchmark-results.md) for all five codec tables, byte-identity verification, and `lzbench` build steps. To run the in-crate Criterion microbenchmarks locally:

```sh
cargo bench --locked
```

## Documentation

- [`CONTRIBUTING.md`](CONTRIBUTING.md) — local verification checks and pull request guidelines
- [`docs/architecture-guide.md`](docs/architecture-guide.md) — module structure, layer diagram, and design rationale
- [`docs/api-reference.md`](docs/api-reference.md) — public API surface, types, and error codes
- [`docs/developer-guide.md`](docs/developer-guide.md) — build, test, fuzz, and development workflow
- [`docs/benchmark-results.md`](docs/benchmark-results.md) — full `lzbench` Rust-vs-C throughput tables and methodology
- [`docs/migration-summary.md`](docs/migration-summary.md) & [`docs/decision-log.md`](docs/decision-log.md) — migration provenance and architectural decisions
- [`docs/known-issues.md`](docs/known-issues.md) — intentional feature differences from C LZ4

## License

Licensed under the **GNU General Public License v2.0 only** (`GPL-2.0-only`), matching the [upstream LZ4 CLI programs](https://github.com/lz4/lz4) (the upstream LZ4 library portions are `BSD-2-Clause`). See [LICENSE](LICENSE) for the full text and [NOTICE](NOTICE) for upstream LZ4 copyright attributions.
