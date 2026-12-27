import { parseSync } from 'rolldown/utils';

// Bloom's regex mistakes React Router's "/*" path for a block comment.
// Keep the original policy and use the bundler's actual comment ranges.
function stripComments(code: string) {
  const { comments, errors } = parseSync('component.js', code);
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
