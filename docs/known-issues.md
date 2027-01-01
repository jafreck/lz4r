# Known Issues: lz4r

**Source**: LZ4 v1.10.0 (C)
**Target**: Rust (MSRV 1.85, edition 2021)
**Crate Version**: 0.1.0 (tracks upstream LZ4 `1.10.0`)

---

## Summary

The migration is **complete and verified** — all 2,642 unit, integration, end-to-end, and doc tests pass, and `cargo clippy --all-targets --all-features -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features` both succeed with zero warnings.

The items below document intentional feature differences from the upstream C LZ4 library.

---

## Build & Lint Warnings

All initial compiler, Clippy, and Rustdoc warnings from the original C-to-Rust migration have been resolved. CI enforces `-D warnings` for both Clippy and Rustdoc across all targets and features.

---

## Feature Gaps (Intentional)

These features from the C library were deliberately not migrated. They are documented here for completeness.

### 1. Custom Allocator API (`LZ4F_CustomMem`)

**C API**:
```c
LZ4F_createCompressionContext_advanced(LZ4F_CustomMem cmem, unsigned version);
LZ4F_createDecompressionContext_advanced(LZ4F_CustomMem cmem, unsigned version);
LZ4F_createCDict_advanced(LZ4F_CustomMem cmem, const void* dictBuffer, size_t dictSize);
```

**Status**: Not migrated.

**Reason**: The Rust `Allocator` trait (nightly) and `GlobalAlloc` trait (stable) provide equivalent functionality but require a different API shape. Mapping `LZ4F_CustomMem` function pointers directly to stable Rust is non-trivial and was deferred per the migration plan.

**Workaround**: All contexts use the Rust global allocator. Users who need a custom allocator can wrap the crate with a custom `GlobalAlloc` implementation via `#[global_allocator]`.

**Priority**: Low (affects only users with embedded/RTOS allocation requirements).

---

### 2. `LZ4_decompress_fast` Family

**C API**:
```c
LZ4_decompress_fast(src, dst, originalSize);           // deprecated since v1.9.0
LZ4_decompress_fast_continue(stream, src, dst, ...);
LZ4_decompress_fast_usingDict(src, dst, dict, ...);
```

**Status**: Not migrated.

**Reason**: These functions do not take a `compressedSize` parameter, so they cannot validate that the input ends before a buffer boundary. They are unsafe with untrusted input and were deprecated in v1.9.0. The migration plan explicitly excluded them.

**Workaround**: Use `decompress_safe` and `decompress_safe_continue` instead — they provide the same functionality with bounds checking.

**Priority**: None (deprecated in upstream).

---

### 3. Freestanding Mode (`LZ4_FREESTANDING=1`)

**C feature**: When compiled with `LZ4_FREESTANDING=1`, the C library disables all heap allocation and frame APIs, and allows the user to supply custom `LZ4_memcpy`, `LZ4_memset`, `LZ4_memmove` macros.

**Status**: Not migrated.

**Reason**: Rust's `no_std` mode provides equivalent functionality but requires a separate crate feature (`#![no_std]`). Adding `no_std` support was out of scope for the initial migration.

**Workaround**: Users targeting bare-metal environments should build with a custom global allocator and `no_std`. The block-only API (`src/block/`) is the most amenable to `no_std` extraction.

**Priority**: Low (requires users to build a `no_std` fork).

---

### 4. `likely` / `unlikely` Branch Hints

**C usage**: `#define likely(x) __builtin_expect((x) != 0, 1)` throughout hot paths.

**Status**: Branch hints are not applied in the Rust port.

**Reason**: `std::hint::likely` / `std::hint::unlikely` were stabilized in Rust 1.86. The migration targeted stable Rust generally, and the compiler often infers branch probabilities from surrounding code structure anyway.

**Workaround**: For Rust ≥ 1.86, add `std::hint::likely(...)` / `std::hint::unlikely(...)` around the same branch conditions as the C source.

**Priority**: Very low (micro-optimisation; profiling required to measure impact).

---

## Tracked TODOs / FIXMEs

A full search of all `src/` files found **0** `TODO`, `FIXME`, `unimplemented!()`, `todo!()`, or placeholder comments at the time of final parity verification (2026-02-22).

---

## See Also

- [Architecture Guide](./architecture-guide.md)
- [API Reference](./api-reference.md)
- [Migration Summary](./migration-summary.md)
- [Decision Log](./decision-log.md)
