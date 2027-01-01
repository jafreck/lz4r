//! Pure-Rust port of [LZ4 1.10.0](https://github.com/lz4/lz4) — providing the
//! block, high-compression (HC), streaming frame, and file I/O APIs alongside a
//! drop-in `lz4` CLI binary.
//!
//! Compressed output is bit-for-bit identical to the reference C implementation
//! across all compression modes and levels.
//!
//! # Quickstart
//!
//! ```rust
//! use std::io::{Cursor, Read, Write};
//! use lz4::block::{compress_bound, compress_default, decompress_safe};
//! use lz4::file::{Lz4ReadFile, Lz4WriteFile};
//! use lz4::frame::{FrameInfo, Preferences, ContentChecksum};
//!
//! // 1. Raw block compression & decompression
//! let input = b"hello world hello world hello world";
//! let mut compressed = vec![0u8; compress_bound(input.len() as i32) as usize];
//! let n = compress_default(input, &mut compressed).unwrap();
//! compressed.truncate(n);
//!
//! let mut decoded = vec![0u8; input.len()];
//! let decoded_len = decompress_safe(&compressed, &mut decoded).unwrap();
//! assert_eq!(&decoded[..decoded_len], input);
//!
//! // 2. Streaming LZ4 frame I/O (with HC compression level & content checksum)
//! let prefs = Preferences {
//!     compression_level: 9,
//!     frame_info: FrameInfo {
//!         content_checksum_flag: ContentChecksum::Enabled,
//!         ..Default::default()
//!     },
//!     ..Default::default()
//! };
//! let mut writer = Lz4WriteFile::open(Vec::new(), Some(&prefs)).unwrap();
//! writer.write_all(input).unwrap();
//! let frame_bytes = writer.finish().unwrap();
//!
//! let mut reader = Lz4ReadFile::open(Cursor::new(&frame_bytes)).unwrap();
//! let mut roundtrip = Vec::new();
//! reader.read_to_end(&mut roundtrip).unwrap();
//! assert_eq!(roundtrip, input);
//! ```
//!
//! # Crate layout
//!
//! | Module       | Contents |
//! |--------------|----------|
//! | [`block`]      | Low-level block compression and decompression (LZ4 spec §§ 1–3). |
//! | [`frame`]      | LZ4 Frame format (magic number, header, content checksum, dictionaries). |
//! | [`hc`]         | High-compression (`lz4hc`) encoder variants (levels 1–12). |
//! | [`mod@file`]   | Streaming `Read`/`Write` wrappers over the Frame API. |
//! | [`io`]         | File-level I/O: compress / decompress single and multiple files. |
//! | [`cli`]        | Command-line argument parsing and dispatch for the `lz4` binary. |
//! | [`mod@bench`]  | Throughput benchmarking infrastructure. |
//! | [`xxhash`]     | XXH32 content-checksum wrapper (`xxhash-rust`). |
//! | [`lorem`]      | Deterministic lorem ipsum generator (benchmark corpus). |
//! | [`timefn`]     | Monotonic high-resolution timer. |
//! | [`threadpool`] | Fixed-size work-stealing thread pool. |
//! | [`config`]     | Compile-time configuration constants. |
//! | [`util`]       | File enumeration and sizing utilities. |

pub mod config;
pub mod lorem;
pub mod timefn;

#[cfg(feature = "c-abi")]
pub mod abi;
pub mod bench;
pub mod block;
pub mod cli;
pub mod file;
pub mod frame;
pub mod hc;
pub mod io;
pub mod threadpool;
pub mod util;
pub mod xxhash;

// ── Crate & upstream LZ4 version constants ───────────────────────────────────

/// Independent SemVer version of the `lz4r` crate (decoupled from upstream LZ4).
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the independent SemVer version string of the `lz4r` crate.
pub const fn crate_version() -> &'static str {
    CRATE_VERSION
}

// Upstream LZ4 reference version constants (mirrors lz4.h lines 131–143).
pub const LZ4_VERSION_MAJOR: u32 = 1;
pub const LZ4_VERSION_MINOR: u32 = 10;
pub const LZ4_VERSION_RELEASE: u32 = 0;
pub const LZ4_VERSION_NUMBER: u32 =
    LZ4_VERSION_MAJOR * 100 * 100 + LZ4_VERSION_MINOR * 100 + LZ4_VERSION_RELEASE;
pub const LZ4_VERSION_STRING: &str = "1.10.0";
/// Git commit hash string injected at build time via the `LZ4_GIT_COMMIT`
/// environment variable.  Empty when the variable is not set.
pub const LZ4_GIT_COMMIT_STRING: &str = "";

/// Returns the upstream LZ4 reference version number (equivalent to `LZ4_versionNumber()`).
pub fn version_number() -> u32 {
    LZ4_VERSION_NUMBER
}

/// Returns the upstream LZ4 reference version string (equivalent to `LZ4_versionString()`).
pub fn version_string() -> &'static str {
    LZ4_VERSION_STRING
}

// ── Distance / inplace constants ──────────────────────────────────────────────
pub const LZ4_DISTANCE_MAX: usize = 65_535;
pub const COMPRESS_INPLACE_MARGIN: usize = LZ4_DISTANCE_MAX + 32;

/// Returns the size in bytes of the internal stream state (LZ4_sizeofState()).
pub fn size_of_state() -> i32 {
    core::mem::size_of::<block::types::StreamStateInternal>() as i32
}

/// Margin required for in-place decompression (lz4.h line 670).
pub fn decompress_inplace_margin(compressed_size: usize) -> usize {
    (compressed_size >> 8) + 32
}

/// Minimum buffer size for in-place decompression (lz4.h line 672).
pub fn decompress_inplace_buffer_size(decompressed_size: usize) -> usize {
    decompressed_size + decompress_inplace_margin(decompressed_size)
}

/// Minimum buffer size for in-place compression (lz4.h line 678).
pub fn compress_inplace_buffer_size(max_compressed_size: usize) -> usize {
    max_compressed_size + COMPRESS_INPLACE_MARGIN
}

// ── Top-level re-exports ──────────────────────────────────────────────────────
pub use block::compress::compress_default as lz4_compress_default;
pub use block::decompress_api::decompress_safe as lz4_decompress_safe;

// Block API — one-shot compression (needed by e2e tests)
pub use block::{
    compress_bound, compress_dest_size, compress_fast, decompress_safe_partial,
    decompress_safe_using_dict, Lz4Error, LZ4_ACCELERATION_DEFAULT, LZ4_ACCELERATION_MAX,
    LZ4_MAX_INPUT_SIZE,
};

// Error types
pub use block::decompress_core::DecompressError;

// Frame API convenience re-exports
pub use frame::{lz4f_compress_frame, lz4f_decompress};
