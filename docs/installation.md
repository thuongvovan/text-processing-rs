# Installing and using text-processing-rs

Install instructions and the complete API for each platform. If you are
changing what gets built — adding a language, cutting the payload, cutting a
release — see [building.md](building.md) instead.

- [What every platform ships](#what-every-platform-ships)
- [Rust](#rust)
- [Apple — Swift / SwiftPM](#apple--swift--swiftpm)
- [Web and Node — npm](#web-and-node--npm)
- [Python — pip](#python--pip)
- [Android — Gradle / Kotlin](#android--gradle--kotlin)
- [C / Objective-C](#c--objective-c)
- [API reference](#api-reference)

---

## What every platform ships

This is the private repo `github.com/thuongvovan/text-processing-rs`. Every
platform installs straight from it over git — no PyPI package, no npm
registry, no release assets (Android is the one exception). Whatever tool you
use (`pip`, `npm`, SwiftPM, Gradle) needs **git access to this repo**: an SSH
key or agent with read access, or an HTTPS credential helper. Every command
below assumes that is already set up.

Two platforms install a **prebuilt** artifact committed to the repo; two
**compile Rust on your machine** at install time:

| Platform | Install artifact | Rust toolchain needed? | Payload |
| --- | --- | --- | --- |
| Apple (SwiftPM) | committed `apple/TextProcessing.xcframework` | no | 11 MB, 3 slices / 5 architectures |
| Web / Node (npm) | committed `web/` | no | 1.3 MB gzipped `.wasm` |
| Python (pip) | built at install by maturin | **yes** | — |
| Android (Gradle) | built by your Gradle build | **yes** + NDK | 6.4 MB AAR, 4 ABIs |

All four build the **same feature set**, so the same call returns the same
string everywhere. That is verified, not assumed: one corpus is run through
the Python, Node, and Swift bindings and the outputs are diffed byte for byte.

Today that set is **English only**:

- **ITN** (spoken → written) and **TN** (written → spoken), rule-based, English.
- **`tnFst(…, "en")`** — byte-exact NVIDIA NeMo Text Normalization, run
  through NeMo's own compiled grammars.
- Any other language code **falls back to English** rather than failing, and
  `tnFst` returns null for it.

Call `fstLanguages()` at runtime to see exactly which parity grammars your
build embeds. To add a language, see
[building.md](building.md#adding-a-language).

---

## Rust

```toml
[dependencies]
text-processing-rs = { git = "ssh://git@github.com/thuongvovan/text-processing-rs.git" }
```

The Rust crate defaults to **all seven languages** (unlike the bindings, which
ship the English-only bundle) so that development and tests exercise
everything. Opt into a smaller build the same way the bindings do:

```toml
text-processing-rs = { git = "…", default-features = false, features = ["bundle"] }
```

```rust
use text_processing_rs::{normalize, normalize_sentence, tn_normalize, tn_fst};

// ITN: spoken → written
normalize("two hundred");                              // "200"
normalize_sentence("I have twenty one apples");        // "I have 21 apples"

// TN: written → spoken
tn_normalize("$5.50");                                 // "five dollars fifty cents"

// Byte-exact NeMo parity
tn_fst("$2", "en");                                    // Some("two dollars")
```

With options:

```rust
use text_processing_rs::{normalize_with_options, NormalizeOptions};

let opts = NormalizeOptions::new().with_concat_compound_numbers(true);
normalize_with_options("seven eighty eight", opts);    // "788"
```

---

## Apple — Swift / SwiftPM

The XCFramework is committed prebuilt (`apple/`), so adding the package
compiles no Rust and needs no toolchain. It covers iOS device, iOS simulator
(arm64 + x86_64) and macOS (arm64 + x86_64); minimum iOS 13 / macOS 11.

**Via Xcode:**

1. *File → Add Package Dependencies…*
2. Paste `git@github.com:thuongvovan/text-processing-rs.git`.
3. Dependency Rule: *Up to Next Major Version* → *Add Package*.
4. Tick the **TextProcessing** product for your app target.

Xcode needs its own repo access: sign in under *Xcode → Settings → Accounts*,
or confirm your key works with
`git ls-remote git@github.com:thuongvovan/text-processing-rs.git`.

**Via `Package.swift`:**

```swift
dependencies: [
    .package(url: "git@github.com:thuongvovan/text-processing-rs.git", from: "0.3.0")
],
targets: [
    .target(
        name: "MyTarget",
        dependencies: [.product(name: "TextProcessing", package: "text-processing-rs")]
    )
]
```

### Swift usage

The API is free functions in the `TextProcessing` module — no object to
construct, no state to keep.

```swift
import TextProcessing

// ── ITN: spoken → written ──
normalize(input: "two hundred")                          // "200"
normalize(input: "five dollars and fifty cents")         // "$5.50"
normalizeSentence(input: "I have twenty one apples")     // "I have 21 apples"

// ── TN: written → spoken ──
tnNormalize(input: "$5.50")                              // "five dollars fifty cents"
tnNormalizeSentence(input: "I paid $5 for 23 items")
// "I paid five dollars for twenty three items"

// ── Byte-exact NeMo parity ──
fstLanguages()                                           // ["en"]
tnFst(input: "$2", lang: "en")                           // "two dollars"
tnFst(input: "$2", lang: "zh")                           // nil — not bundled

// ── Options ──
normalizeWithOptions(
    input: "seven eighty eight",
    options: NormalizeOptions(concatCompoundNumbers: true)
)                                                        // "788"

normalizeSentenceWithOptions(
    input: "Give me a second to check.",
    options: NormalizeOptions(disableBareSecond: true)
)                                                        // unchanged

// ── Custom rules (outrank every built-in tagger) ──
addRule(spoken: "gee pee tee", written: "GPT")
normalize(input: "gee pee tee")                          // "GPT"
removeRule(spoken: "gee pee tee")                        // true
ruleCount()                                              // 0
```

`NormalizeOptions` has defaults on every field, so name only what you need:
`NormalizeOptions(concatCompoundNumbers: true)`.

Falling back when a language is not bundled:

```swift
let spoken = tnFst(input: text, lang: "en") ?? tnNormalizeLang(input: text, lang: "en")
```

---

## Web and Node — npm

The repo root carries a `package.json`, so npm installs it directly — no
registry, no token:

```sh
npm install github:thuongvovan/text-processing-rs
# or the explicit form
npm install "git+ssh://git@github.com/thuongvovan/text-processing-rs.git"
```

`web/` is a **prebuilt** payload, so installing compiles nothing. Two
wasm-pack targets are committed and `package.json`'s `exports` routes between
them automatically:

- **Node** (`require` or `import`) → the `nodejs` target (`web/node/`, genuine
  CommonJS). Necessary because the other target's wasm-as-ES-module-import
  fails outright under plain `require()` (`WASM is currently unsupported by
  require(esm)`) and only works under `import` behind an `ExperimentalWarning`.
- **Bundlers / browsers** → the `bundler` target (`web/`). webpack 5 and
  Rollup work out of the box; Vite needs `vite-plugin-wasm`.

The same import statement works in both.

### JavaScript / TypeScript usage

```ts
import {
  normalize, normalizeSentence, normalizeWithOptions,
  tnNormalize, tnNormalizeSentence, tnFst, fstLanguages,
  addRule, removeRule, clearRules, ruleCount,
} from "@thuongvovan/text-processing-rs";

// ── ITN: spoken → written ──
normalize("two hundred");                          // "200"
normalizeSentence("I have twenty one apples");     // "I have 21 apples"

// ── TN: written → spoken ──
tnNormalize("$5.50");                              // "five dollars fifty cents"
tnNormalizeSentence("I paid $5 for 23 items");
// "I paid five dollars for twenty three items"

// ── Byte-exact NeMo parity ──
fstLanguages();                                    // ["en"]
tnFst("$2", "en");                                 // "two dollars"
tnFst("$2", "zh");                                 // undefined — not bundled

// ── Custom rules ──
addRule("gee pee tee", "GPT");
normalize("gee pee tee");                          // "GPT"
```

Options are **positional booleans** here, not an object — wasm-bindgen has no
struct with defaults:

```ts
// (input, concatCompoundNumbers, disableBareSecond)
normalizeWithOptions("seven eighty eight", true, false);          // "788"

// (input, concatCompoundNumbers, maxSpanTokens, disableBareSecond)
// maxSpanTokens = 0 means "library default" (16)
normalizeSentenceWithOptions("United seven eighty eight", true, 8, false);
// "United 788"
```

TypeScript declarations ship with the package (`web/text_processing_rs.d.ts`),
so all of the above is typed with no `@types` package.

---

## Python — pip

The repo root carries a `pyproject.toml` (maturin, building
`bindings/python/Cargo.toml`), so pip installs it directly:

```sh
pip install "text-processing-rs @ git+ssh://git@github.com/thuongvovan/text-processing-rs.git"
```

**The URL must use a `/` before `thuongvovan`, not `:`.** The scp-style
shorthand (`git@github.com:thuongvovan/…`) only works for `pip install -e`.
Once you write `ssh://` explicitly, a `:` after the host is parsed as a port
separator, and the command fails with `Could not resolve hostname` rather than
an auth error — easy to misdiagnose.

This compiles the extension **from source** on whatever machine runs the
command; there is no prebuilt wheel. That machine needs a **Rust toolchain**
(`rustc`/`cargo` on `PATH`). pip installs `maturin` itself automatically (it is
declared in `build-system.requires`) but not Rust. Expect a few minutes.

### In Docker

```dockerfile
# syntax=docker/dockerfile:1
FROM python:3.12-slim
RUN apt-get update -qq && apt-get install -y --no-install-recommends \
    git ca-certificates curl build-essential openssh-client
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
ENV PATH="/root/.cargo/bin:${PATH}"
RUN --mount=type=ssh python3 -m pip install \
    "text-processing-rs @ git+ssh://git@github.com/thuongvovan/text-processing-rs.git"
```

Built with `docker build --ssh default -t your-image .`. Three things are easy
to get half-right:

- **`# syntax=docker/dockerfile:1` at the very top is required** —
  `--mount=type=ssh` is a BuildKit feature and Docker will not parse it
  otherwise.
- **`docker build` needs `--ssh default` too.** The `--mount=type=ssh` line
  only *accepts* a forwarded agent; without `--ssh default` the mount has
  nothing to connect to and the build fails with `Error connecting to agent`.
- **Rust must be installed before the `pip install` line.**

### Python usage

Where the Rust core spells out separate functions (`_lang`, `_with_options`,
`_with_max_span`), Python collapses them into keyword arguments.

```python
import text_processing_rs as tp

# ── ITN: spoken → written ──
tp.normalize("two hundred")                            # "200"
tp.normalize_sentence("I have twenty one apples")      # "I have 21 apples"

# ── TN: written → spoken ──
tp.tn_normalize("$5.50")                               # "five dollars fifty cents"
tp.tn_normalize_sentence("I paid $5 for 23 items")
# "I paid five dollars for twenty three items"

# ── Byte-exact NeMo parity ──
tp.fst_languages()                                     # ["en"]
tp.tn_fst("$2", "en")                                  # "two dollars"
tp.tn_fst("$2", "zh")                                  # None — not bundled

# ── Options ──
tp.normalize("seven eighty eight", concat_compound_numbers=True)     # "788"
tp.normalize_sentence("Give me a second", disable_bare_second=True)  # unchanged
tp.normalize_sentence("United seven eighty eight",
                      concat_compound_numbers=True, max_span_tokens=8)

# ── Custom rules ──
tp.add_rule("gee pee tee", "GPT")
tp.normalize("gee pee tee")                            # "GPT"
tp.remove_rule("gee pee tee")                          # True

tp.__version__, tp.version(), tp.LANGUAGES
```

`concat_compound_numbers` and `disable_bare_second` are implemented in the
English pipeline only. Passing either with a non-English `lang` raises
`ValueError` rather than silently doing nothing:

```python
tp.normalize("x", "fr", concat_compound_numbers=True)
# ValueError: concat_compound_numbers=True is only supported for lang='en'
```

Imported as **`text_processing_rs`** (underscores) while the distribution is
named `text-processing-rs` (hyphens) — the usual Python split.

For iterating locally without a git roundtrip:

```sh
pip install maturin
scripts/build_python.sh          # → dist/python/text_processing_rs-*.whl
pip install dist/python/text_processing_rs-*.whl
```

---

## Android — Gradle / Kotlin

Gradle has no "install from a git URL" mechanism, so this is not a one-line
dependency. Two options.

### Composite build (primary) — Gradle builds it from source

Clone or submodule this repo next to your project, then in
**`settings.gradle.kts`**:

```kotlin
includeBuild("../text-processing-rs/android") {
    dependencySubstitution {
        substitute(module("textprocessing:textprocessing")).using(project(":"))
    }
}
```

The `dependencySubstitution` block is required, not optional — Gradle's
automatic substitution matches on the *project's* group/name, not the Maven
coordinates the module publishes under, so it has to be told explicitly. Then:

```kotlin
dependencies { implementation("textprocessing:textprocessing:0.3.0") }
```

Building your app now cross-compiles the Rust core for all four Android ABIs
and regenerates the Kotlin bindings as part of your own build. Whichever
machine runs the build (dev machine or CI) needs `rustup`,
`cargo install cargo-ndk`, and an Android NDK — auto-detected from
`ANDROID_NDK_HOME` / `ANDROID_NDK_ROOT`, `$ANDROID_HOME/ndk/*`, or a Homebrew
install.

The AAR is 6.4 MB for all four ABIs (~2–2.6 MB of stripped native code each,
English grammars included). Trim `abis` in `android/build.gradle.kts` if you
only ship `arm64-v8a`.

### Maven (alternative) — prebuilt AAR, no Rust/NDK needed

Publish once per release with `gradle -p android publish`, then consumers need
no Rust toolchain:

1. Credentials once per machine, in `~/.gradle/gradle.properties`:

   ```properties
   gpr.user=<github-username>
   gpr.key=<PAT with read:packages>
   ```

2. Repository, in `settings.gradle.kts`:

   ```kotlin
   dependencyResolutionManagement {
       repositories {
           maven {
               url = uri("https://maven.pkg.github.com/thuongvovan/text-processing-rs")
               credentials {
                   username = providers.gradleProperty("gpr.user").get()
                   password = providers.gradleProperty("gpr.key").get()
               }
           }
       }
   }
   ```

3. Same dependency line as above.

This is the only platform that needs a personal access token — Swift, npm and
the Android composite build all authenticate through normal git access.

### Kotlin usage

```kotlin
import textprocessing.*

// ── ITN: spoken → written ──
normalize("two hundred")                          // "200"
normalizeSentence("I have twenty one apples")     // "I have 21 apples"

// ── TN: written → spoken ──
tnNormalize("$5.50")                              // "five dollars fifty cents"
tnNormalizeSentence("I paid $5 for 23 items")

// ── Byte-exact NeMo parity ──
fstLanguages()                                    // listOf("en")
tnFst("$2", "en")                                 // "two dollars"
tnFst("$2", "zh")                                 // null — not bundled

// ── Options (data class with defaults) ──
normalizeWithOptions("seven eighty eight",
    NormalizeOptions(concatCompoundNumbers = true))            // "788"
normalizeSentenceWithOptions("Give me a second",
    NormalizeOptions(disableBareSecond = true))

// ── Custom rules ──
addRule("gee pee tee", "GPT")
normalize("gee pee tee")                          // "GPT"
```

The generated Kotlin loads the native library through JNA, which the module
already declares as a dependency.

---

## C / Objective-C

Separate from the four bindings, the crate exposes a plain C ABI behind the
`ffi` feature (`src/ffi.rs`): `nemo_*` symbols, strings freed with
`nemo_free_string`.

```sh
cargo build --release --features "ffi,bundle"
```

Link the resulting static or dynamic library directly. `swift-test/` in this
repo is a working example of consuming it from Swift without the SwiftPM
package.

---

## API reference

The same operations on every platform, named per that platform's convention.

### Both directions

|  | Rust | Swift / Kotlin | Python | JS/TS |
| --- | --- | --- | --- | --- |
| Single expression, ITN | `normalize` | `normalize` | `normalize` | `normalize` |
| Sentence, ITN | `normalize_sentence` | `normalizeSentence` | `normalize_sentence` | `normalizeSentence` |
| Single expression, TN | `tn_normalize` | `tnNormalize` | `tn_normalize` | `tnNormalize` |
| Sentence, TN | `tn_normalize_sentence` | `tnNormalizeSentence` | `tn_normalize_sentence` | `tnNormalizeSentence` |

**Single expression** treats the whole input as one semiotic token.
**Sentence** locates normalizable spans inside running text with a sliding
window (default 16 tokens). When nothing matches, the input comes back
unchanged.

### Language variants

Rust, Swift, Kotlin and JS take a language code as a separate `…Lang`
function; Python takes it as the second positional argument.

| Rust / Swift / Kotlin / JS | Python |
| --- | --- |
| `normalizeWithLang(input, lang)` | `normalize(text, lang)` |
| `normalizeSentenceLang(input, lang)` | `normalize_sentence(text, lang)` |
| `tnNormalizeLang(input, lang)` | `tn_normalize(text, lang)` |
| `tnNormalizeSentenceLang(input, lang)` | `tn_normalize_sentence(text, lang)` |
| `tnNormalizeSentenceWithMaxSpanLang(input, lang, n)` | `tn_normalize_sentence(text, lang, max_span_tokens=n)` |

Codes are `en`, `fr`, `es`, `de`, `zh`, `hi`, `ja`. A code whose language pack
is not in your build falls back to English.

### Options

| Option | Effect | Scope |
| --- | --- | --- |
| `concatCompoundNumbers` | reads consecutive number words as concatenation — `"seven eighty eight"` → `"788"` instead of `"868"`. For flight numbers, room numbers. | English |
| `disableBareSecond` | keeps the bare word `"second"` literal instead of `"2nd"`, so `"give me a second"` survives. Compound ordinals (`"twenty second"` → `"22nd"`) still convert. | English |
| `maxSpanTokens` | sliding-window cap; null/0 uses the default of 16. | sentence mode |

Swift and Kotlin take a `NormalizeOptions` struct/data class with defaults on
every field; Python takes keyword arguments; JS takes positional booleans.

### Parity engine and custom rules

| Purpose | Rust | Swift / Kotlin / JS | Python |
| --- | --- | --- | --- |
| Byte-exact NeMo TN | `tn_fst` | `tnFst` | `tn_fst` |
| Which grammars are bundled | `FST_LANGUAGES` | `fstLanguages()` | `fst_languages()` |
| Is any grammar bundled | — | `hasFstEngine()` | `has_fst_engine()` |
| Add a rule | `custom_rules::add_rule` | `addRule` | `add_rule` |
| Remove a rule | `custom_rules::remove_rule` | `removeRule` | `remove_rule` |
| Clear all rules | `custom_rules::clear_rules` | `clearRules` | `clear_rules` |
| Rule count | `custom_rules::rule_count` | `ruleCount` | `rule_count` |
| Version | — | `version()` | `version()`, `__version__` |

`tnFst` returns null/None/undefined for any language not in `fstLanguages()`,
so a fallback is one line. Custom rules are stored process-globally and
outrank every built-in tagger; they apply to every entry point above.
