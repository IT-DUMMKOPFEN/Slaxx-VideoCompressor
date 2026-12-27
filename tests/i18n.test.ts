// every text, error code and help topic exists in German and English
import { de, en } from '../src/lib/strings.ts';
import { HELP } from '../src/content/help.ts';
import { readFileSync, readdirSync } from 'node:fs';
import assert from 'node:assert/strict';

assert.deepEqual(Object.keys(en).sort(), Object.keys(de).sort());
for (const d of [de, en]) for (const [k, v] of Object.entries(d)) assert.ok(v.trim(), `${k} empty`);
const rust = readdirSync('src-tauri/src').map((f) => readFileSync(`src-tauri/src/${f}`, 'utf8')).join('');
for (const [, c] of rust.matchAll(/"(E_[A-Z]+)\|/g)) assert.ok(`err.${c}` in de, `missing err.${c}`);
const svelte = ['src/App.svelte', ...readdirSync('src/components').map((f) => `src/components/${f}`)].map((f) => readFileSync(f, 'utf8')).join('');
for (const [, k] of svelte.matchAll(/\bt\('([^']+)'/g)) assert.ok(k in de, `missing text ${k}`);
for (const h of HELP) for (const l of ['de', 'en'] as const) assert.ok(h.title[l] && h.body[l].length > 50, h.id);
console.log(`i18n ok – ${Object.keys(de).length} texts, ${HELP.length} help topics`);
