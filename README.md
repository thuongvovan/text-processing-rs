# text-processing-rs

A Rust port of [NVIDIA NeMo Text Processing](https://github.com/NVIDIA/NeMo-text-processing) supporting both **Inverse Text Normalization (ITN)** and **Text Normalization (TN)**.

## What it does

### ITN: Spoken → Written

Converts spoken-form ASR output to written form:

| Input | Output |
|-------|--------|
| two hundred thirty two | 232 |
| five dollars and fifty cents | $5.50 |
| january fifth twenty twenty five | January 5, 2025 |
| quarter past two pm | 02:15 p.m. |
| one point five billion dollars | $1.5 billion |
| seventy two degrees fahrenheit | 72 °F |

### TN: Written → Spoken

Converts written-form text to spoken form (useful for TTS preprocessing):

| Input | Output |
|-------|--------|
| 123 | one hundred twenty three |
| $5.50 | five dollars and fifty cents |
| January 5, 2025 | january fifth twenty twenty five |
| 2:30 PM | two thirty p m |
| 1st | first |
| 200 km/h | two hundred kilometers per hour |

## Usage

### Rust

```rust
use text_processing_rs::{normalize, tn_normalize};

// ITN: spoken → written
let result = normalize("two hundred");
assert_eq!(result, "200");

let result = normalize("five dollars and fifty cents");
assert_eq!(result, "$5.50");

// TN: written → spoken
let result = tn_normalize("$5.50");
assert_eq!(result, "five dollars and fifty cents");

let result = tn_normalize("123");
assert_eq!(result, "one hundred twenty three");
```

Sentence-level normalization scans for normalizable spans within a larger sentence:

```rust
use text_processing_rs::{normalize_sentence, normalize_sentence_lang, tn_normalize_sentence};

// ITN sentence mode
let result = normalize_sentence("I have twenty one apples");
assert_eq!(result, "I have 21 apples");

// ITN sentence mode, language-aware ("en", "fr", "es", "de", "zh", "hi", "ja")
let result = normalize_sentence_lang("j'ai vingt et un ans", "fr");
assert_eq!(result, "j'ai 21 ans");

// TN sentence mode
let result = tn_normalize_sentence("I paid $5 for 23 items");
assert_eq!(result, "I paid five dollars for twenty three items");
```

### JavaScript / TypeScript (WASM)

Installs straight from this repo — the `web/` payload is committed prebuilt,
so nothing compiles:

```bash
npm install github:thuongvovan/text-processing-rs
```

```javascript
import { normalize, tnNormalize, addRule } from "@thuongvovan/text-processing-rs";

normalize("two hundred");   // "200"
tnNormalize("$5.50");       // "five dollars fifty cents"

addRule("gee pee tee", "GPT");
normalize("gee pee tee");   // "GPT"
```

Node (`require` or `import`) and bundlers/browsers resolve to different
committed wasm-pack targets automatically via `package.json`'s `exports`; see
[docs/installation.md](docs/installation.md) for why both are needed and for
the Vite/webpack notes.

### Swift (SwiftPM)

The XCFramework is committed prebuilt (`apple/`), so adding the package
compiles no Rust. In Xcode: *Add Package Dependencies…* →
`git@github.com:thuongvovan/text-processing-rs.git` → product **TextProcessing**.

```swift
import TextProcessing

// ITN: spoken → written
normalize(input: "two hundred")                                  // "200"
normalizeSentence(input: "I have twenty one apples")             // "I have 21 apples"
normalizeSentenceLang(input: "j'ai vingt et un ans", lang: "fr") // "j'ai 21 ans"

// TN: written → spoken
tnNormalize(input: "$5.50")                                      // "five dollars fifty cents"
tnNormalizeSentence(input: "I paid $5 for 23 items")

// Byte-exact NeMo parity — English grammars ship on every platform
tnFst(input: "$2", lang: "en")                                   // "two dollars"
```

### Python

Builds from source at install time (needs a Rust toolchain on the machine
running `pip`):

```bash
pip install "text-processing-rs @ git+ssh://git@github.com/thuongvovan/text-processing-rs.git"
```

```python
import text_processing_rs as tp

tp.normalize("two hundred")                          # "200"
tp.normalize_sentence("I have twenty one apples")    # "I have 21 apples"
tp.tn_normalize("$5.50")                             # "five dollars fifty cents"
tp.tn_fst("$2", "en")                                # "two dollars" (parity engine)
tp.fst_languages()                                   # ["en"]

tp.normalize("seven eighty eight", concat_compound_numbers=True)  # "788"
```

### Kotlin / Android

Gradle builds the Rust core for all four ABIs as part of your own build (needs
`rustup`, `cargo-ndk`, and an NDK). Add the composite build to
`settings.gradle.kts`, then:

```kotlin
import textprocessing.*

normalize("two hundred")                       // "200"
normalizeSentence("I have twenty one apples")  // "I have 21 apples"
tnNormalize("$5.50")                           // "five dollars fifty cents"
tnFst("$2", "en")                              // "two dollars"
```

### What each platform ships

All four bindings build the same feature set, so the same call returns the
same string everywhere. That set is one line in `Cargo.toml`:

```toml
bundle = ["fst-en"]
```

English rule taggers (always compiled) plus NeMo's compiled English grammars,
so `tnFst` is byte-exact with NeMo on every platform. Any other language code
falls back to English. Payloads today: Apple XCFramework 11 MB, web `.wasm`
1.3 MB gzipped, Android AAR 6.4 MB.

### CLI

```bash
# ITN
nemo-itn two hundred thirty two        # → 232
nemo-itn -s "I have twenty one apples" # → I have 21 apples

# TN
nemo-tn 123                            # → one hundred twenty three
nemo-tn '$5.50'                        # → five dollars and fifty cents
nemo-tn -s 'I paid $5 for 23 items'    # → I paid five dollars for twenty three items

# Pipe from stdin
echo "2:30 PM" | nemo-tn               # → two thirty p m
```

## Documentation

- **[docs/installation.md](docs/installation.md)** — installing and the full
  API for Rust, Swift, Kotlin, Python and JS/TS.
- **[docs/building.md](docs/building.md)** — building the artifacts, adding a
  language, and the release checklist.
- **[docs/NEMO_PARITY.md](docs/NEMO_PARITY.md)** — measured parity against
  NVIDIA NeMo and where the ceiling is.

## Compatibility

### ITN (Spoken → Written)

**98.6% compatible** with NeMo text processing test suite (1200/1217 tests passing).

| Category | Status |
|----------|--------|
| Cardinal numbers | 100% |
| Ordinal numbers | 100% |
| Decimal numbers | 100% |
| Money | 100% |
| Measurements | 100% |
| Dates | 100% |
| Time | 97% |
| Electronic (email/URL) | 96% |
| Telephone/IP | 96% |
| Whitelist terms | 100% |

### TN (Written → Spoken)

| Category | Examples |
|----------|----------|
| Cardinal numbers | `123` → `one hundred twenty three` |
| Ordinal numbers | `1st` → `first`, `21st` → `twenty first` |
| Decimal numbers | `3.14` → `three point one four` |
| Money | `$5.50` → `five dollars and fifty cents` |
| Measurements | `200 km/h` → `two hundred kilometers per hour` |
| Dates | `January 5, 2025` → `january fifth twenty twenty five` |
| Time | `2:30 PM` → `two thirty p m` |
| Electronic (email/URL) | `test@gmail.com` → `t e s t at g m a i l dot c o m` |
| Telephone | `123-456-7890` → `one two three, four five six, seven eight nine zero` |
| Whitelist terms | `Dr.` → `doctor`, `Mr.` → `mister` |

## Features

- **ITN** (Inverse Text Normalization): spoken → written form for ASR post-processing
- **TN** (Text Normalization): written → spoken form for TTS preprocessing
- Cardinal and ordinal number conversion (both directions)
- Decimal numbers with scale words (million, billion)
- Currency formatting (USD, GBP, EUR, JPY, and more)
- Measurements including temperature (°C, °F, K) and data rates (gbps)
- Date parsing (multiple formats) and decade verbalization (1980s → nineteen eighties)
- Time parsing with AM/PM, 24-hour format, and timezone preservation
- Email and URL normalization
- Phone numbers, IP addresses, SSN
- Case preservation for proper nouns and abbreviations
- Sentence-level normalization with sliding window span matching
- Custom rules for domain-specific terms
- C FFI for integration with Swift, Python, and other languages

## Building

### Rust

```bash
cargo build
cargo test
```

### Bindings

`apple/` and `web/` ship prebuilt and committed, so they must be regenerated
whenever the Rust core changes:

```bash
scripts/build.sh            # apple/ + web/ + package.json, then review `git status`
scripts/build_apple.sh      # XCFramework only (macOS; FEATURES=… overrides the bundle)
scripts/build_web.sh        # wasm payload only (needs wasm-pack + jq)
scripts/build_python.sh     # local wheel; pip otherwise builds from source
npm test                    # smoke-test the committed web/node payload
```

Python and Android have nothing to commit — both compile at the consumer's
install time. Which languages those artifacts contain is one line in
`Cargo.toml`; see **[docs/building.md](docs/building.md)** for the release
checklist and for adding a language.

### CLI Tools

```bash
# Build the Rust library (release, with FFI)
cargo build --release --target aarch64-apple-darwin --features ffi

# Build Swift CLI tools
cd swift-test && swift build
```

Binaries are at `swift-test/.build/debug/nemo-itn` and `swift-test/.build/debug/nemo-tn`.

## License

Apache 2.0

## Acknowledgments

This project is a Rust implementation based on the inverse text normalization grammars from [NVIDIA NeMo Text Processing](https://github.com/NVIDIA/NeMo-text-processing). All credit for the original algorithms and test cases goes to the NVIDIA NeMo team.
