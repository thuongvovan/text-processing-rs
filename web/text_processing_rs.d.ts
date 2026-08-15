/* tslint:disable */
/* eslint-disable */

export function addRule(spoken: string, written: string): void;

export function clearRules(): void;

/**
 * Language codes whose NeMo parity grammars this build embeds, i.e. exactly
 * the codes for which `tnFst` can return a value. Empty when the web bundle
 * was built without any `fst-*` feature.
 */
export function fstLanguages(): string[];

export function normalize(input: string): string;

export function normalizeSentence(input: string): string;

export function normalizeSentenceLang(input: string, lang: string): string;

/**
 * Unified sentence normalize. `concatCompoundNumbers` mirrors the
 * single-expression flag; `maxSpanTokens == 0` means "use library default"
 * (16). `disableBareSecond=true` keeps phrases like `"give me a second"`
 * literal (issue #22).
 */
export function normalizeSentenceWithOptions(input: string, concat_compound_numbers: boolean, max_span_tokens: number, disable_bare_second: boolean): string;

export function normalizeWithLang(input: string, lang: string): string;

/**
 * Unified single-expression normalize. `concatCompoundNumbers=true` reads
 * consecutive number words as concatenation rather than addition, e.g.
 * `"thirty five sixty two"` → `"3562"`, `"seven eighty eight"` → `"788"`.
 * `disableBareSecond=true` blocks the bare word `"second"` from converting
 * to `"2nd"` (issue #22).
 */
export function normalizeWithOptions(input: string, concat_compound_numbers: boolean, disable_bare_second: boolean): string;

export function removeRule(spoken: string): boolean;

export function ruleCount(): number;

/**
 * Initialize panic hook for better error messages in browser devtools.
 */
export function set_panic_hook(): void;

/**
 * Byte-exact NeMo Text Normalization through the compiled-FST engine.
 *
 * Returns `undefined` when this build embeds no grammar for `lang` — check
 * `fstLanguages()` — so callers can fall back to `tnNormalizeLang`.
 */
export function tnFst(input: string, lang: string): string | undefined;

export function tnNormalize(input: string): string;

export function tnNormalizeLang(input: string, lang: string): string;

export function tnNormalizeSentence(input: string): string;

export function tnNormalizeSentenceLang(input: string, lang: string): string;

export function tnNormalizeSentenceWithMaxSpan(input: string, max_span_tokens: number): string;

export function tnNormalizeSentenceWithMaxSpanLang(input: string, lang: string, max_span_tokens: number): string;
