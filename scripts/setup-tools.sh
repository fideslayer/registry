#!/usr/bin/env bash
# Installs the Rust toolchain from rust-toolchain.toml and the cargo tools the checks run.
# A tool already at its pinned version is skipped. On Linux x86_64, cargo-deny and cargo-nextest
# come from their release archives, checked against the pinned sha256. Other systems build with cargo.
set -eu
cd "$(dirname "$0")/.."

DENY_VERSION=0.22.3
DENY_SHA256=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c
NEXTEST_VERSION=0.9.154
NEXTEST_SHA256=4168dffaa1d41dd9490c7027e4f59fe654d0a139cebcc96bf418d42c7c4b0e31
FOLDERCHECK_VERSION=0.1.1

# Running cargo makes rustup install the pinned toolchain and its components.
cargo --version

# True when the tool on PATH reports the pinned version. -w stops 0.9.15 matching 0.9.154.
at_version() {
  command -v "$1" >/dev/null 2>&1 && "$1" --version 2>/dev/null | grep -Fqw "$2"
}

# Downloads a release archive, checks its sha256 and installs the named binary into cargo's bin dir.
install_release() { # binary, url, sha256
  local tmp
  tmp=$(mktemp -d)
  curl -fsSL --retry 3 -o "$tmp/archive.tar.gz" "$2"
  echo "$3  $tmp/archive.tar.gz" | sha256sum -c - >/dev/null
  tar -xzf "$tmp/archive.tar.gz" -C "$tmp"
  mkdir -p "${CARGO_HOME:-$HOME/.cargo}/bin"
  install -m 0755 "$(find "$tmp" -type f -name "$1" | head -n 1)" "${CARGO_HOME:-$HOME/.cargo}/bin/$1"
  rm -rf "$tmp"
}

if ! at_version cargo-deny "$DENY_VERSION"; then
  if [ "$(uname -sm)" = "Linux x86_64" ]; then
    install_release cargo-deny \
      "https://github.com/EmbarkStudios/cargo-deny/releases/download/$DENY_VERSION/cargo-deny-$DENY_VERSION-x86_64-unknown-linux-musl.tar.gz" \
      "$DENY_SHA256"
  else
    cargo install cargo-deny --version "$DENY_VERSION" --locked
  fi
fi

if ! at_version cargo-nextest "$NEXTEST_VERSION"; then
  if [ "$(uname -sm)" = "Linux x86_64" ]; then
    install_release cargo-nextest \
      "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$NEXTEST_VERSION/cargo-nextest-$NEXTEST_VERSION-x86_64-unknown-linux-gnu.tar.gz" \
      "$NEXTEST_SHA256"
  else
    cargo install cargo-nextest --version "$NEXTEST_VERSION" --locked
  fi
fi

# tupe12334/foldercheck publishes no release binaries (v0.1.1 has no assets), so it builds with cargo.
if ! at_version foldercheck "$FOLDERCHECK_VERSION"; then
  cargo install foldercheck --version "$FOLDERCHECK_VERSION" --locked
fi
