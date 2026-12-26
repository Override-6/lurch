#!/usr/bin/env bash
# Serves the built page on this computer alone and opens it in Chrome with WebGPU on, which
# Chrome leaves off on many Linux machines. It runs in a profile of its own (`target/web-chrome`),
# so the user's browser and its settings stay as they are.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f target/web/index.html ] || { echo "run web/build.sh first" >&2; exit 1; }
port=${PORT:-8123}
python3 -m http.server "$port" --bind 127.0.0.1 -d target/web >/dev/null 2>&1 & server=$!
trap 'kill $server 2>/dev/null' EXIT
sleep 0.5
chrome=${CHROME:-$(command -v google-chrome || command -v chromium || command -v chromium-browser)}
"$chrome" --user-data-dir="$PWD/target/web-chrome" --no-first-run --no-default-browser-check \
  --enable-unsafe-webgpu --enable-features=Vulkan,VulkanFromANGLE,DefaultANGLEVulkan \
  "http://127.0.0.1:$port/"
