# Security Policy

## Supported Versions

| Version | Upstream LZ4 Target | Supported |
| --- | --- | --- |
| `0.1.x` | `1.10.0` | Yes |

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for suspected security vulnerabilities (such as out-of-bounds memory access, decompression panics/DoS, or unbounded allocations on untrusted input).

Instead, report vulnerabilities privately via [GitHub Security Advisories](https://github.com/jafreck/lz4r/security/advisories/new). Include:

- A minimal reproducer (e.g., raw block/frame bytes, API call, or CLI invocation)
- The affected `lz4r` version and target platform
- Expected vs. observed behavior

You can expect an acknowledgment within 5 business days and a coordinated fix and release once confirmed.

## Security Scope

`lz4r` confines `unsafe` code to performance-critical raw-pointer routines in `src/block/`, `src/hc/`, and the optional `src/abi.rs` C-ABI shim, while keeping public Rust APIs bounds-checked. Security-sensitive surfaces include:

- Raw block decompression (`src/block/decompress_core.rs`, `src/block/decompress_api.rs`) on untrusted compressed buffers
- Frame header, block-size, and checksum parsing (`src/frame/header.rs`, `src/frame/decompress.rs`)
- Legacy format and file I/O dispatch (`src/io/`, `src/file.rs`)
- Optional C-ABI raw-pointer entry points (`--features c-abi`, `src/abi.rs`)

Continuous fuzzing targets for arbitrary block and frame decompression live under `fuzz/`.
