//! Library-mode UniFFI bindings generator.
//!
//! Build the library, then run e.g.:
//!
//! ```sh
//! cargo run -p text_processing_uniffi --bin uniffi-bindgen -- \
//!     generate --library target/debug/libtext_processing_uniffi.dylib \
//!     --language swift --out-dir target/uniffi/swift
//! ```
//!
//! `scripts/build_apple.sh` (Swift) and `android/build.gradle.kts`'s
//! `uniffiBindgenKotlin` task (Kotlin) drive this.

fn main() {
    uniffi::uniffi_bindgen_main()
}
