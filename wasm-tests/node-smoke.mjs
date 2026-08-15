// Smoke test for the committed npm payload. Loads web/node/ through a genuine
// CommonJS `require()` — the exact path Node consumers take via package.json's
// "exports" "node" condition — so a broken sync (or a bundler-target file
// landing in web/node/) fails here rather than in a consumer's project.
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const wasm = require('../web/node/text_processing_rs.js');

function assertEqual(actual, expected, message) {
  if (actual !== expected) {
    throw new Error(`${message}: expected "${expected}", got "${actual}"`);
  }
}

function assertTrue(condition, message) {
  if (!condition) {
    throw new Error(message);
  }
}

assertEqual(wasm.normalize('two hundred'), '200', 'normalize should convert spoken numbers');
assertEqual(
  wasm.normalizeWithLang('two hundred', 'en'),
  '200',
  'normalizeWithLang should work'
);
assertEqual(
  wasm.normalizeSentence('I have twenty one apples'),
  'I have 21 apples',
  'normalizeSentence should convert spans'
);
// French is not in the shipped bundle (see the `bundle` feature in
// Cargo.toml), so a French code must fall back to English rather than fail —
// which for this input means leaving it untouched.
assertEqual(
  wasm.normalizeSentenceLang("j'ai vingt et un ans", 'fr'),
  "j'ai vingt et un ans",
  'an unbundled language falls back to English'
);
assertEqual(
  wasm.normalizeWithOptions('seven eighty eight', true, false),
  '788',
  'normalizeWithOptions should honor concatCompoundNumbers'
);
assertEqual(wasm.tnNormalize('$5.50'), 'five dollars fifty cents', 'tnNormalize should work');
assertEqual(
  wasm.tnNormalizeSentence('I paid $5 for 23 items'),
  'I paid five dollars for twenty three items',
  'tnNormalizeSentence should convert spans'
);

// The web bundle ships English parity grammars (see the `bundle` feature in
// Cargo.toml); if that ever stops being true this fails rather than silently
// diverging from the other platforms.
assertEqual(
  wasm.fstLanguages().join(','),
  'en',
  'fstLanguages should report exactly the bundled grammars'
);
assertEqual(wasm.tnFst('$2', 'en'), 'two dollars', 'tnFst should give NeMo-exact output');
assertTrue(wasm.tnFst('$2', 'zh') === undefined, 'tnFst returns undefined for an unbundled language');

wasm.clearRules();
assertEqual(wasm.ruleCount(), 0, 'ruleCount starts at 0');
wasm.addRule('gee pee tee', 'GPT');
assertEqual(wasm.ruleCount(), 1, 'ruleCount increments');
assertEqual(wasm.normalize('gee pee tee'), 'GPT', 'custom rules should apply');
assertTrue(wasm.removeRule('gee pee tee'), 'removeRule should return true when found');
assertEqual(wasm.ruleCount(), 0, 'rule removed');
assertTrue(!wasm.removeRule('gee pee tee'), 'removeRule should return false when missing');

console.log('WASM node smoke test passed');
