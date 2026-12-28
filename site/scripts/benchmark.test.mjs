import assert from 'node:assert/strict';
import test from 'node:test';
import { existsSync, readFileSync } from 'node:fs';
import { frameworks, libraries } from '../src/lib/benchmarks/libraries.ts';
import { compare, reports } from '../src/lib/benchmarks/report.ts';
import { checkDelivery, checkSamples } from '../benchmark/samples.mjs';
import { pages } from '../benchmark/catalog.mjs';
import { libraryId, modesFor } from '../benchmark/hosts.mjs';
import { includePageReader, probes } from '../benchmark/probes.mjs';
import { fixture } from '../benchmark/vite-app.mjs';
import { reactMessages } from '../benchmark/vite-components.mjs';
import { componentCatalogs } from '../benchmark/component-catalogs.mjs';

const initial = { host: 'svelte', commit: 'abc', rows: [] };

const comparisons = ['nextjs', 'react', 'solid', 'svelte', 'tanstack', 'vue'];
const serverRuns = ['nuxt', 'sveltekit'];
const published = host => JSON.parse(readFileSync(new URL('../src/lib/benchmarks/data/' + host + '.json', import.meta.url)));

test('the six ranked reports cover every strategy and have distinct identities in each chart', () => {
  const revisions = new Set();
  assert.deepEqual(Object.keys(frameworks).sort(), [...comparisons, ...serverRuns].sort());
  for (const host of comparisons) {
    const report = published(host);
    assert.equal(report.ssr, undefined);
    assert.equal(report.host, host);
    revisions.add(report.commit);
    const modes = new Set(report.rows.map(row => row.mode));
    assert.deepEqual(modes, new Set(['base', 'static', 'dynamic', ...(
      host === 'svelte' || host === 'react' ? [] : ['scoped-static', 'scoped-dynamic']
    )]));
    for (const mode of modes) {
      if (mode === 'base') continue;
      const { rows } = compare(report, mode, 2);
      assert.equal(rows.filter(row => row.id === 'linguini').length, 1);
      assert.equal(rows.filter(row => row.id === 'base').length, 1);
      assert.equal(new Set(rows.map(row => libraries[row.id].color)).size, rows.length);
      for (const row of rows) {
        assert.equal(row.values.length, 8);
        if (row.id === 'base') continue;
        const { icon } = libraries[row.id];
        assert.ok(icon && existsSync(new URL('../static/icons/' + icon, import.meta.url)), row.id);
        if (row.unavailable) assert.ok(row.values.every(value => value === null));
        else assert.match(row.version, /^\d+\.\d+\.\d+/);
      }
    }
  }
  assert.equal(revisions.size, 1);
});

test('server reports compare one page-scoped adapter with its own baseline without awarding a rank', () => {
  for (const host of serverRuns) {
    const report = published(host);
    assert.equal(report.host, host);
    assert.equal(report.ssr, true);
    assert.equal(report.commit, published('svelte').commit);
    assert.equal(report.componentCount, undefined);
    assert.match(report.runtime, /^\d+\.\d+\.\d+/);
    const { rows, ranked } = compare(report, 'scoped-dynamic', 0);
    assert.equal(report.rows.length, 2);
    assert.deepEqual(rows.map(row => [row.id, row.mode]), [['linguini', 'scoped-dynamic'], ['base', 'base']]);
    assert.deepEqual(ranked, Array(8).fill(false));
    for (const row of rows) {
      assert.equal(row.values.length, 8);
      for (const [index, range] of row.values.entries()) {
        if (row.id === 'base' && [3, 4].includes(index)) {
          assert.equal(range, null);
          continue;
        }
        assert.equal(range.length, 3);
        const [value, min, max] = range;
        assert.ok(range.every(Number.isFinite) && min >= 0 && min <= value && value <= max);
        if (index < 3) assert.ok(min > 0);
      }
    }
  }
});

