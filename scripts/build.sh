#!/usr/bin/env bash
#
# build.sh — build every platform that needs a prebuilt artifact committed
# before a release, and nothing else.
#
# Apple (SwiftPM) and Web (npm) both install straight from this git repo, so
# their compiled output has to already be sitting in the repo when a release
# is tagged — see scripts/build_apple.sh and scripts/build_web.sh.
#
# Deliberately NOT run here:
#   Android   builds itself from source as part of the consumer's own Gradle
#             build (see android/build.gradle.kts) — no prebuilt artifact to
#             commit.
#   Python    builds from source at `pip install` time via maturin — same
#             reason. scripts/build_python.sh exists only for local wheel
#             testing, not part of the release flow.
#
# Usage:   scripts/build.sh
# After:   review `git status` (apple/, package.json, web/), commit, tag.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }

# Apple only builds on macOS (needs Xcode). build_apple.sh exits 2
# specifically for "not on macOS" (vs. exit 1 for a genuine build failure,
# e.g. a real compile error) — skip just that case instead of aborting the
# whole run, so this still updates web/ when run from Linux/CI.
apple_status=0
log "scripts/build_apple.sh"
"$SCRIPT_DIR/build_apple.sh" || apple_status=$?
if [[ $apple_status -eq 2 ]]; then
  echo "warn: skipping Apple (see error above) — apple/ left unchanged." >&2
elif [[ $apple_status -ne 0 ]]; then
  exit "$apple_status"
fi

log "scripts/build_web.sh"
"$SCRIPT_DIR/build_web.sh"

if [[ $apple_status -eq 0 ]]; then
  log "Done. Prebuilt artifacts updated: apple/, package.json, web/"
else
  log "Done (Apple skipped — not on macOS). Prebuilt artifacts updated: package.json, web/"
fi
