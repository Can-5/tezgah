#!/usr/bin/env bash
# Builds the packages of this system: tools/package.sh [options of "tauri build", such as --bundles rpm]
set -euo pipefail
cd "$(dirname "$0")/.."
# Panic messages hold source paths. Without this the package would tell the builder's user name.
separator=$'\x1f'
home=$HOME here=$PWD
if command -v cygpath > /dev/null; then home=$(cygpath -w "$HOME") here=$(cygpath -w "$PWD"); fi
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$home=/home${separator}--remap-path-prefix=${CARGO_HOME:-$home/.cargo}=/cargo${separator}--remap-path-prefix=$here=/tezgah"
export CARGO_ENCODED_RUSTFLAGS
ui/node_modules/.bin/tauri build "$@"
find target -path '*release/tezgah*' -maxdepth 4 \( -name tezgah -o -name tezgah.exe \) -type f | while read -r program; do
  if grep -qaF -- "$home" "$program"; then
    echo "$program still holds the path $home" >&2
    exit 1
  fi
done
