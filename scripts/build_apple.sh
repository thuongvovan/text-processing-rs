#!/usr/bin/env bash
#
# build_apple.sh — build a multi-platform Apple XCFramework of *dynamic*
# frameworks from the `text_processing_uniffi` crate, plus the generated Swift
# bindings, and sync both into the committed Swift package payload (apple/).
#
# Dynamic frameworks (vs. static libs) keep the artifact small enough to be
# committed to git — a static slice carries every object file the linker might
# need, a dynamic one is already linked and stripped. That is how the package
# is distributed: SwiftPM resolves this repo over git and uses a path-based
# binaryTarget, so no release assets are required and `swift build` on the
# consumer's side compiles no Rust.
#
# Slices (each a TextProcessingFFI.framework in TextProcessing.xcframework):
#   ios          aarch64-apple-ios                              (device)
#   ios-sim      aarch64-apple-ios-sim + x86_64-apple-ios       (simulator, fat)
#   macos        aarch64-apple-darwin + x86_64-apple-darwin     (macOS, fat)
#   maccatalyst  aarch64-apple-ios-macabi + x86_64-apple-ios-macabi (fat)
#
# Mac Catalyst needs its own slice: a macOS one does not satisfy it, and Xcode
# rejects the whole xcframework with "no library for this platform was found".
#
# Add a slice by appending to SLICES below — `tvos` follows the same pattern
# (see panphon-rs), at ~9 MB of committed payload per extra architecture
# because of the bundled grammars.
#
# Each slice is best-effort: if its Rust target(s) can't be added or built on
# the current toolchain, that slice is skipped with a warning and the rest of
# the XCFramework is still produced.
#
# What lands in the binary — which languages, which parity grammars — comes
# from the `bundle` feature in the workspace Cargo.toml, shared with the other
# three platforms. Nothing about it is configured here.
#
# Outputs:
#   dist/apple/TextProcessing.xcframework      (inspection copy)
#   apple/TextProcessing.xcframework           (committed; used by Package.swift)
#   apple/Sources/TextProcessing/TextProcessing.swift (committed wrapper)
#
# Usage:   scripts/build_apple.sh
# Needs:   Xcode command-line tools (xcodebuild, lipo, install_name_tool) —
#          macOS only. Exits 2 (not 1) specifically when those are missing,
#          so scripts/build.sh can tell "not on macOS" apart from a genuine
#          build failure and skip Apple instead of aborting the whole run.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT_DIR"

CRATE="text_processing_uniffi"
LIB="libtext_processing_uniffi"
FW="TextProcessingFFI"   # framework/module name (see bindings/uniffi/uniffi.toml)
XCF="TextProcessing"     # xcframework basename (see Package.swift)
PROFILE="release"
OUT="$ROOT_DIR/dist/apple"
PKG="$ROOT_DIR/apple"
VERSION="$(grep -m1 '^version = ' "$ROOT_DIR/Cargo.toml" | cut -d'"' -f2)"

# Every binding builds the same `bundle` feature set — see [features] in the
# workspace Cargo.toml, which is the one place the shipped languages and
# grammars are chosen. `FEATURES` overrides it for a one-off build:
# `FEATURES=fst-engine` for every language, `FEATURES=` (empty) for the bare
# English rule taggers with no grammars at all.
FEATURE_SET="${FEATURES-bundle}"
FEATURE_ARGS=(--no-default-features)
[[ -n "$FEATURE_SET" ]] && FEATURE_ARGS+=(--features "$FEATURE_SET")

BINDGEN=(cargo run -q -p "$CRATE" --bin uniffi-bindgen --)

# "slice-name:layout:space-separated rust targets"
# layout `shallow` = iOS/tvOS-style bundle, `versioned` = macOS/Catalyst-style.
SLICES=(
  "ios:shallow:aarch64-apple-ios"
  "ios-sim:shallow:aarch64-apple-ios-sim x86_64-apple-ios"
  "macos:versioned:aarch64-apple-darwin x86_64-apple-darwin"
  "maccatalyst:versioned:aarch64-apple-ios-macabi x86_64-apple-ios-macabi"
)

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }

if ! command -v xcodebuild >/dev/null 2>&1 || ! command -v lipo >/dev/null 2>&1; then
  echo "error: needs Xcode command-line tools (xcodebuild, lipo) — macOS only." >&2
  exit 2
fi

# Build the crate for the host; its metadata drives binding generation.
ensure_host_lib() {
  cargo build -q -p "$CRATE" --profile "$PROFILE" "${FEATURE_ARGS[@]}" >&2
  echo "target/$PROFILE/$LIB.dylib"
}

# Generate the Swift wrapper + C header once (target-independent).
gen_swift() {
  mkdir -p "$OUT/swift"
  "${BINDGEN[@]}" generate --library "$(ensure_host_lib)" --language swift --out-dir "$OUT/swift"
}

write_info_plist() {
  local path="$1" min_os_key="$2"
  cat > "$path" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key><string>en</string>
	<key>CFBundleExecutable</key><string>$FW</string>
	<key>CFBundleIdentifier</key><string>textprocessing.$FW</string>
	<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
	<key>CFBundleName</key><string>$FW</string>
	<key>CFBundlePackageType</key><string>FMWK</string>
	<key>CFBundleShortVersionString</key><string>$VERSION</string>
	<key>CFBundleVersion</key><string>$VERSION</string>
$min_os_key</dict>
</plist>
EOF
}

