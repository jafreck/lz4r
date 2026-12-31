## Summary

<!-- Describe what changed and why. -->

## LZ4 Parity Impact

<!-- Note any impact on LZ4 1.10.0 block/HC/frame wire format, CLI behavior, or C-ABI exports. -->

## Checklist

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked`
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked`
- [ ] `cargo package --locked`
