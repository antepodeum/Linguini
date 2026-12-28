import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { identifier, pages, readCatalogs } from '../catalog.mjs';
import { hosts, modesFor } from '../hosts.mjs';

// Check the actual server documents and client files independently of Bloom's
// two-language score. The source components define which messages each page uses.
const read = file => readFileSync(file, 'utf8');
const load = file => import(pathToFileURL(file));
const decode = html => html.replaceAll('&#x27;', "'").replaceAll('&#39;', "'")
  .replaceAll('&amp;', '&').replaceAll('&quot;', '"').replaceAll('<!-- -->', '');

function demand(template, next) {
  const components = join(template, next ? '' : 'src', 'components');
  const files = readdirSync(components, { recursive: true })
    .filter(file => file.endsWith('.tsx'))
    .map(file => [file.replaceAll('\\', '/'), read(join(components, file))]);
  return new Map(pages.map(page => {
    const active = files.filter(([file]) => file.startsWith('pages/' + page + '/'));
    const banner = active.some(([, code]) => code.includes('<MockBanner'));
    const layout = files.filter(([file]) => !file.includes('/') && (banner || file !== 'MockBanner.tsx'));
    const keys = new Set();
    for (const [, code] of [...layout, ...active]) {
      for (const [, key, plain] of code.matchAll(/\bm(?:\["([^"]+)"\]|\.(mockBanner))/g)) {
        keys.add(identifier(key ?? plain));
      }
    }
    return [page, [...keys].sort()];
  }));
}

async function verify(framework, mode) {
  const next = framework === 'nextjs';
  const apps = join(process.env.BLOOM, 'apps-benchmark');
  const template = join(apps, framework + '-static', next ? 'paraglide-next-app' : 'paraglide-app');
  const root = join(apps, framework + '-' + mode, 'linguini-app');
  const server = next ? undefined : (await load(join(root, 'dist/server/server.js'))).default;
  const module = join(next ? 'i18n' : 'src', 'messages.server.ts');
  const { pageMessages, layoutMessages } = await load(join(root, module));
  const reference = mode.endsWith('dynamic')
    ? await load(join(apps, framework + '-' + mode.replace('dynamic', 'static'), 'linguini-app', module))
    : null;
  const { inputs } = readCatalogs(join(template, 'messages'));
  const routes = demand(template, next);
  const used = new Set([...routes.values()].flat());
  const phrases = new Set(Object.values(inputs).flatMap(locale => Object.entries(locale)
    .filter(([key]) => used.has(identifier(key))).map(([, text]) => text))
    .filter(text => text.length >= 18 && !text.includes('{')));
  const assets = join(root, next ? '.next/static' : 'dist/client');
  const client = readdirSync(assets, { recursive: true })
    .filter(file => file.endsWith('.js')).map(file => read(join(assets, file))).join('\n');
  for (const phrase of phrases) assert.ok(!client.includes(phrase), 'Client embeds ' + phrase);
  if (next) {
    // The pinned fixture instruments Hero, AboutHeader and Header on mount.
    // Server-only tables and pricing cards should leave no client-side reads.
    for (const name of ['Hero', 'AboutHeader', 'Header']) {
      assert.ok(client.includes(`"${name}"`), mode + ' missing ' + name + ' measurement');
    }
    for (const key of ['results_table_bundle_size', 'pricing_tiers_starter']) {
      assert.ok(used.has(key) && !client.includes(key), mode + ' client reads ' + key);
    }
  }
  for (const [page, keys] of routes) {
    await Promise.all(Object.keys(inputs).map(async locale => {
      const path = '/' + locale + (page === 'home' ? '' : '/' + page);
      const [layout, content] = await Promise.all([layoutMessages(locale), pageMessages[page](locale)]);
      if (reference) {
        assert.deepEqual(layout, reference.layoutMessages(locale), path);
        assert.deepEqual(content, reference.pageMessages[page](locale), path);
      }
      const strings = { ...layout, ...content };
      assert.deepEqual(Object.keys(strings).sort(), keys, path);
      const values = Object.values(strings);
      assert.ok(values.every(value => typeof value === 'string'), path);
      const html = next
        ? read(join(root, '.next/server/app', path + '.html'))
        : await server.fetch(new Request('https://example.test' + path, { headers: { accept: 'text/html' } }))
          .then(response => {
            assert.equal(response.status, 200, path);
            return response.text();
          });
      const body = decode(html.replace(/<script[^>]*>[^]*?<\/script>/g, ''));
      assert.ok(body.includes('<html lang="' + locale + '"'), path);
      assert.match(body, /<h1[^>]*>.+?<\/h1>/s, path);
      assert.ok(Object.values(content).some(text => text.length >= 18 && body.includes(text)), path);
      const payload = decode(html);
      for (const phrase of phrases) {
        if (payload.includes(phrase)) {
          assert.ok(values.some(text => text.includes(phrase)), path + ' includes ' + phrase);
        }
      }
    }));
  }
  console.error(framework, mode, pages.length * Object.keys(inputs).length, 'server documents verified');
}

const host = process.argv[2];
assert.ok(host === 'nextjs' || host === 'tanstack');
for (const mode of modesFor(host)) await verify(hosts[host][0], mode);
