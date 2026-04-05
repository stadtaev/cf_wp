#!/bin/bash
set -e
cd "$(git rev-parse --show-toplevel)/md-renderer"
wasm-pack build --target web --release
cp pkg/md_renderer_bg.wasm pkg/md_renderer.js ../pkg/
echo "done — pkg/ updated"
