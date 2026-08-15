/* @ts-self-types="./text_processing_rs.d.ts" */
import * as wasm from "./text_processing_rs_bg.wasm";
import { __wbg_set_wasm } from "./text_processing_rs_bg.js";

__wbg_set_wasm(wasm);
wasm.__wbindgen_start();
export {
    addRule, clearRules, fstLanguages, normalize, normalizeSentence, normalizeSentenceLang, normalizeSentenceWithOptions, normalizeWithLang, normalizeWithOptions, removeRule, ruleCount, set_panic_hook, tnFst, tnNormalize, tnNormalizeLang, tnNormalizeSentence, tnNormalizeSentenceLang, tnNormalizeSentenceWithMaxSpan, tnNormalizeSentenceWithMaxSpanLang
} from "./text_processing_rs_bg.js";
