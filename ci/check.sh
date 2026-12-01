#!/usr/bin/env sh
set -eu

# Needs cargo-deny and cargo-machete:
#     cargo install --locked cargo-deny cargo-machete
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items --locked
cargo deny --locked check
cargo deny --locked --manifest-path domain/Cargo.toml \
    --config domain/deny.toml check bans
cargo machete
# The tool checks its own sources.
cargo run --quiet --locked -- playbook
