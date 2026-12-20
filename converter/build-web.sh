#!/bin/sh
# Builds the web app into converter/web. Needs the wasm32-unknown-unknown target and
# wasm-bindgen-cli at the same version as the wasm-bindgen crate in Cargo.toml:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.129 --locked
# Then serve converter/web with any static web server, for example:
#   python3 -m http.server -d converter/web
set -e
cd "$(dirname "$0")/.."
cargo build -p mp3box-converter --lib --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir converter/web/pkg \
    target/wasm32-unknown-unknown/release/mp3box_converter.wasm
echo "Built converter/web"
