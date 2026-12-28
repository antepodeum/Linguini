import assert from 'node:assert/strict';
import {test} from 'node:test';
import {runInNewContext} from 'node:vm';
import {createCatalog, createCatalogReader, createLayoutCatalog, createLocaleStore, createPageCatalog, createPageSession} from '../dist/catalog.js';

test('a generated page exposes its own locales and only loads the selected namespace', async () => {
  const calls = [];
  const page = {
    baseLocale: 'fr-CA',
    sources: {
      en: async () => { calls.push('en'); return { default: { shop: { title: 'Shop' } } }; },
      'fr-CA': async () => {
        calls.push('fr-CA');
        if (calls.length === 1) throw Error('offline');
        return { default: { shop: { title: 'Boutique' } } };
      },
    },
  };
  const catalog = createPageCatalog(page);
  assert.equal(catalog.baseLocale, 'fr-CA');
  assert.deepEqual(catalog.locales, ['en', 'fr-CA']);
  await assert.rejects(catalog.prepareLinguini('__proto__'), RangeError);
  assert.deepEqual(calls, []);
  await assert.rejects(catalog.prepareLinguini('fr-CA'), /offline/);
  const request = catalog.prepareLinguini('fr-CA');
  assert.equal(request, catalog.prepareLinguini('fr-CA'));
  assert.equal((await request).shop.title, 'Boutique');
  assert.equal(createLocaleStore(catalog).getSnapshot().l.shop.title, 'Boutique');
  assert.deepEqual(calls, ['fr-CA', 'fr-CA']);
  const compact = createPageCatalog(page, messages => messages.shop);
  assert.equal((await compact.prepareLinguini('en')).title, 'Shop');
  assert.deepEqual(calls, ['fr-CA', 'fr-CA', 'en']);
});

test('a message named then cannot accidentally become the page promise callback', async () => {
  const page = { baseLocale: 'en', sources: {
    en: async () => ({ default: { group: { then: name => 'Hello ' + name } } }),
  } };
  const catalog = createPageCatalog(page);
  assert.equal((await catalog.prepareLinguini('en')).group.then('Lee'), 'Hello Lee');
  const unsafe = createPageCatalog(page, messages => messages.group);
  await assert.rejects(unsafe.prepareLinguini('en'), /inside their namespace/);
  const direct = createCatalog('en', { en: () => ({ then: name => 'Hello ' + name }) });
  await assert.rejects(direct.prepareLinguini('en'), /inside their namespace/);
});

test('a foreign promise shares its resolved messages with synchronous readers', async () => {
  const catalog = createCatalog('en', {
    en: () => runInNewContext('Promise.resolve({ title: "Page" })'),
  });
  const read = createCatalogReader(catalog);
  const pending = read('en');
  assert.ok(!('messages' in pending));
  assert.throws(() => catalog.createLinguini('en'), /Prepare/);
  const messages = await catalog.prepareLinguini('en');
  assert.equal(messages.title, 'Page');
  assert.equal(catalog.createLinguini('en'), messages);
  assert.equal(read('en').messages, messages);
  assert.equal(read('en').promise, pending.promise);
});

test('a synchronous loader failure rejects preparation without poisoning its cache', async () => {
  let calls = 0;
  const catalog = createCatalog('en', { en() {
    if (++calls === 1) throw Error('unavailable');
    return { title: 'Ready' };
  } });
  await assert.rejects(catalog.prepareLinguini('en'), /unavailable/);
  assert.equal(createCatalogReader(catalog)('en').messages.title, 'Ready');
  assert.equal((await catalog.prepareLinguini('en')).title, 'Ready');
  assert.equal(calls, 2);
});

test('route loaders share work, preserve functions and retry a failed switch', async () => {
  let loads = 0;
  const catalog = createCatalog('en', {
    en: () => ({greet: name => 'Hello ' + name}),
    fr: async () => {
      if (++loads === 1) throw Error('offline');
      return {greet: name => 'Bonjour ' + name};
    },
  });
  assert.throws(() => createLocaleStore(catalog), /Prepare/);
  await assert.rejects(catalog.prepareLinguini('constructor'), RangeError);
  await catalog.prepareLinguini('en');
  const first = createLocaleStore(catalog);
  const second = createLocaleStore(catalog);
  const before = first.getSnapshot();
  const calls = [];
  const stop = first.subscribe(() => calls.push(first.getSnapshot().l.greet('Jo')));
  await assert.rejects(first.setLocale('fr'), /offline/);
  assert.equal(first.getSnapshot(), before);
  await Promise.all([first.setLocale('fr'), first.setLocale('fr')]);
  assert.equal(loads, 2);
  assert.equal(second.getSnapshot().l.greet('Jo'), 'Hello Jo');
  stop();
  await first.setLocale('en');
  assert.deepEqual(calls, ['Bonjour Jo']);
});

