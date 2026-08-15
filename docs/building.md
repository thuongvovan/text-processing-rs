# Building, and choosing what ships

How the four platform artifacts are produced, how to change which languages
they contain, and what to run before tagging a release. For installing and
using the library, see [installation.md](installation.md).

- [The one knob](#the-one-knob)
- [Adding a language](#adding-a-language)
- [Feature reference](#feature-reference)
- [The four build paths](#the-four-build-paths)
- [Release checklist](#release-checklist)
- [Verifying a build](#verifying-a-build)
- [Known build hazards](#known-build-hazards)

---

## The one knob

Every binding — Apple, Web, Android, Python — builds the **same** Cargo
feature set, and that set is one line in the workspace `Cargo.toml`:

```toml
bundle = ["fst-en"]
```

Nothing else selects languages. The four build paths all pass
`--no-default-features --features bundle` (Python through its crate's
`default`, because pip cannot pass `--features`), so editing that line changes
all four platforms and nothing else needs to be touched.

Today it means:

- **English rule taggers**, ITN and TN. These are always compiled — they are
  the fallback for every unrecognized language code — so there is no `lang-en`
  feature to add or remove.
- **`fst-en`**: NeMo's compiled English grammars, 1.19 MB embedded gzipped,
  which is what makes `tnFst(…, "en")` byte-exact with
  `Normalizer(lang="en", deterministic=True)`.

Everything else is out. A request for another language falls back to English
rather than failing, and `tnFst` returns null for it.

Plain `cargo build` / `cargo test` is unaffected: the crate's own `default`
feature is `langs-all`, so day-to-day development and the full test suite
still see all seven languages. Only the bindings take the narrow bundle.

---

## Adding a language

Say you want Japanese.

**1. Add its features to the bundle.** A language has two independent halves —
add either or both:

```toml
bundle = ["fst-en", "lang-ja", "fst-ja"]
```

- `lang-ja` — the rule-based ITN + TN taggers. Required for
  `normalizeSentenceLang(…, "ja")` to do anything.
- `fst-ja` — NeMo's compiled grammars, i.e. `tnFst(…, "ja")`. TN only.

**2. Rebuild the committed artifacts.**

```sh
scripts/build.sh
```

**3. Verify and commit.**

```sh
cargo test --no-default-features --features "ffi,bundle"
npm test
git status          # apple/, web/, package.json changed
```

Android and Python need no rebuild here — both compile from source on the
consumer's machine and will pick the new bundle up automatically.

### Every value `bundle` accepts

Fifteen features, all verified to compile on their own. Anything not in this
list either is not a language choice or does not exist.

| Feature | Direction | Gives you |
| --- | --- | --- |
| `lang-de` | ITN + TN | German rule-based taggers |
| `lang-es` | ITN + TN | Spanish rule-based taggers |
| `lang-fr` | ITN + TN | French rule-based taggers |
| `lang-hi` | ITN + TN | Hindi rule-based taggers |
| `lang-ja` | ITN + TN | Japanese rule-based taggers |
| `lang-zh` | ITN + TN | Chinese rule-based taggers |
| `langs-all` | ITN + TN | all six of the above |
| `fst-de` | TN only | German NeMo grammars → `tnFst(…, "de")` |
| `fst-en` | TN only | English NeMo grammars → `tnFst(…, "en")` |
| `fst-es` | TN only | Spanish NeMo grammars |
| `fst-fr` | TN only | French NeMo grammars |
| `fst-hi` | TN only | Hindi NeMo grammars |
| `fst-ja` | TN only | Japanese NeMo grammars |
| `fst-zh` | TN only | Chinese NeMo grammars |
| `fst-engine` | TN only | all seven grammar sets |

There is deliberately **no `lang-en`**: the English taggers are always
compiled, because they are the fallback for every unrecognized language code.
So English ITN and rule-based English TN are in every build for free, and
`fst-en` only adds the byte-exact parity path on top.

`ffi`, `wasm`, `_fst` and `default` are also features of this crate but are not
language choices and do not belong in `bundle` — see
[Feature reference](#feature-reference).

### Which half you actually want

The two halves are not interchangeable, and for most languages the choice is
not close. Measured against NVIDIA NeMo's own test fixtures
(`tests/parity_baseline.tsv`, regenerate with `cargo run --example parity`):

| Language | `lang-*` → ITN | `lang-*` → TN | `fst-*` → TN | Grammar cost |
| --- | --- | --- | --- | --- |
| en | 100% *(always in)* | 91% *(always in)* | **byte-exact** | 1.19 MB |
| de | 100% | 20% | **byte-exact** | 897 KB |
| es | 96% | 27% | **byte-exact** | 2.78 MB |
| fr | 100% | 60% | **byte-exact** | 190 KB |
| hi | 99% | 2% | **byte-exact** | 1.87 MB |
| ja | 100% | 0% | **byte-exact** | 80 KB |
| zh | 100% | 7% | **byte-exact** | 159 KB |
| *all seven* | | | | 7.18 MB |

The `lang-*` columns are pass rates against NeMo's `test_cases_*.txt` fixtures.
"Byte-exact" means the `fst-*` path reproduces
`Normalizer(lang=…, deterministic=True)` output exactly, verified per release
by `cargo test --release --features fst-engine --test fst_parity`. English TN
tops out at 91% rather than 100% because those fixture files aggregate several
NeMo modes that contradict each other — NeMo's own normalizer scores 94.5% on
them; see [NEMO_PARITY.md](NEMO_PARITY.md).

Read off that table:

- **Need ITN (spoken → written) for a language?** Take `lang-*`. It is at
  96–100% everywhere and costs no grammar data at all. `fst-*` does not help;
  the parity engine is TN-only.
- **Need TN (written → spoken) for a language?** Take `fst-*`. Outside English
  and French the rule-based TN path is not usable: for zh, ja and hi it emits
  romanized text (`123` → `yi bai er shi san` rather than `一百二十三`), and
  for de and es it drops diacritics (`fuenf` rather than `fünf`).
- **Need both?** Take both. `lang-ja` handles ITN and gives a rule-based
  fallback, `fst-ja` handles TN correctly.
- **`fst-*` without `lang-*`** is a sensible combination when TN is all you
  need: byte-exact TN with no rule-based taggers for that language taking up
  space, and `normalizeSentenceLang(…, lang)` falling back to English.
- **`lang-*` without `fst-*`** is right for ITN-only use, e.g. post-processing
  ASR output.

### What each language covers

Which semiotic classes the rule-based taggers implement. `fst-*` needs no such
table: it runs NeMo's own grammars, so it covers whatever NeMo covers.

| | ITN classes | TN classes |
| --- | --- | --- |
| en | cardinal, date, decimal, electronic, fraction, measure, money, ordinal, punctuation, telephone, time, whitelist, word | address, cardinal, date, decimal, electronic, fraction, math, measure, money, ordinal, range, roman, serial, telephone, time, whitelist, word |
| de, es, fr | same 13 as en | cardinal, date, decimal, electronic, measure, money, ordinal, telephone, time, whitelist |
| hi | address, cardinal, date, decimal, fraction, measure, money, ordinal, telephone, time, whitelist, word | same 10 |
| zh | cardinal, date, decimal, fraction, money, ordinal, time, whitelist, word | same 10 |
| ja | cardinal, date, decimal, fraction, ordinal, time | same 10 |

Two architectural differences worth knowing when you enable one of these:

- `fr`, `de`, `es` use **expression-level** taggers, scanned across a sentence
  with the same sliding window English uses, so `maxSpanTokens` applies.
- `hi`, `ja`, `zh` use **sentence-scanning** taggers that replace spans in
  place across the whole input, so `maxSpanTokens` has no effect on them.

### What a language costs

Grammar size is the dominant cost and varies by an order of magnitude:

| feature | grammars |
| --- | --- |
| `fst-ja` | 80 KB |
| `fst-zh` | 159 KB |
| `fst-fr` | 190 KB |
| `fst-de` | 897 KB |
| `fst-en` | 1.19 MB |
| `fst-hi` | 1.87 MB |
| `fst-es` | 2.78 MB |
| `fst-engine` (all seven) | 7.18 MB |

That number is paid **per architecture**, which lands unevenly:

| Platform | Multiplier | Effect of adding `fst-es` (2.78 MB) |
| --- | --- | --- |
| Apple XCFramework | 5 architectures | ~+14 MB committed to git |
| Android AAR | 4 ABIs | ~+11 MB in every APK |
| Web `.wasm` | 1 | ~+2.8 MB download (grammars are already gzip, so HTTP compression does not help) |
| Python | 1, built locally | install time only |

Rule taggers (`lang-*`) are code rather than data and cost far less — the six
non-English packs together are roughly 26k lines of Rust.

If one platform genuinely needs a different set from the others, override it
per build rather than widening the shared bundle:

```sh
FEATURES=fst-engine scripts/build_apple.sh   # everything, this build only
FEATURES= scripts/build_web.sh               # English rule taggers, no grammars
```

Be deliberate about that: the moment two platforms carry different sets, the
same input can produce different output on each, which is exactly what the
shared bundle exists to prevent.

---

## Feature reference

| Feature | Meaning |
| --- | --- |
| `bundle` | **the knob** — what every binding ships |
| `default` = `langs-all` | all seven languages, for `cargo build` / `cargo test` |
| `lang-de` … `lang-zh` | rule-based ITN + TN taggers for one language |
| `langs-all` | all six non-English language packs |
| `fst-de` … `fst-zh` | NeMo parity grammars for one language (TN only) |
| `fst-engine` | all seven grammar sets |
| `_fst` | private; the rustfst engine, pulled in by any single `fst-*` |
| `ffi` | C ABI (`src/ffi.rs`) |
| `wasm` | wasm-bindgen surface (`src/wasm.rs`) |

There is no `lang-en`: English is unconditional.

Two runtime helpers report what a build actually contains, which is how a
running app (or a bug report) can tell bundles apart:

```
fstLanguages()   →  ["en"]     which grammars are embedded
hasFstEngine()   →  true       whether any are
```

---

## The four build paths

| Platform | Command | Output | Committed? |
| --- | --- | --- | --- |
| Apple | `scripts/build_apple.sh` | `apple/TextProcessing.xcframework` + `apple/Sources/` | **yes** |
| Web | `scripts/build_web.sh` | `web/`, `web/node/`, root `package.json` | **yes** |
| Android | `gradle -p android assembleRelease` | AAR | no |
| Python | `scripts/build_python.sh` | `dist/python/*.whl` | no |

`scripts/build.sh` runs the two that produce committed artifacts, which is the
release flow. Apple and Web ship prebuilt, so **their output must be
regenerated and committed whenever the Rust core changes** — otherwise
consumers get a stale binary. CI enforces this for the Swift wrapper by
rebuilding and failing on `git diff --exit-code -- apple/Sources`.

Android and Python have nothing to commit: both compile at the consumer's
install time.

### Requirements

| Path | Needs |
| --- | --- |
| `build_apple.sh` | macOS, Xcode CLT (`xcodebuild`, `lipo`, `install_name_tool`, `codesign`) |
| `build_web.sh` | `cargo install wasm-pack`, `jq` |
| Android | `rustup`, `cargo install cargo-ndk`, an Android NDK, JDK 17 |
| `build_python.sh` | `pip install maturin` |

`build_apple.sh` exits **2** (not 1) when the Xcode tools are missing, so
`build.sh` can tell "not on macOS" apart from a real compile failure and skip
Apple instead of aborting — which is what lets the web payload be rebuilt from
Linux or CI.

### Apple specifics

Slices built (edit `SLICES` in the script to add more):

```
ios       aarch64-apple-ios                              device
ios-sim   aarch64-apple-ios-sim + x86_64-apple-ios       simulator, fat
macos     aarch64-apple-darwin + x86_64-apple-darwin     fat
```

The XCFramework holds **dynamic** frameworks, not static libraries: a static
slice carries every object file the linker might need, a dynamic one is
already linked and stripped, which is what keeps the artifact small enough to
commit. Each binary is stripped, given an `@rpath` install name, and ad-hoc
re-signed — mandatory on arm64, since `install_name_tool` and `strip`
invalidate the existing signature.

### Android specifics

The Gradle module builds the Rust core itself as part of the consumer's build.
Two cleanups happen after `cargo ndk` and are worth knowing about, because
both are silent size regressions if they ever break:

- cargo-ndk copies **every** `.so` cargo emitted, and the core crate declares
  `crate-type = [..., "cdylib"]`, so a `libtext_processing_rs.so` nothing loads
  is produced alongside the real one — ~10 MB of dead weight per ABI. The
  build deletes it.
- The remaining library is stripped with the NDK's `llvm-strip`. AGP's own
  strip step does not reach libraries injected through a `jniLibs` source dir,
  and an unstripped Rust cdylib is ~12 MB per ABI against ~1.5 MB stripped.

---

## Release checklist

```sh
# 1. Everything green, in every feature mode the bindings can be built in
cargo test                                                   # all languages
cargo test --no-default-features --features "ffi,bundle"     # what ships
cargo test --no-default-features                             # nothing optional
cargo test --release --features fst-engine --test fst_parity # all grammars
cargo fmt --all --check

# 2. NeMo parity did not regress (needs a NeMo-text-processing checkout)
NEMO_DIR=/path/to/NeMo-text-processing cargo run --release --example parity

# 3. Regenerate the committed artifacts
scripts/build.sh

# 4. Smoke-test the payload that just got written
npm test

# 5. Bump the version in one place — [workspace.package] in Cargo.toml —
#    then review, commit, tag
git status
```

Version lives in `[workspace.package] version` and is inherited by both
binding crates; `android/build.gradle.kts` reads it back out of `Cargo.toml`,
and `scripts/build_apple.sh` stamps it into the framework `Info.plist`.

---

## Verifying a build

Three checks worth knowing, because each catches a class of failure that
otherwise ships silently.

**Which grammars actually made it in.** Feature flags can be right while the
linker drops the data — dead-code elimination removes an embedded grammar if
nothing references it. Search the artifact for a grammar's own bytes:

```python
import pathlib
sig = pathlib.Path("grammars/en/classify.fst.gz").read_bytes()
blob = pathlib.Path("web/text_processing_rs_bg.wasm").read_bytes()
print(sig[len(sig)//2 : len(sig)//2 + 64] in blob)   # True if embedded
```

This is not hypothetical: building with `fst-en` but without exporting
`tnFst` from `src/wasm.rs` produced a `.wasm` only 428 bytes larger, because
the whole engine was eliminated.

**That the platforms still agree.** Run one corpus through the installed
Python, Node and Swift bindings and diff the outputs — they should be
byte-identical, since all three call the same core with the same features.

**That an unbundled language falls back rather than fails.**
`normalizeSentenceLang(x, "fr")` in an English-only build must return `x`
unchanged, and `tnFst(x, "fr")` must return null. The Node smoke test and the
CI Python smoke test both assert this.

---

## Known build hazards

Four things in this repo that look like bugs but are deliberate; each is also
commented at its site.

**`debug = 1` in `[profile.release]`.** Not a debugging aid. Without
debuginfo, this crate's optimized cdylib trips a macOS-linker bug on current
Xcode toolchains: the Python extension links fine, then fails at `import`
with `mis-aligned LINKEDIT string pool`. Reproduced with both fat and thin
LTO; only restoring debuginfo fixes it. It has to live on `release` rather
than a dedicated profile because that is the profile `pip install` uses —
maturin's PEP 517 backend has no pyproject knob to choose another. The cost is
nil where it would matter: wasm-pack strips it (the `.wasm` is byte-identical)
and `build_apple.sh` strips the framework binary.

**`.cargo/config.toml` sets a `getrandom` cfg for wasm32.** `rustfst` depends
on `getrandom`, which refuses to build for `wasm32-unknown-unknown` unless
told which backend to use — and it fails with `compile_error!`, not a link
error, so the web build breaks the moment any `fst-*` feature enters the
bundle. The `wasm_js` *feature* alone is not enough; the cfg flag is also
required.

**The Python crate's `[lib] name` is `text_processing_py`, not
`text_processing_rs`.** The importable name comes from `module-name` in
`pyproject.toml` and `#[pyo3(name = …)]` on the `#[pymodule]`. Naming the lib
target after the core crate makes two targets write the same
`target/release/libtext_processing_rs.dylib`, a filename collision cargo warns
about today and plans to make a hard error.

**Per-language `#[cfg]`s live only in `src/lib.rs`.** `tn_fst` and
`FST_LANGUAGES` are defined in the core and every binding forwards to them.
An earlier version duplicated the dispatch into each binding crate, where
`cfg!(feature = "_fst")` silently evaluated to `false` — `_fst` is the *core's*
feature, not the binding's — so `tnFst` returned null everywhere while looking
correct.
