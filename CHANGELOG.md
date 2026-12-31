# Changelog

All notable changes to `lz4r` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Crate versions (`lz4::crate_version()`) follow independent SemVer decoupled from
upstream LZ4 reference versions (`lz4::version_string()` / `LZ4_VERSION_STRING`).

## [Unreleased]

## [0.1.0] - Unreleased

Tracks upstream **[LZ4 `v1.10.0`](https://github.com/lz4/lz4/releases/tag/v1.10.0)** (`ebb370ca8`) and supersedes the initial `1.10.0` crates.io publication that shadowed the upstream LZ4 version number.

### Added
- Independent SemVer crate versioning (`0.1.0`) with `lz4::CRATE_VERSION` / `lz4::crate_version()`, `[package.metadata.lz4] upstream-version = "1.10.0"`, and CLI `--version` output reporting both upstream LZ4 (`1.10.0`) and `lz4r` crate versions.
- Full `LICENSE` (GPL-2.0-only), upstream attribution `NOTICE`, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, `deny.toml`, and GitHub issue templates.
- Crate-root quickstart doctest covering raw block and streaming frame I/O APIs.
- MSRV (`1.85`) declaration in `Cargo.toml` and CI verification job.
- Unified tag-driven `release.yml` workflow with crates.io Trusted Publishing, multi-platform `lz4` CLI binary archives (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`), SHA-256 checksums, and GitHub build provenance attestations.
- `cargo-deny` supply-chain audit and `cargo package --locked` checks in CI.

### Changed
- Streamlined `README.md` with verified Rust library and `lz4` CLI quickstarts, migration provenance, and `lzbench` throughput summary.
- Resolved all Clippy warnings (`-D warnings`) across library, binary, tests, benches, and e2e targets, and all Rustdoc warnings (`RUSTDOCFLAGS="-D warnings"`).
- Upgraded GitHub Actions workflows (`actions/checkout@v7`, `codecov/codecov-action@v7`) and removed the duplicate `publish` job from `ci.yml`.
- Updated `Cargo.toml` metadata, removed unused `clap` dependency, replaced deprecated `filetime` calls with `std::fs::File::set_times`, gated `num_cpus` behind `multithread`, tightened package exclusions, and fixed `fuzz/Cargo.toml` package reference (`lz4r`).
- Refreshed `docs/` to reflect the current repository layout, independent crate versioning, CLI programs, and test suite.

### Fixed
- Manual `Default` implementation for `CustomMem` so the crate compiles cleanly on MSRV Rust `1.85`.
- Fixed `fuzz/Cargo.toml` referencing the obsolete `lz4-programs` package name instead of `lz4r`.

## [1.10.0] - 2026-02-23

Initial publication (version shadowed upstream LZ4 `1.10.0`; superseded by independent `0.1.x` SemVer starting at `0.1.0`).

### Added
- Pure-Rust port of upstream C [LZ4 v1.10.0](https://github.com/lz4/lz4/releases/tag/v1.10.0) library (`block`, `hc`, `frame`, `file`) and CLI programs (`lz4`, `unlz4`, `lz4cat`, `lz4c`).
- Bit-for-bit identical compressed output verified against reference C LZ4 across all compression modes and levels.
- Optional Cargo features: `multithread`, `recursive`, `realtime-priority`, and `c-abi` (`staticlib` exporting `LZ4_compress_default`, `LZ4_compress_fast`, `LZ4_decompress_safe`, and `LZ4_compress_HC`).
- Comprehensive unit, integration, e2e, and C interop test suites, Criterion microbenchmarks, `cargo-fuzz` targets, and `lzbench` Rust-vs-C benchmark results.

[Unreleased]: https://github.com/jafreck/lz4r/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/jafreck/lz4r/releases/tag/v0.1.0
[1.10.0]: https://github.com/jafreck/lz4r/releases/tag/v1.10.0
