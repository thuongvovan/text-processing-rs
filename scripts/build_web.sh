#!/usr/bin/env bash
#
# build_web.sh — build the WebAssembly package(s) from the root crate's `wasm`
# feature (see src/wasm.rs) with wasm-pack, producing the .wasm binary plus JS
# glue and TypeScript type declarations (.d.ts) for each requested JS
# environment.
#
# The `bundler` and `nodejs` targets are additionally synced into the
# committed package payload (root package.json + web/), which is what
# `npm install` from the git repo actually uses — no npm registry involved,
# same idea as scripts/build_apple.sh committing apple/TextProcessing.xcframework.
# Both are needed: the `bundler` target's wasm-as-ESM-import only works
# through a bundler, or in Node behind an experimental-warning; plain Node
# `require()` fails on it outright ("WASM is currently unsupported by
# require(esm)"), hence `nodejs` (genuine CommonJS) synced separately into
# web/node/ and routed via package.json's "exports" "node" condition.
#
# What lands in the .wasm — which languages, which parity grammars — comes
# from the `bundle` feature in the workspace Cargo.toml, shared with the other
# three platforms. Override for a one-off build with
# `FEATURES="langs-all" scripts/build_web.sh`.
#
# Usage:
#   scripts/build_web.sh [target ...]     (default: web nodejs bundler)
#
#   target ∈ {web, nodejs, bundler, no-modules}
#     web        native ES modules (browsers, `import init from './text_processing_rs.js'`)
#     nodejs     CommonJS for Node (synced into the committed web/node/ payload)
#     bundler    for webpack/rollup/vite (default wasm-pack target; synced
#                into the committed web/ payload)
#
# Requirements:
#   * `cargo install wasm-pack`
#   * the wasm32-unknown-unknown Rust target (added automatically if missing).
#   * `jq`
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT_DIR"

OUT_NAME="text_processing_rs"
DIST="$ROOT_DIR/dist/web"
PKG="$ROOT_DIR/web"
NPM_NAME="@thuongvovan/text-processing-rs"
REPO_URL="https://github.com/thuongvovan/text-processing-rs"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }

if ! command -v wasm-pack >/dev/null 2>&1; then
  echo "error: wasm-pack not found. Install with 'cargo install wasm-pack'." >&2
  exit 1
fi
if ! command -v jq >/dev/null 2>&1; then
  echo "error: jq not found." >&2
  exit 1
fi

# See scripts/build_apple.sh for what `FEATURES` does; the default is the
# shared `bundle` from the workspace Cargo.toml.
FEATURE_SET="${FEATURES-bundle}"
CARGO_FEATURES="wasm"
[[ -n "$FEATURE_SET" ]] && CARGO_FEATURES="wasm,$FEATURE_SET"
log "Features: $CARGO_FEATURES"

log "Ensuring wasm32-unknown-unknown target"
rustup target add wasm32-unknown-unknown

targets=("$@")
if [[ ${#targets[@]} -eq 0 ]]; then
  targets=(web nodejs bundler)
fi

for target in "${targets[@]}"; do
  out="$DIST/$target"
  log "wasm-pack build --target $target -> $out"
  wasm-pack build "$ROOT_DIR" \
    --release \
    --target "$target" \
    --out-dir "$out" \
    --out-name "$OUT_NAME" \
    -- --no-default-features --features "$CARGO_FEATURES"
  # wasm-pack looks for LICENSE in the crate dir; it is already at the root.
  [[ -f "$ROOT_DIR/LICENSE" ]] && cp "$ROOT_DIR/LICENSE" "$out/"

  # wasm-pack derives name/repository from the crate; rewrite to the
  # owner-scoped name used everywhere else in this repo.
  tmp="$(mktemp)"
  jq --arg name "$NPM_NAME" --arg repo "$REPO_URL" '
      .name = $name
      | .repository = {type: "git", url: ($repo + ".git")}
    ' "$out/package.json" > "$tmp" && mv "$tmp" "$out/package.json"
done

have_bundler=false; have_nodejs=false
printf '%s\n' "${targets[@]}" | grep -qx bundler && have_bundler=true
printf '%s\n' "${targets[@]}" | grep -qx nodejs && have_nodejs=true

if $have_bundler && $have_nodejs; then
  log "Syncing committed npm package payload (web/ + package.json)"
  rm -rf "$PKG"
  mkdir -p "$PKG/node"
  cp "$DIST/bundler/$OUT_NAME.js" "$DIST/bundler/${OUT_NAME}_bg.js" \
     "$DIST/bundler/${OUT_NAME}_bg.wasm" "$DIST/bundler/$OUT_NAME.d.ts" \
     "$DIST/bundler/${OUT_NAME}_bg.wasm.d.ts" "$PKG/"
  cp "$DIST/nodejs/$OUT_NAME.js" "$DIST/nodejs/${OUT_NAME}_bg.wasm" \
     "$DIST/nodejs/$OUT_NAME.d.ts" "$DIST/nodejs/${OUT_NAME}_bg.wasm.d.ts" "$PKG/node/"
  # Root package.json has "type": "module" (for the bundler/ESM build), which
  # would make Node parse web/node/text_processing_rs.js — genuine CommonJS —
  # as ESM and fail; this nested package.json overrides "type" back to
  # commonjs for that subtree, the standard way to ship both from one package.
  echo '{"type": "commonjs"}' > "$PKG/node/package.json"

  # Root package.json: bundler target's metadata, pointing into web/, plus
  # "exports" routing Node (require or import) to web/node/ instead — npm's
  # git installer requires package.json at the repo root, so this can't just
  # be wasm-pack's own output; there's no equivalent of pip's #subdirectory=.
  jq --arg main "web/node/$OUT_NAME.js" --arg module "web/$OUT_NAME.js" \
     --arg types "web/$OUT_NAME.d.ts" --arg node "./web/node/$OUT_NAME.js" \
     --arg default "./web/$OUT_NAME.js" '
      .main = $main
      | .module = $module
      | .types = $types
      | .files = ["web"]
      | .exports = {".": {node: $node, default: $default}}
      | .sideEffects |= map("./web/" + .[2:])
      | .scripts = {"test": "node wasm-tests/node-smoke.mjs"}
    ' "$DIST/bundler/package.json" > "$ROOT_DIR/package.json"
fi

log "Web artifacts in $DIST/<target>/ ($OUT_NAME.js, ${OUT_NAME}_bg.wasm, $OUT_NAME.d.ts, package.json)"
