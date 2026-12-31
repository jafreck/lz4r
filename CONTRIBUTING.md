# Contributing to `lz4r`

Thank you for your interest in contributing to `lz4r`.

## Prerequisites

- **Rust** `>= 1.85` (2021 edition, with `rustfmt` and `clippy`)
- No C compiler or system `liblz4` installation is required for normal builds or tests.

## Engineering Standards

- **Bit-for-bit parity:** Compressed output must remain bit-for-bit identical to upstream [LZ4 1.10.0](https://github.com/lz4/lz4) across block, HC, and frame modes.
- **Confined `unsafe`:** Keep `unsafe` restricted to low-level hot paths in `src/block/`, `src/hc/`, and `src/abi.rs`. Every `unsafe` block must carry a `// SAFETY:` comment, and every `pub unsafe fn` must document a `# Safety` section.
- **Zero warnings:** All changes must pass `rustfmt`, `clippy -D warnings`, `cargo test`, and `rustdoc -D warnings`.

## Local Verification

Run the same checks enforced by CI before opening a pull request:

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked
cargo package --locked
```

If you have [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) installed, also run:

```sh
cargo deny check
```

To run the optional fuzz targets (requires nightly Rust and `cargo-fuzz`):

```sh
./scripts/fuzz_ci.sh
```

## Pull Request Process

1. Branch from `main` with a focused change and matching tests.
2. Ensure all CI checks (`Format`, `MSRV`, `Check & Test`, `Feature Combinations`, `Supply Chain Audit`, `Cargo Package`) pass.
3. Open a pull request describing the motivation, LZ4 1.10.0 parity impact, and verification performed.