test('supplemental React and Svelte workloads stay outside the pinned comparison', () => {
  assert.deepEqual(modesFor('react'), ['static', 'dynamic']);
  assert.deepEqual(modesFor('react-page'), ['scoped-dynamic']);
  assert.deepEqual(modesFor('svelte-page'), ['scoped-dynamic']);
  assert.deepEqual(modesFor('svelte'), ['static', 'dynamic']);
  assert.deepEqual(modesFor('vue'), ['static', 'dynamic', 'scoped-static', 'scoped-dynamic']);
});

test('the empty Svelte probe exercises the provider without bundling application catalogs', () => {
  const files = new Map();
  probes({ host: 'svelte', put: (file, code) => files.set(file, code) }, 'scoped-dynamic');
  const source = files.get('scripts/EmptyComponent.svelte');
  const router = files.get('scripts/router.ts');
  const imports = code => [...code.matchAll(/from "([^"]+)"/g)].map(m => m[1]);
  assert.match(fixture('svelte-page.ts'), /createRouteLinguini\(pathname,/);
  assert.match(router, /await createRouteLinguini\(path,/);
  assert.match(source, /provideLinguini\(store\(\)\)/);
  assert.deepEqual(imports(source), ['@antepodeum/linguini-svelte', './router']);
  assert.deepEqual(imports(router), ['svelte/store', '@antepodeum/linguini-svelte', '@antepodeum/linguini-web/catalog']);
  assert.doesNotMatch(router, /import\(|generated\//);
});

test('unavailable builds keep the same library identities as measured categories', () => {
  assert.equal(libraryId('vue', 'static', 'vite-vue-intlayer-static'), 'intlayer');
  assert.equal(libraryId('svelte', 'dynamic', 'vite-svelte-i18n-dynamic'), 'svelte-i18n');
  assert.equal(libraryId('solid', 'scoped-static', 'vite-solid-primitives-i18n-scoped-static'), 'primitives-i18n');
  assert.equal(libraryId('react', 'static', 'vite-react-intlayer-compat-i18next-static'), '@intlayer/i18next');
  assert.equal(libraryId('nextjs', 'static', 'nextjs-static-lingo.dev-app'), 'lingo.dev');
  assert.equal(libraryId('tanstack', 'scoped-dynamic', 'tanstack-scoped-dynamic-lingui-app'), 'lingui');
  assert.throws(() => libraryId('vue', 'dynamic', 'vite-vue-intlayer-static'));
});

test('only requested reports load and concurrent selections share one request', async () => {
  const urls = { './data/solid.json': '/x.json', './data/react.json': '/y.json' };
  const requests = [];
  const load = reports(initial, urls, async url => {
    requests.push(url);
    return Response.json({ ...initial, host: url === '/x.json' ? 'solid' : 'react' });
  });
  assert.equal(load('svelte'), initial);
  assert.deepEqual(requests, []);
  const first = load('solid');
  assert.equal(load('solid'), first);
  assert.equal((await first).host, 'solid');
  assert.deepEqual(requests, ['/x.json']);
  assert.equal((await load('react')).host, 'react');
  assert.equal(load('solid'), first);
  assert.deepEqual(requests, ['/x.json', '/y.json']);
});

test('missing, corrupt and mismatched reports reject and can be retried', async () => {
  const vue = { ...initial, host: 'vue' };
  const replies = [new Response(null, {status: 404}), new Response('invalid'), Response.json(initial),
    Response.json({...vue, commit:'other'}), Response.json(vue)];
  const load = reports(initial, { './data/vue.json': '/vue.json' }, () => replies.shift());
  await assert.rejects(load('unknown'), /Unknown benchmark/);
  for (let i = 0; i < 4; i++) await assert.rejects(load('vue'));
  assert.deepEqual(await load('vue'), vue);
});

test('rank only comparable, validated measurements and keep missing cells distinct from zero', () => {
  const entry = (id, value, mode = 'dynamic') => ({ id, mode, values: [value == null ? null : [value], [0]] });
  const rows = [entry('base', 0, 'base'), entry('linguini', 0, 'static'), entry('missing', null),
    entry('a', 1.1), entry('b', 1.1), { ...entry('invalid', 0), failed: true }];
  const ranked = compare({ rows }, 'dynamic', 0);
  assert.deepEqual(ranked.rows.map(row => row.id), ['a', 'b', 'missing', 'invalid', 'base']);
  assert.deepEqual(ranked.ranked, [true, true]);
  assert.deepEqual(ranked.rows.filter(row => ranked.wins(row, 0)).map(row => row.id), ['a', 'b']);
  assert.deepEqual(ranked.rows.filter(row => ranked.wins(row, 1)).map(row => row.id), ['a', 'b', 'missing']);
  const alone = compare({ rows }, 'static', 0);
  assert.deepEqual(alone.ranked, [false, false]);
  assert.ok(alone.rows.every(row => !alone.wins(row, 0)));
});

test('Bloom probes must cover every route and all 15 samples in both languages', () => {
  const metric = { raw: Array(15).fill(1), cv: 0 };
  const read = file => ({
    results: pages.map(page => ({ page })), locale: file.slice(-7, -5),
    iterations: 15, environment: { browserVersion: '1' },
    e2ePageLoad: metric, e2e: metric, hydration: { ...metric, cv: .16 }
  });
  assert.deepEqual(checkSamples(read, 'app', '1'), ['hydration']);
  for (const change of [{ results: [] }, { results: pages.map(() => ({ page: 'about' })) },
    { iterations: 14 }, { e2e: { raw: [] } }, { hydration: { raw: Array(15).fill(null) } }]) {
    assert.throws(() => checkSamples(file => ({ ...read(file), ...file.endsWith('fr.json') && change }), 'app', '1'));
  }
  assert.throws(() => checkSamples(read, 'app', '2', true));
});

test('static React reads the route in the layout without starting a second locale store', () => {
  const files = new Map();
  const app = { host: 'react', put: (name, code) => files.set(name, code) };
  const file = 'components/pages/about/AboutHeader.tsx';
  const sources = new Map([[file, `import { useLinguini } from "../../../bindings";
export default function AboutHeader() {
  const { l } = useLinguini();
  return l.title;
}`]]);
  componentCatalogs(app, ['title'], sources, 'vite-react', {});
  probes(app, 'static');
  assert.match(files.get('src/' + file), /messages\[useLocale\(\)\]/);
  assert.equal(files.has('src/client.ts'), false);
  assert.match(files.get('scripts/Wrapper.tsx'), /LocaleProvider value=\{resolveLocale/);
  assert.match(files.get('scripts/EmptyComponent.tsx'), /messages\[useLocale\(\)\]/);
  for (const code of files.values()) assert.doesNotMatch(code, /pageStore|useLinguini|await /);
});

test('static components keep locale selection reactive and load only their declared namespace', () => {
  const sources = new Map([
    ['components/pages/about/AboutHeader.tsx', 'l.title'],
    ['components/pages/about/AboutGrid.tsx', 'l.grid'],
    ['components/pages/team/Team.tsx', 'l.staff'],
    ['components/Footer.tsx', 'l.footer'],
  ].map(([file, message]) => [file, `import { useLinguini } from "./bindings";
const current = useLinguini();
const locale = current().locale;
const text = () => current().${message};`]));
  for (const scoped of [false, true]) {
    const files = new Map([['src/bindings.ts', fixture('bindings.ts')]]);
    const app = { host: 'solid', read: path => files.get(path), put: (path, code) => files.set(path, code) };
    const groups = componentCatalogs(app, ['title', 'grid', 'staff', 'footer'], sources, 'vite-solid', { scoped });
    const header = files.get('src/components/pages/about/AboutHeader.tsx');
    const group = scoped ? 'about' : 'about_header';
    assert.deepEqual(groups[group], scoped ? ['title', 'grid'] : ['title']);
    assert.deepEqual(groups.footer, ['footer']);
    assert.ok(header.includes('/catalogs/' + group + '.static.js'));
    assert.ok(header.includes('current().locale;'));
    assert.ok(header.includes('messages[current().locale].title'));
    for (const file of ['src/bindings.ts', 'src/client.ts', 'src/messages.ts']) {
      assert.doesNotMatch(files.get(file), /pageKey|catalogs\/|import\(/);
    }
  }
});

test('dynamic components own their import edges and share only scoped page readers', () => {
  for (const target of ['vite-react', 'vite-vue', 'vite-solid', 'nextjs', 'tanstack-start-react']) {
    const vite = target.startsWith('vite-');
    const host = target.slice(5);
    const react = !vite || host === 'react';
    const extension = host === 'vue' ? '.vue' : '.tsx';
    const base = target === 'nextjs' ? '' : 'src/';
    const bindings = target === 'nextjs' ? 'i18n/' : base;
    const files = new Map();
    const app = { host, read: path => files.get(path), put: (path, code) => files.set(path, code) };
    const sources = new Map([
      ['pages/about/AboutHeader', 'title'], ['pages/about/AboutGrid', 'grid'],
      ['pages/team/Team', 'staff'], ['Footer', 'footer'],
    ].map(([file, message]) => {
      const field = react ? 'l' : host === 'vue' ? 'current.l' : 'current().l';
      return ['components/' + file + extension, `import { useLinguini } from "./bindings";
export default function Example() {
  const ${react ? '{ l }' : 'current'} = useLinguini();
  return ${field}.${message};
}`];
    }));
    for (const scoped of [false, true]) {
      files.clear();
      const groups = componentCatalogs(app, ['title', 'grid', 'staff', 'footer'], sources, target, { scoped, dynamic: true });
      const group = scoped ? 'about' : 'about_header';
      assert.deepEqual(groups[group], scoped ? ['title', 'grid'] : ['title']);
      const header = files.get(base + 'components/pages/about/AboutHeader' + extension);
      assert.ok(header.includes('messages-' + group));
      assert.doesNotMatch(header, /\.l\.|\bteam\b|\.static\.js/);
      const reader = files.get(bindings + 'messages-' + group + '.ts');
      assert.ok(reader.includes('generated/catalogs/' + group + '.js'));
      if (target === 'tanstack-start-react') {
        assert.match(reader, /createPageHook \} from "\.\/bindings"/);
        assert.match(header, /useMessages\(\)\./);
        assert.doesNotMatch(header, /useLinguini/);
      }
      assert.match(reader, target === 'vite-react' ? /createMountedPageHook/ : react ? /createPageHook/ : /createPageCatalog/);
      assert.equal(files.has(bindings + 'messages-about_grid.ts'), !scoped);
      const footer = files.get(bindings + 'messages-footer.ts');
      assert.match(footer, vite ? /pageCatalog\(\)\.include/ : /createPageHook/);
      const store = target === 'tanstack-start-react' ? 'page-store' : 'client';
      assert.doesNotMatch(files.get(bindings + store + '.ts'), /catalogs\/|messages-|import\(/);
      if (host === 'solid') {
        assert.match(header, /createPageResource\(useLinguini\(\), catalog\)/);
        assert.ok(files.get('src/client.ts').includes('value?.route === route ? value.session : undefined'));
      }
      if (host === 'vue') assert.match(header, /await usePageMessages\(useLinguini\(\), catalog\)/);
    }
  }
});

test('TanStack library probe counts the same navigation and mounted page hook as the app', () => {
  let source = fixture('router-empty.tsx').replaceAll('createRouterAdapter', 'createTanStackLinguini');
  includePageReader({ read: () => source, put: (_, code) => { source = code; } });
  assert.match(source, /withPageNavigation\(createTanStackLinguini\(catalog\)\)/);
  assert.match(source, /const useMessages = createPageHook\(/);
  assert.match(source, /useMessages\(\)\.home/);
});

test('Vite library probes include both layout preparation and the lazy reader', () => {
  for (const host of ['solid', 'vue', 'react']) {
    const files = new Map();
    const app = { host, read: path => files.get(path) ?? '', put: (path, code) => files.set(path, code) };
    probes(app, 'dynamic');
    includePageReader(app);
    const source = files.get('scripts/EmptyComponent.' + (host === 'vue' ? 'vue' : 'tsx'));
    assert.match(source, /createLayoutCatalog/);
    assert.match(source, /catalog\.include\(/);
    assert.match(source, /await catalog\.prepareLinguini/);
    assert.match(source, host === 'react' ? /createMountedPageHook/ : /createPageCatalog/);
    if (host === 'solid') assert.ok(source.includes('createPageResource(current, page)'));
    if (host === 'vue') assert.ok(source.includes('await usePageMessages(current, page)'));
    assert.doesNotMatch(source, /generated\//);
  }
});

test('delivery checks require active fingerprints and reject leaks hidden by rounding', () => {
  const row = {
    path: '/fr/team', page: 'team', locale: 'fr', localeLeakagePercent: 0, pageLeakagePercent: 0,
    bundleFiles: [{ type: 'js', url: '/assets/header-fr.js' }],
    localeLeakage: { en: { count: 0 }, fr: { count: 10 } },
    pageLeakage: Object.fromEntries(pages.map(page => [page, { count: page === 'team' ? 5 : 0 }])),
  };
  checkDelivery(row);
  assert.throws(() => checkDelivery({ ...row, bundleFiles: [...row.bundleFiles, ...row.bundleFiles] }),
    /duplicate script download .*header-fr/);
  assert.throws(() => checkDelivery(row, { eagerLocales: true }), /missing static language/);
  row.localeLeakage.en.count = 1;
  assert.throws(() => checkDelivery(row), /unexpected language en/);
  checkDelivery(row, { eagerLocales: true });
  row.localeLeakage.en.count = 0;
  row.pageLeakage.home.count = 1;
  assert.throws(() => checkDelivery(row), /unexpected page home/);
  checkDelivery(row, { eagerPages: ['home'] });
  row.pageLeakage.blog.count = 2;
  assert.throws(() => checkDelivery(row, { eagerPages: ['home'] }), /unexpected page blog/);
  row.pageLeakage.team.count = 0;
  assert.throws(() => checkDelivery(row), /missing active page/);
  row.localeLeakage.fr.count = 0;
  assert.throws(() => checkDelivery(row), /missing active language/);
});

test('required React message calls do not retain literal fallbacks for absent exports', () => {
  const component = reactMessages(`function Intro() {
    return <p>{m["feature.title"]
      ? m["feature.title"]()
      : "This fallback is already in the English catalog."}</p>;
  }`, ['feature.title']);
  assert.match(component, /<p>\{l.feature_title\}<\/p>/);
  assert.doesNotMatch(component, /fallback/);
  const branch = reactMessages('function Intro() { return m["title"] ? m["other"]() : "Alternative"; }',
    ['title', 'other']);
  assert.match(branch, /l.title\s*\? l.other : "Alternative"/);
});

test('static SSR hands a route its own strings and resolves calls on the server', () => checkServer(false));
test('dynamic SSR loads only the locale and namespaces used by the route', () => checkServer(true));

function checkServer(dynamic) {
  for (const target of ['nextjs', 'tanstack-start-react']) {
    for (const scoped of [false, true]) {
      const next = target === 'nextjs';
      const root = next ? '' : 'src/';
      const base = next ? 'i18n/' : 'src/';
      const files = new Map();
      const app = {
        read(path) {
          if (files.has(path)) return files.get(path);
          if (path === 'scripts/measure-components.ts') return 'measureComponents({ wrapperTemplate: () => `<Component />` });';
          const page = path.split('/').at(-2);
          const name = page === '[locale]' ? 'home' : page;
          return `export default function Page() {\n  return (\n    <${name}Part />\n  );\n}\n`;
        },
        put: (path, code) => files.set(path, code),
      };
      const keys = ['header', 'toggle', 'banner', 'runs', ...pages];
      const message = (key, extra = '') => `"use client";
import { useLinguini } from "./bindings";
function Part() {
  const { l } = useLinguini();
  ${key === 'home' ? 'usePerformanceMeasure("Hero");' : ''}
  return <>{l.${key}}${extra}</>;
}`;
      const sources = new Map([
        ['components/Header.tsx', message('header')],
        ['components/ThemeToggle.tsx', message('toggle')],
        ['components/MockBanner.tsx', message('banner')],
        ...pages.map(page => ['components/pages/' + page + '/' + page + 'Part.tsx',
          message(page, page === 'pricing' ? '<MockBanner />{l.runs({ count: "3" })}' : '')]),
      ]);
      componentCatalogs(app, keys, sources, target, { scoped, dynamic, server: true });
      const server = files.get(base + 'messages.server.ts');
      const pricing = server.split('\n  pricing: ')[1].split('\n  products: ')[0];
      if (dynamic) {
        const group = scoped ? 'pricing' : 'pricing_part';
        assert.ok(server.includes('import ' + group + 'Page from "../generated/catalogs/' + group + '.js"'));
        assert.ok(server.includes(group + '.runs({ count: "3" })'));
        assert.match(server, /mock_banner\.banner/);
        assert.doesNotMatch(server, /\.static\.js/);
        assert.ok(pricing.includes('Promise.all([' + group + '.prepareLinguini(locale), mock_banner.prepareLinguini(locale)])'));
      } else {
        assert.match(pricing, /\.runs\(\{ count: "3" \}\)/);
        assert.match(pricing, /mock_banner\[locale\]\.banner/);
      }
      assert.doesNotMatch(pricing, /\b(?:home|header)\b/);
      const client = files.get(root + 'components/pages/pricing/pricingPart.tsx');
      assert.doesNotMatch(client, /catalogs\/|\.static\.js|\.runs\(|messages\.server/);
      assert.match(files.get('scripts/pricingPart.tsx.ts'), /generated\/locales\/en\//);
      assert.match(files.get('scripts/pricingPart.tsx.ts'), /mock_banner/);
      const probe = files.get('scripts/measure-components.ts');
      assert.ok(probe.includes('<MessagesProvider value={messages}><Component /></MessagesProvider>'));
      assert.ok(probe.includes('wrapperTemplate: () => `${renderComponent(componentPath)}`'));
      if (next) {
        const pricingPage = files.get('app/[locale]/pricing/page.tsx');
        assert.ok(pricingPage.includes('const messages = ' + (dynamic ? 'await ' : '') + 'pageMessages.pricing(locale)'));
        assert.ok(pricingPage.includes('<pricingPart messages={messages} />'));
        assert.doesNotMatch(client, /use client|useMessages/);
        assert.ok(client.includes('<MockBanner messages={l} />'));
        const home = files.get('components/pages/home/homePart.tsx');
        assert.match(home, /"use client"/);
        assert.ok(home.includes('usePerformanceMeasure("Hero")'));
        assert.ok(files.get('app/[locale]/page.tsx').includes('<homePart messages={{ home: messages.home }} />'));
        assert.ok(probe.includes('<Component messages={messages} />'));
        assert.match(probe, /propComponents = new Set<string>\(\[.*"pricingPart.tsx"/);
      } else {
        assert.match(client, /const l = useMessages\(\)/);
        const loader = files.get('src/messages.functions.ts');
        assert.match(loader, /createServerFn/);
        if (dynamic) assert.ok(loader.includes('await Promise.all([layoutMessages(locale), pageMessages[key](locale)])'));
        else assert.ok(loader.includes('...layoutMessages(locale), ...pageMessages[key](locale)'));
      }
    }
  }
}
