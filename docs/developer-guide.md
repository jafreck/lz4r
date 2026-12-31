# Developer Guide: lz4r

**Source**: LZ4 v1.10.0 (C)
**Target**: Rust (MSRV 1.85, edition 2021)
**Package**: `lz4r` (library crate `lz4`, binary `lz4`)

---

## Prerequisites

| Tool | Version | Purpose |
|------|---------|---------|
| Rust toolchain | stable ≥ 1.85 | Compilation |
| Cargo | (bundled with Rust) | Build, test, dependency management |
| `rustup` | any | Toolchain management |

Install Rust: https://rustup.rs

No C compiler or system LZ4 library is required — this is a pure-Rust implementation.

---

## Getting Started

### Clone

```bash
git clone https://github.com/jafreck/lz4r.git
cd lz4r
```

### Build

```bash
cargo build --locked
```

For an optimized release build with multithreading and recursive directory support:
```bash
cargo build --release --locked --features multithread,recursive
```

### Run Tests

```bash
cargo test --all-features --locked
```

Expected output: **2,642 tests pass** across unit, integration, e2e, and doctest suites, 0 failures.

### Lint & Docs

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked
cargo package --locked
```

---

## Project Layout

```
lz4r/
├── Cargo.toml          # Package manifest (crate `lz4r`, lib/bin `lz4`)
├── Cargo.lock          # Locked dependency versions
├── build.rs            # Platform sparse-file detection
├── src/
│   ├── lib.rs          # Crate root — public re-exports and doctest
│   ├── main.rs         # `lz4` CLI binary entry point
│   ├── abi.rs          # Optional C-ABI exports (--features c-abi)
│   ├── block/          # Core block compression/decompression
│   ├── hc/             # High-compression codec (levels 1–12)
│   ├── frame/          # LZ4 Frame format
│   ├── file.rs         # Streaming Read/Write file wrapper
│   ├── io/             # File-level compression/decompression engine
│   ├── cli/            # CLI argument parsing, aliases, help
│   ├── bench/          # In-binary benchmarking engine
│   ├── util/           # File status, sizing, directory traversal
│   └── xxhash.rs       # xxhash-rust crate wrapper
├── benches/            # Criterion microbenchmarks
├── e2e/                # End-to-end and C-interop test suites
├── fuzz/               # cargo-fuzz targets (nightly)
├── tests/              # Subsystem unit & integration test suites
└── docs/               # Architecture, API, benchmark, and migration docs
```

---

## Dependencies

Core codec hashing uses `xxhash-rust` (pure-Rust XXH32/XXH64). The CLI and multi-threaded I/O layers use standard Rust ecosystem crates (`rayon`, `crossbeam-channel`, `walkdir`, `nix`, `anyhow`, `libc`, optional `num_cpus`, plus `winapi` on Windows).

### Updating Dependencies

```bash
cargo update
```

Dependency versions are locked in `Cargo.lock` and verified with `cargo deny check` (`deny.toml`).

---

## Using the Crate

### As a Library

Add to your `Cargo.toml` (or run `cargo add lz4r`):
```toml
[dependencies]
lz4r = "0.1"
```

Note that the library target is named `lz4`, so import items with `use lz4::...;`.

### One-Shot Block Compression

```rust
use lz4::{lz4_compress_default, lz4_decompress_safe, compress_bound};

fn compress_example(data: &[u8]) -> Vec<u8> {
    let max_size = compress_bound(data.len() as i32) as usize;
    let mut compressed = vec![0u8; max_size];
    let n = lz4_compress_default(data, &mut compressed).expect("compression failed");
    compressed.truncate(n);
    compressed
}

fn decompress_example(compressed: &[u8], original_size: usize) -> Vec<u8> {
    let mut output = vec![0u8; original_size];
    let n = lz4_decompress_safe(compressed, &mut output).expect("decompression failed");
    output.truncate(n);
    output
}
```

### Streaming Block Compression

```rust
use lz4::{Lz4Stream, compress_bound};