write_modulemap() {
  cat > "$1" <<EOF
framework module $FW {
    umbrella header "$FW.h"
    export *
}
EOF
}

# Assemble a TextProcessingFFI.framework bundle around a (possibly fat) dylib.
# The binary is stripped, given an @rpath install name, and ad-hoc re-signed
# (mandatory on arm64 after install_name_tool/strip invalidate the signature).
make_framework() {
  local layout="$1" dylib="$2" dest="$3"
  local fw="$dest/$FW.framework" root binary_id
  rm -rf "$fw"

  if [[ "$layout" == "versioned" ]]; then
    root="$fw/Versions/A"
    binary_id="@rpath/$FW.framework/Versions/A/$FW"
    mkdir -p "$root/Headers" "$root/Modules" "$root/Resources"
    write_info_plist "$root/Resources/Info.plist" ""
    ln -s A "$fw/Versions/Current"
    ln -s "Versions/Current/$FW" "$fw/$FW"
    ln -s Versions/Current/Headers "$fw/Headers"
    ln -s Versions/Current/Modules "$fw/Modules"
    ln -s Versions/Current/Resources "$fw/Resources"
  else
    root="$fw"
    binary_id="@rpath/$FW.framework/$FW"
    mkdir -p "$root/Headers" "$root/Modules"
    write_info_plist "$root/Info.plist" $'\t<key>MinimumOSVersion</key><string>13.0</string>\n'
  fi

  cp "$OUT/swift/$FW.h" "$root/Headers/"
  write_modulemap "$root/Modules/module.modulemap"
  cp "$dylib" "$root/$FW"
  strip -x "$root/$FW" 2>/dev/null || true
  install_name_tool -id "$binary_id" "$root/$FW"
  # Finder/provenance xattrs make codesign reject the bundle as "detritus",
  # and an invalid signature is fatal at load time on arm64 — clean then sign.
  find "$fw" -name '.DS_Store' -delete
  xattr -cr "$fw" 2>/dev/null || true
  codesign --force --sign - "$fw"
}

XC_ARGS=()
build_slice() {
  local name="$1" layout="$2"; shift 2
  local targets=("$@") dylibs=()
  for t in "${targets[@]}"; do
    if ! rustup target add "$t" >/dev/null 2>&1; then
      log "skip '$name' (Rust target unavailable: $t)"; return 0
    fi
    log "  building $t"
    if ! cargo build -q -p "$CRATE" --profile "$PROFILE" "${FEATURE_ARGS[@]}" --target "$t"; then
      log "skip '$name' (build failed: $t)"; return 0
    fi
    dylibs+=("target/$t/$PROFILE/$LIB.dylib")
  done
  mkdir -p "$OUT/slices/$name"
  lipo -create "${dylibs[@]}" -output "$OUT/slices/$name/$LIB.dylib"
  # `build_slice` runs under `|| true`, which suspends `set -e` — check
  # explicitly so a broken framework is skipped, not shipped.
  if ! make_framework "$layout" "$OUT/slices/$name/$LIB.dylib" "$OUT/slices/$name"; then
    log "skip '$name' (framework assembly/signing failed)"; return 0
  fi
  XC_ARGS+=(-framework "$OUT/slices/$name/$FW.framework")
}

main() {
  rm -rf "$OUT"
  mkdir -p "$OUT"

  log "Features: ${FEATURE_SET:-<none>}"

  log "Generating Swift bindings"
  gen_swift

  for entry in "${SLICES[@]}"; do
    local name="${entry%%:*}" rest="${entry#*:}"
    local layout="${rest%%:*}" targets_str="${rest#*:}"
    read -ra targets <<< "$targets_str"
    log "Slice: $name"
    build_slice "$name" "$layout" "${targets[@]}" || true
  done

  if [[ ${#XC_ARGS[@]} -eq 0 ]]; then
    echo "error: no slices were built." >&2
    exit 1
  fi

  log "Assembling $XCF.xcframework"
  rm -rf "$OUT/$XCF.xcframework"
  xcodebuild -create-xcframework "${XC_ARGS[@]}" -output "$OUT/$XCF.xcframework"

  log "Syncing committed Swift package payload (apple/)"
  mkdir -p "$PKG/Sources/TextProcessing"
  cp "$OUT/swift/TextProcessing.swift" "$PKG/Sources/TextProcessing/TextProcessing.swift"
  # Strip xattrs picked up during -create-xcframework and skip AppleDouble
  # (._*) entries — leftover "detritus" inside the framework makes codesign
  # fail later when the consumer's Xcode re-signs it on embed.
  xattr -cr "$OUT/$XCF.xcframework" 2>/dev/null || true
  find "$OUT/$XCF.xcframework" -name '._*' -delete
  rm -rf "$PKG/$XCF.xcframework"
  ditto "$OUT/$XCF.xcframework" "$PKG/$XCF.xcframework"

  log "Done: apple/$XCF.xcframework ($(du -sh "$PKG/$XCF.xcframework" | cut -f1)), apple/Sources/TextProcessing/TextProcessing.swift"
}

main "$@"
