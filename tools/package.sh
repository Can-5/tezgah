#!/usr/bin/env bash
# Builds the packages: tools/package.sh [rpm|deb]...
set -euo pipefail
cd "$(dirname "$0")/.."
# Panic messages hold source paths. Without this the package would tell the builder's user name.
separator=$'\x1f'
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/home${separator}--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo${separator}--remap-path-prefix=$PWD=/tezgah"
export CARGO_ENCODED_RUSTFLAGS
[ $# -gt 0 ] || set -- rpm
cargo tauri build --bundles "$@"
if grep -qa -- "$HOME" target/release/tezgah; then
  echo "the program still holds the path $HOME" >&2
  exit 1
fi