let mut stream = lz4::Lz4Stream::create();
for block in input_blocks {
    let bound = compress_bound(block.len() as i32) as usize;
    let mut out = vec![0u8; bound];
    let n = stream.compress_fast_continue(block, &mut out, 1)
        .expect("streaming compress failed");
    // send/store out[..n]
}
```

### Frame Compression (one-shot)

```rust
use lz4::frame::compress::{lz4f_compress_frame, lz4f_compress_bound};

let bound = lz4f_compress_bound(data.len(), None);
let mut frame = vec![0u8; bound];
let n = lz4f_compress_frame(&mut frame, data, None)?;
frame.truncate(n);
```

### Frame Decompression

```rust
use lz4::frame::decompress::{lz4f_create_decompression_context, lz4f_decompress, lz4f_free_decompression_context};
use lz4::frame::types::LZ4F_VERSION;

let mut ctx = lz4f_create_decompression_context(LZ4F_VERSION)?;
let mut output = vec![0u8; 4 * 1024 * 1024];
let (src_consumed, dst_written) = lz4f_decompress(&mut ctx, &mut output, &frame, None)?;
output.truncate(dst_written);
lz4f_free_decompression_context(ctx);
```

### File I/O (streaming)

```rust
use std::io::{Read, Write};
use lz4::file::{Lz4ReadFile, Lz4WriteFile};

// Compress to a file
let file = std::fs::File::create("output.lz4")?;
let mut writer = Lz4WriteFile::open(file, None)?;
writer.write_all(data)?;
let inner_file = writer.close()?;  // finalizes frame

// Decompress from a file
let file = std::fs::File::open("output.lz4")?;
let mut reader = Lz4ReadFile::open(file)?;
let mut decompressed = Vec::new();
reader.read_to_end(&mut decompressed)?;
```

---

## Testing

### Test Organization

Tests are grouped by subsystem under `tests/` (`block`, `hc`, `frame`, `file_api`, `io`, `cli`, `bench`, `util`, `xxhash`, `lorem`, `timefn`, `threadpool`, `platform_config`, `lib_api`, `crate_setup`) plus 11 end-to-end suites under `e2e/` (including C interop and CLI integration).

### Running a Specific Test Suite

```bash
cargo test --test block --all-features --locked
cargo test --test e2e_cli_integration --all-features --locked
```

### Running Tests with Output

```bash
cargo test --all-features --locked -- --nocapture
```

---

## Development Workflow

### Modifying a Module

1. Edit the relevant `src/` file.
2. Run `cargo fmt --all --check`.
3. Run `cargo clippy --all-targets --all-features --locked -- -D warnings`.
4. Run `cargo test --all-features --locked`.
5. Run `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked`.

### Adding a Function

All public functions should:
1. Be declared `pub` in the appropriate module.
2. Have a Rustdoc comment (`///`) describing parameters, return value, and `# Safety` (if `unsafe`).
3. Be re-exported from `src/lib.rs` if they are top-level API items.
4. Have matching unit or integration tests.

### Unsafe Code

All `unsafe` blocks **must** include a `// SAFETY:` comment explaining the invariant that makes the operation safe. The `decompress_core.rs` module is especially safety-critical — all C-side bounds checks must be preserved.

---

## Build Outputs

| Build mode | Output |
|-----------|--------|
| `cargo build` | `target/debug/liblz4.rlib`, `target/debug/liblz4.a`, `target/debug/lz4` |
| `cargo build --release --features c-abi` | `target/release/liblz4.rlib`, `target/release/liblz4.a` (with C-ABI exports), `target/release/lz4` |

The crate-type `["rlib", "staticlib"]` supports both native Rust consumers and C/C++ static linking via `--features c-abi`.

---

## Configuration

The library does not use any environment variables or configuration files at runtime. All tuning is done at compile time via Rust constants in `src/block/types.rs` and `src/hc/types.rs`.

To change hash table size or other parameters, edit the relevant constants and rebuild.

---

## See Also

- [Architecture Guide](./architecture-guide.md)
- [API Reference](./api-reference.md)
- [Migration Summary](./migration-summary.md)
- [Known Issues](./known-issues.md)
