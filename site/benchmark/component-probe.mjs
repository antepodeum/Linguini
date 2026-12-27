import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

// The pinned probe mistakes React Router's "/*" path for a block comment.
// Keep Bloom's stripping policy but take comment ranges from its own parser.
export function stripComments(code, parse) {
  const { comments, errors } = parse('component.js', code);
  if (errors.length) throw new Error(errors[0].message);
  let result = '';
  let offset = 0;
  for (const { type, start, end, value } of comments) {
    const prefix = code.slice(code.lastIndexOf('\n', start - 1) + 1, start);
    if (type === 'Line' && !value.startsWith('#') && prefix.trim()) continue;
    result += code.slice(offset, start);
    offset = end;
  }
  return result + code.slice(offset);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const file = join(process.env.BLOOM, 'test-utils/src/measure-components.ts');
  const source = readFileSync(file, 'utf8');
  const start = source.indexOf('    renderChunk(code) {', source.indexOf('name: "strip-comments"'));
  const end = source.indexOf('\n    },', start);
  assert.ok(start > 0 && end > start && source.slice(start, end).includes('Strip standard block comments'));
  writeFileSync(file, [
    'import { parseSync } from "rolldown/utils";',
    `import { stripComments } from ${JSON.stringify(import.meta.url)};`,
    source.slice(0, start) + '    renderChunk(code) {\n      return stripComments(code, parseSync);' + source.slice(end),
  ].join('\n'));
}
