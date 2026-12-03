#!/usr/bin/env bash
# Build the browser-only Studio: Rust engine -> WebAssembly -> ONE self-contained HTML file.
#
#   ./scripts/build-single-html.sh
#
# Output (in dist/):
#   rustorizer-studio.html   everything inlined (wasm, font, favicon); open it offline
#   studio.wasm              the engine alone (for hosting next to web/studio.html)
#
# Needs the wasm target:  rustup target add wasm32-unknown-unknown
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build -p vector-wasm --target wasm32-unknown-unknown --release
WASM=target/wasm32-unknown-unknown/release/vector_wasm.wasm

# Optional size optimisation if binaryen is installed.
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Oz --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
    "$WASM" -o "$WASM.opt" && mv "$WASM.opt" "$WASM"
fi

mkdir -p dist
cp "$WASM" dist/studio.wasm

python3 -I - <<'PY'
import base64, re, pathlib
web = pathlib.Path("web")
html = (web / "studio.html").read_text()
b64 = lambda p: base64.b64encode(pathlib.Path(p).read_bytes()).decode()

html = html.replace(
    '<script type="application/octet-stream" id="engine-wasm-b64"></script>',
    '<script type="application/octet-stream" id="engine-wasm-b64">' + b64("dist/studio.wasm") + "</script>",
)
html = html.replace('url("/font/SaansVariable.woff2")',
                    'url("data:font/woff2;base64,' + b64(web / "font/SaansVariable.woff2") + '")')
svg = (web / "logo/favicon.svg").read_bytes()
html = html.replace('href="/logo/favicon.svg"', 'href="data:image/svg+xml;base64,' + base64.b64encode(svg).decode() + '"')
# Links back to the website make no sense offline.
html = html.replace('href="/"', 'href="#"')
pathlib.Path("dist/rustorizer-studio.html").write_text(html)
PY

ls -lh dist/
