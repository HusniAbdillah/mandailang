#!/usr/bin/env bash
# Builds and tests the playground on a machine that may not have Rust, such as
# the build servers of Cloudflare Pages. The site ends up in web/dist.

set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 --silent --show-error --fail --retry 3 https://sh.rustup.rs |
    sh -s -- -y --profile minimal --default-toolchain stable --no-modify-path
  export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
fi
rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown

cd web
npm ci
npm run build
npm test
