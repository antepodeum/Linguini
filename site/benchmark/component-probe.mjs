import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const file = join(process.env.BLOOM, 'test-utils/src/measure-components.ts');
const source = readFileSync(file, 'utf8');
const start = source.indexOf('    renderChunk(code) {', source.indexOf('name: "strip-comments"'));
const end = source.indexOf('\n    },', start);
assert.ok(start > 0 && end > start && source.slice(start, end).includes('Strip standard block comments'));
const helper = readFileSync(new URL('./strip-comments.ts', import.meta.url), 'utf8');
writeFileSync(file, helper + source.slice(0, start)
  + '    renderChunk(code) {\n      return stripComments(code);' + source.slice(end));
