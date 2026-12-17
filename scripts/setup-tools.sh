#!/usr/bin/env bash
# Installs the Rust toolchain from rust-toolchain.toml and the cargo tools the checks run.
set -eu
cd "$(dirname "$0")/.."

# Running cargo makes rustup install the pinned toolchain and its components.
cargo --version
command -v cargo-deny >/dev/null 2>&1 || cargo install cargo-deny --locked
command -v cargo-nextest >/dev/null 2>&1 || cargo install cargo-nextest --locked
command -v foldercheck >/dev/null 2>&1 || cargo install foldercheck --version 0.1.1 --locked
