#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ ! -d web/node_modules/ws ]; then
  npm ci --prefix web --ignore-scripts --no-audit --no-fund
fi
if [ ! -d site/node_modules/@tanstack/react-start ]; then
  npm ci --prefix site --no-audit --no-fund
fi
cargo build --locked -p siamscape-backend
cargo build --locked --no-default-features --bin validate-content
# A fresh clone has no backend/.env yet. key:generate copies .env.example and adds APP_KEY.
if [ ! -f backend/.env ]; then
  (cd backend && ../target/debug/siamscape-backend key:generate)
fi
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
