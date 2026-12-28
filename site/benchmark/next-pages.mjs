import assert from 'node:assert/strict';
import { basename } from 'node:path';
import { pages } from './catalog.mjs';

// Keep Bloom's dynamic component imports and all mount instrumentation. Only
// components that render plain markup can stay entirely on the server.
export function nextPages() {
  const props = new Map();

  function component(file, code, fields) {
    const name = basename(file, '.tsx');
    const source = code
      .replace(/import \{ useMessages \} from .*;\n/, '')
      .replace('  const l = useMessages();', '')
      .replace(/function (\w+)\(\)/, 'function $1({ messages: l }: { messages: Record<string, string> })')
      .replace('<MockBanner />', '<MockBanner messages={l} />');
    assert.match(source, /messages: l/, file);
    assert.doesNotMatch(source, /useMessages/, file);
    const client = /^import (?!MockBanner )|\buse[A-Z]\w*\(|\bon[A-Z]\w*=/m.test(source);
    const selected = Array.from(fields, field => `${field}: messages.${field}`);
    props.set(name, client ? `{ ${selected.join(', ')} }` : 'messages');
    return client ? source : source.replace('"use client";', '').trimStart();
  }

  function link({ read, put }, dynamic) {
    const wait = dynamic ? 'await ' : '';
    const layout = 'app/[locale]/layout.tsx';
    put(layout, `import { MessagesProvider } from "../../i18n/bindings";
import { layoutMessages } from "../../i18n/messages.server";
` + read(layout)
      .replace('<AppProviders>', `<AppProviders><MessagesProvider value={${wait}layoutMessages(locale)}>`)
      .replace('</AppProviders>', '</MessagesProvider></AppProviders>'));
    for (const page of pages) {
      const home = page === 'home';
      const path = 'app/[locale]/' + (home ? '' : page + '/') + 'page.tsx';
      const root = home ? '../..' : '../../..';
      const code = read(path)
        .replace(/export default function (\w+)\(\) \{/, `export default async function $1({ params }: { params: Promise<{ locale: string }> }) {
  const locale = await getLocale(params);
  const messages = ${wait}pageMessages.${page}(locale);`)
        .replace(/<(\w+) \/>/g, (tag, name) =>
          props.has(name) ? `<${name} messages={${props.get(name)}} />` : tag);
      assert.match(code, /const messages = /, path);
      assert.match(code, /messages=\{/, path);
      put(path, `import { createNextLinguini } from "@antepodeum/linguini-next";
import { pageCatalog } from "${root}/i18n/client";
import { pageMessages } from "${root}/i18n/messages.server";
const { getLocale } = createNextLinguini(pageCatalog());
` + code);
    }
  }

  return { component, link, props };
}
