#!/usr/bin/env bash
set -euo pipefail
if command -v rustup >/dev/null; then
  rustup update stable
  rustup component add --toolchain stable rustfmt clippy
else
  installer=$(mktemp)
  trap 'rm -f "$installer"' EXIT
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o "$installer"
  sh "$installer" -y --profile minimal --default-toolchain stable --component rustfmt --component clippy
fi
# shellcheck source=/dev/null
source "$HOME/.cargo/env"
rustc --version
cargo --version
