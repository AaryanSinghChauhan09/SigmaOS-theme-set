# SigmaOS-theme-set Wiki

## Overview
`SigmaOS-theme-set` is the native Rust `.theme` parser, validator, and CSS/environment palette generator for SigmaOS desktop and web surfaces.

## Build & Test (AAA)
```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```
