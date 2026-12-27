import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderExamples } from './render-examples.mjs';
import { examples } from '../examples/checkout.mjs';
import { examplesHash } from '../src/lib/server/highlight-render.mjs';

const siteRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const output = join(siteRoot, '.svelte-kit/linguini');
mkdirSync(output, { recursive: true });
const native = JSON.parse(readFileSync(join(output, 'native-highlights.json'), 'utf8'));
if (native.version !== 1 || native.sourceHash !== examplesHash(examples)) {
  throw new Error('Native highlight artifacts are stale. Run pnpm highlight:build.');
}
const codeBlocks = await renderExamples(examples, native.highlights);
writeFileSync(join(output, 'highlights.json'), JSON.stringify({ version: 1, sourceHash: examplesHash(examples), codeBlocks }));
console.log('Rendered site examples from shared Rust highlight artifacts.');
