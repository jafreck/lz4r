#![allow(clippy::field_reassign_with_default)]

#[path = "io/api.rs"]
mod api;
#[path = "io/compress_frame.rs"]
mod compress_frame;
#[path = "io/compress_legacy.rs"]
mod compress_legacy;
#[path = "io/compress_mt.rs"]
mod compress_mt;
#[path = "io/decompress_dispatch.rs"]
mod decompress_dispatch;
#[path = "io/decompress_frame.rs"]
mod decompress_frame;
#[path = "io/decompress_legacy.rs"]
mod decompress_legacy;
#[path = "io/decompress_resources.rs"]
mod decompress_resources;
#[path = "io/file_info.rs"]
mod file_info;
#[path = "io/file_io.rs"]
mod file_io;
#[path = "io/prefs.rs"]
mod prefs;
#[path = "io/sparse.rs"]
mod sparse;
