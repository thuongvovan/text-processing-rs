#!/usr/bin/env bash
#
# build_python.sh — build an installable wheel from the `text_processing_python`
# crate with maturin. Imported as `text_processing_rs`.
#
# This exists for local iteration only. The shipped install path is
# `pip install "text-processing-rs @ git+ssh://…"`, which builds from source on
# the user's machine through the root pyproject.toml — there is no prebuilt
# wheel to publish.
#
# Usage:
#   scripts/build_python.sh
#
# Requirements:
#   * `pip install maturin` (ideally in a venv)
#
# Deliberately builds with the same plain `--release` profile that `pip
# install` uses, so a wheel tested here is the wheel a consumer gets. (The
# macOS "mis-aligned LINKEDIT string pool" workaround therefore lives in
# `[profile.release]` itself — see the workspace Cargo.toml.)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT_DIR"

CRATE_DIR="bindings/python"
DIST="$ROOT_DIR/dist/python"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }

if ! command -v maturin >/dev/null 2>&1; then
  echo "error: maturin not found. Install with 'pip install maturin'." >&2
  exit 1
fi

log "maturin build --release -> $DIST"
maturin build \
  --manifest-path "$CRATE_DIR/Cargo.toml" \
  --release \
  --out "$DIST"

log "Wheel(s) in $DIST/"
