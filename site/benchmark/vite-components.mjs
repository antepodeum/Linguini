import assert from 'node:assert/strict';
import { identifier } from './catalog.mjs';

export function reactMessages(source, keys) {
  const result = source
    // The compiler fills missing locale entries from English. A known message
    // always exists, so the component's second English copy is unreachable.
    .replace(/\bm\["([^"]+)"\]\s*\?\s*m\["\1"\]\(\)\s*:\s*"(?:[^"\\]|\\.)*"/g, 'm["$1"]()')
    .replace('const MockBanner = () => (', 'function MockBanner() { return (')
    .replace(');\n\nexport default MockBanner;', '); }\n\nexport default MockBanner;')
    .replace(/((?:export default )?function [A-Z]\w*\([^)]*\) \{)/, '$1\n  const { l } = useLinguini();')
    .replace(/\bm(?:\["([^"]+)"\]|\.(mockBanner))\s*(\(\))?/g, (_, key, banner) => {
      const field = key ?? banner;
      assert.ok(keys.includes(field), field);
      return 'l.' + identifier(field);
    });
  assert.match(result, /const \{ l \} = useLinguini\(\)/);
  return result;
}

export function linkComponent(source, host, keys) {
  const binding = /import (?:\* as m|\{ m \}) from "([^"]+?)paraglide\/messages(?:\.js)?";/;
  if (!binding.test(source)) return source;
  const vue = host === 'vue';
  let code = source.replace(binding, 'import { useLinguini } from "$1bindings";');
  if (host === 'react') return reactMessages(code, keys);
  if (vue) {
    code = code.replace(/import \{ useLinguini \} from ".*";/, '$&\nconst current = useLinguini();');
    // The Paraglide fixtures rebuild setup-time lists by remounting the entire layout.
    code = code.replace(/\/\/ Explicit calls keep[^\n]*\n\/\/ tree remounts[^\n]*\n(const \w+ = )(\[[^]*?\n\](?: as const)?);/,
      'import { computed as translatedList } from "vue";\n$1translatedList(() => $2);');
    assert.doesNotMatch(code, /tree remounts/);
  } else {
    code = code.replace(/export default function [A-Z]\w*\([^)]*\) \{/, '$&\n  const current = useLinguini();')
      .replace('const faqs = faqNums.map', 'const faqs = () => faqNums.map')
      .replace('each={faqs}', 'each={faqs()}')
      .replace(/\(m\[`faq_list_([qa])\$\{i\}` as keyof typeof m\] as any\)\?\.\(\)/g,
        'current().l[`faq_list_$1${i}`]');
  }
  const template = code.indexOf('<template>');
  return code.replace(/\bm\.(\w+)\(\)|\bm\.(themeToggle_labelOther)\(/g,
    (_, key, fn, offset) => {
      assert.ok(keys.includes(key ?? fn), key ?? fn);
      const ref = vue ? (offset < template ? 'current.value' : 'current') : 'current()';
      return ref + '.l.' + identifier(key ?? fn) + (fn ? '(' : '');
    });
}
