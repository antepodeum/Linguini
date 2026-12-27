import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { examples } from '../examples/checkout.mjs';
import { examplesHash } from '../src/lib/server/highlight-render.mjs';
import { nativeHighlights } from './native-highlights.mjs';

const siteRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const output = join(siteRoot, '.svelte-kit/linguini');
mkdirSync(output, { recursive: true });
const highlights = nativeHighlights(examples);
const artifact = join(output, 'native-highlights.json');
const content = JSON.stringify({ version: 1, sourceHash: examplesHash(examples), highlights }) + '\n';
writeFileSync(artifact, content);
console.log('Generated site highlights with the shared Rust language pipeline.');
