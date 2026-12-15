#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ "${1:-}" != "--build-only" ] && { [ -z "${SIAMSCAPE_EXTERNAL_SERVER:-}" ] || [ -n "${SIAMSCAPE_ACCOUNTS_DB:-}" ]; }; then
  if ! command -v php >/dev/null; then
    echo "PHP 8.3+ with SQLite and Composer are required. See README.md for setup." >&2
    exit 1
  fi
  if [ ! -f accounts/vendor/autoload.php ] || [ accounts/composer.lock -nt accounts/vendor/autoload.php ]; then
    composer --working-dir=accounts install --no-interaction --no-plugins --no-scripts
  fi
fi
if [ ! -d web/node_modules/ws ]; then
  npm ci --prefix web --ignore-scripts --no-audit --no-fund
fi
cargo build --locked --no-default-features --bin game-server --bin validate-content
target/debug/validate-content
cargo build --locked --profile web --target wasm32-unknown-unknown --bin thai-runescape
module=target/wasm32-unknown-unknown/web/thai-runescape.wasm
# Reuse the generated bindings when only content or backend files changed.
if [ ! -s target/browser/game.js ] || [ ! -s target/browser/game_bg.wasm ] ||
   [ "$module" -nt target/browser/game_bg.wasm ] || [ "$module" -nt target/browser/game.js ] ||
   [ "$(command -v wasm-bindgen)" -nt target/browser/game.js ]; then
  RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-4}" wasm-bindgen --target web --remove-name-section \
    --no-typescript --out-dir target/browser --out-name game "$module"
fi
if [ "${1:-}" != "--build-only" ]; then
  exec node web/serve.mjs
fi
