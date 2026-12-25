#!/usr/bin/env bash
# Compila ZERO para navegador (WebAssembly) y publica el resultado en docs/
# (GitHub Pages sirve docs/ en https://frey2526.github.io/zero-el-ultimo-protocolo/)
set -euo pipefail
cd "$(dirname "$0")/.."

rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true

cargo build --release --target wasm32-unknown-unknown

mkdir -p docs
cp web/index.html docs/index.html
cp web/mq_js_bundle.js docs/mq_js_bundle.js
cp target/wasm32-unknown-unknown/release/zero_el_ultimo_protocolo.wasm docs/zero_el_ultimo_protocolo.wasm

echo "Listo: docs/index.html, docs/mq_js_bundle.js y docs/zero_el_ultimo_protocolo.wasm"
ls -lh docs/
