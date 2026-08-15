# CLAUDE.md

## Git Operations

- Never run `git push` unless explicitly requested
- No Co-Author tags: Do not add `Co-Authored-By` lines for Claude, Copilot, or any AI assistant in commit messages

## Build Commands

```bash
cargo build
cargo test
cargo fmt
cargo build --features ffi
cargo test -p text_processing_uniffi   # Swift/Kotlin binding surface
scripts/build.sh                       # regenerate committed apple/ + web/ payloads
cargo test --no-default-features --features bundle   # what the bindings actually ship
```

## Project Structure

- `src/itn/` - ITN taggers (spoken to written, Inverse Text Normalization)
- `src/tn/` - TN taggers (written to spoken, Text Normalization)
- `src/custom_rules.rs` - User-defined custom normalization rules
- `src/ffi.rs` - C FFI bindings (C/ObjC consumers; `swift-test/` exercises it)
- `bindings/` - uniffi (Swift/Kotlin) and PyO3 (Python) binding crates
- `apple/`, `web/` - committed prebuilt payloads for SwiftPM and npm
- `android/` - Gradle module that builds the Rust core at the consumer's build time
- `scripts/` - build.sh and the per-platform build scripts
- `tests/` - Integration and extensive edge-case tests
