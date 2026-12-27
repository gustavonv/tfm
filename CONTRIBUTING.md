# Contributing to True / False / Maybe

Design questions and experiment proposals are welcome. [Open an issue](https://github.com/gustavonv/tfm/issues/new/choose) describing the initial conditions, an interaction and two outcomes an observer could distinguish. Use synthetic inputs or cite public data, and keep private information out of public discussions.

## Before sharing code

The [proprietary license](LICENSE) applies. Agree on contribution terms with the maintainer in writing before submitting code, including rights for modification, commercial licensing and transfer to third parties. Only submit material you are authorized to share.

## Local checks for authorized contributors

Use stable Rust with Cargo, rustfmt and Clippy. The project has no third-party crate dependencies.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --doc
cargo run --locked
```

When changing an observer, include a test where the same evidence answers two different questions. When changing an interaction, test what persists after a second interaction. Document any assumptions about precision, thresholds or missing samples.

## Freestanding targets

The library uses `core`. The CLI and examples need a hosted environment. With rustup, the library can be built for both targets below.

```sh
rustup target add aarch64-unknown-none x86_64-unknown-none
cargo build --locked --lib --target aarch64-unknown-none
cargo build --locked --lib --target x86_64-unknown-none
```

These commands build libraries. Boot code, memory layout and device I/O belong to a future platform integration.