test('returning to the current locale cancels an older import', async () => {
  let resolve;
  const store = createLocaleStore({
    baseLocale: 'en', createLinguini: locale => ({locale}),
    prepareLinguini: () => new Promise(done => { resolve = done; }),
  });
  const slow = store.setLocale('fr');
  await store.setLocale('en');
  resolve({locale: 'fr'});
  assert.equal(await slow, 'en');
  assert.equal(store.getSnapshot().l.locale, 'en');
});

test('layout components load together and publish only a completely prepared locale', async () => {
  const calls = [];
  let resolveFooter;
  const footer = new Promise(resolve => { resolveFooter = resolve; });
  const layout = createLayoutCatalog({ baseLocale: 'en', locales: ['en', 'fr'] });
  const title = layout.include({ baseLocale: 'en', sources: {
    en: async () => ({ default: { text: 'Home' } }),
    fr: async () => { calls.push('title'); return { default: { text: 'Accueil' } }; },
  } });
  let offline = true;
  const links = layout.include({ baseLocale: 'en', sources: {
    en: async () => ({ default: { text: 'About' } }),
    fr: async () => {
      calls.push('links');
      if (offline) throw Error('offline');
      return footer;
    },
  } });

  await layout.prepareLinguini('en');
  assert.deepEqual(calls, []);
  assert.throws(() => layout.include({}), /before preparing/);
  const store = createLocaleStore(layout);
  const other = createLocaleStore(layout);
  const render = ({ locale }) => [title(locale).text, links(locale).text];
  const updates = [];
  store.subscribe(() => updates.push(render(store.getSnapshot())));
  await assert.rejects(store.setLocale('de'), RangeError);
  await assert.rejects(store.setLocale('fr'), /offline/);
  assert.deepEqual(calls, ['title', 'links']);
  offline = false;
  const pending = store.setLocale('fr');
  assert.equal(layout.prepareLinguini('fr'), layout.prepareLinguini('fr'));
  assert.deepEqual(render(store.getSnapshot()), ['Home', 'About']);
  assert.deepEqual(updates, []);
  resolveFooter({ default: { text: 'À propos' } });
  await pending;
  assert.deepEqual(updates, [['Accueil', 'À propos']]);
  assert.deepEqual(render(other.getSnapshot()), ['Home', 'About']);
  await store.setLocale('en');
  await store.setLocale('fr');
  assert.deepEqual(calls, ['title', 'links', 'links']);
});

test('preparing a route selection shares pending imports without publishing a locale', async () => {
  const calls = [];
  let resolvePage;
  const pending = new Promise(resolve => { resolvePage = resolve; });
  const layout = createLayoutCatalog({ baseLocale: 'en', locales: ['en', 'fr'] });
  layout.include({ baseLocale: 'en', sources: {
    en: async () => ({ default: {} }),
    fr: async () => { calls.push('layout'); return { default: {} }; },
  } });
  await layout.prepareLinguini('en');
  const page = createPageCatalog({ baseLocale: 'en', sources: {
    en: async () => ({ default: {} }),
    fr: () => { calls.push('page'); return pending; },
  } });
  const session = createPageSession(layout);
  const store = createLocaleStore(session);
  const release = store.getSnapshot().l.mount(page.prepareLinguini);
  const preparing = session.prepareLinguini('fr');
  assert.deepEqual(calls, ['layout', 'page']);
  const switching = store.setLocale('fr');
  assert.equal(store.getSnapshot().locale, 'en');
  await store.setLocale('en');
  resolvePage({ default: {} });
  await preparing;
  assert.equal(await switching, 'en');
  assert.equal(store.getSnapshot().locale, 'en');
  assert.equal(await store.setLocale('fr'), 'fr');
  assert.deepEqual(calls, ['layout', 'page']);
  release();
});

test('page sessions wait for mounted namespaces, release them individually and isolate stores', async () => {
  const layout = createLayoutCatalog({ baseLocale: 'en', locales: ['en', 'fr'] });
  await layout.prepareLinguini('en');
  const first = createLocaleStore(createPageSession(layout));
  const second = createLocaleStore(createPageSession(layout));
  const calls = [];
  let offline = true;
  const load = async locale => {
    calls.push(locale);
    if (offline) throw Error('offline');
  };
  const { l } = first.getSnapshot();
  const dispose = l.mount(load);
  const disposeOther = l.mount(load);

  await second.setLocale('fr');
  await assert.rejects(first.setLocale('de'), RangeError);
  assert.deepEqual(calls, []);
  await assert.rejects(first.setLocale('fr'), /offline/);
  assert.equal(first.getSnapshot().locale, 'en');
  assert.deepEqual(calls, ['fr']);
  dispose();
  dispose();
  offline = false;
  await first.setLocale('fr');
  assert.equal(first.getSnapshot().l.has(load), true);
  assert.equal(second.getSnapshot().l.has(load), false);
  assert.equal(l.has(load), false);
  disposeOther();
  await first.setLocale('en');
  assert.deepEqual(calls, ['fr', 'fr']);
  assert.equal(first.getSnapshot().l.has(load), false);
});
