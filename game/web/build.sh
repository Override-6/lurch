#!/usr/bin/env bash
# Builds the web page into `target/web`: the game twice, for WebGPU and for WebGL2, as one
# program holds only one of them. `web/build.sh [--fast] [webgpu|webgl2]`: `--fast` leaves
# the files large, for trying things out; a name builds that one alone.
# Needs `rustup target add wasm32-unknown-unknown` and the wasm-bindgen CLI at the version in
# Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/.."
profile=web
[ "${1:-}" = --fast ] && { profile=release; shift; }
bindgen=${WASM_BINDGEN:-wasm-bindgen}
out=target/web
mkdir -p "$out"
for draw in ${1:-webgpu webgl2}; do
  RUSTFLAGS='' cargo +1.95.0 build --bin lurch-game --profile "$profile" --target wasm32-unknown-unknown --features "$draw" --target-dir "target/wasm-$draw"
  "$bindgen" --target web --no-typescript --out-dir "$out/$draw" "target/wasm-$draw/wasm32-unknown-unknown/$profile/lurch-game.wasm"
done
cp web/index.html web/start.js "$out/"
mkdir -p "$out/assets"
cp -r assets/. "$out/assets/"
du -sh "$out"/*
