#!/usr/bin/env bash
# build_cli.sh - Build the kitty-terminal-description command for the installer.
# The sourcing script sets SCRIPT_DIR and TARGET_HOME and provides msg and
# run_as_target. Everything is written below target/, so no sudo is needed.
# shellcheck shell=bash

KTD_BUILT_CLI="$SCRIPT_DIR/target/release/kitty-terminal-description"

# kitty_build_cli - build the command, or reuse the build from this run.
# Parameters: none. Returns: 0 when KTD_BUILT_CLI is ready, 1 after an error message.
kitty_build_cli() {
  [ "${KTD_RUST_BUILT:-}" = 1 ] && [ -x "$KTD_BUILT_CLI" ] && return 0
  local cargo
  cargo="$(PATH="$PATH:$TARGET_HOME/.cargo/bin" command -v cargo || true)"
  if [ -n "$cargo" ] && command -v cc >/dev/null 2>&1 && kitty_build_with "$cargo"; then
    KTD_RUST_BUILT=1
    return 0
  fi
  if kitty_build_is_current || kitty_build_with_temporary_rust; then
    KTD_RUST_BUILT=1
    return 0
  fi
  msg "ERROR: could not build kitty-terminal-description. Check the messages above, or install Rust (https://rustup.rs) and a C compiler, then run the installer again."
  return 1
}

# kitty_build_with - build with an installed cargo.
# Parameters: $1 - cargo path. Returns: the cargo status.
kitty_build_with() {
  local cargo_home
  cargo_home="$(cd "$(dirname "$1")/.." && pwd)"
  # A test or sudo HOME hides the toolchain, so name its folders explicitly.
  # A distribution cargo has no .rustup beside it and ignores RUSTUP_HOME.
  [ -d "$(dirname "$cargo_home")/.rustup" ] || cargo_home="$TARGET_HOME/.cargo"
  run_as_target env CARGO_HOME="${CARGO_HOME:-$cargo_home}" \
    RUSTUP_HOME="${RUSTUP_HOME:-$(dirname "$cargo_home")/.rustup}" \
    "$1" build --manifest-path "$SCRIPT_DIR/Cargo.toml" --target-dir "$SCRIPT_DIR/target" --locked --release >&2
}

# kitty_build_is_current - test whether an earlier build matches the sources.
# Parameters: none. Returns: 0 when it can be reused, 1 otherwise.
kitty_build_is_current() {
  [ -x "$KTD_BUILT_CLI" ] || return 1
  [ -z "$(find "$SCRIPT_DIR/src" "$SCRIPT_DIR/Cargo.toml" "$SCRIPT_DIR/Cargo.lock" -newer "$KTD_BUILT_CLI" -print -quit)" ]
}

# kitty_build_with_temporary_rust - build with a pinned Rust that is deleted afterwards.
# Parameters: none. Returns: 0 on success, 1 when a download, checksum or build fails.
kitty_build_with_temporary_rust() {
  local arch checksum folder status=0
  arch="$(uname -m)"
  # rustup 1.29.3, verified against these digests before it runs.
  case "$arch" in
    x86_64) checksum=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55 ;;
    aarch64) checksum=9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282 ;;
    *) msg "No prebuilt Rust is pinned for $arch"; return 1 ;;
  esac
  msg "Downloading a temporary Rust toolchain to build the command"
  run_as_target mkdir -p "$SCRIPT_DIR/target" || return 1
  folder="$(run_as_target mktemp -d "$SCRIPT_DIR/target/rust.XXXXXX")" || return 1
  # The musl target links with Rust's own linker and needs no C compiler. Build
  # scripts run on this machine too, so the wrapper sends every crate there.
  # shellcheck disable=SC2016
  run_as_target env CARGO_HOME="$folder/cargo" RUSTUP_HOME="$folder/rustup" \
    bash -euc '
      folder=$1 arch=$2 checksum=$3 source=$4
      curl --proto "=https" --tlsv1.2 -fsSL --retry 3 -o "$folder/rustup-init" \
        "https://static.rust-lang.org/rustup/archive/1.29.3/$arch-unknown-linux-gnu/rustup-init"
      printf "%s  %s\n" "$checksum" "$folder/rustup-init" | sha256sum -c - >&2
      chmod 700 "$folder/rustup-init"
      "$folder/rustup-init" -y -q --profile minimal --no-modify-path \
        --default-toolchain 1.97.1 --target "$arch-unknown-linux-musl" >&2
      printf "#!/bin/sh\nexec \"\$@\" --target %s-unknown-linux-musl -C linker=rust-lld\n" "$arch" > "$folder/wrapper"
      chmod 700 "$folder/wrapper"
      RUSTC_WRAPPER="$folder/wrapper" "$folder/cargo/bin/cargo" build --locked --release \
        --manifest-path "$source/Cargo.toml" --target-dir "$folder/build" >&2
      install -D -m 0755 "$folder/build/release/kitty-terminal-description" \
        "$source/target/release/kitty-terminal-description"
    ' build "$folder" "$arch" "$checksum" "$SCRIPT_DIR" || status=1
  run_as_target rm -rf "$folder"
  return "$status"
}
