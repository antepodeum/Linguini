import assert from 'node:assert/strict';
import test from 'node:test';
import {alternateLinks, cookieLocale, createWebI18n, createWebLocaleI18n, localizeLinkHref,
  localStorageLocale, pathLocale, requestLanguage, shouldLocalizeHref} from '../dist/index.js';

const runtime = {locales: ['en', 'fr'], baseLocale: 'en', createLinguini: locale => ({locale})};
const environment = {base: '/app', origin: 'https://example.test'};
const headers = value => new Headers({'accept-language': value});

test('ordered resolver policies determine reads and writable transports', async () => {
  const path = pathLocale();
  const cookie = cookieLocale();
  const storage = localStorageLocale();
  const language = requestLanguage();
  const inputs = [
    {},
    {url: 'https://example.test/app/fr/shop', cookie: 'LINGUINI_LOCALE=en', headers: headers('en')},
    {cookie: 'LINGUINI_LOCALE=fr', headers: headers('en')},
    {localStorage: {getItem: () => 'fr'}},
    {localStorage: {getItem() { throw new Error('denied'); }}},
    {headers: headers('fr;q=0, *;q=0.5')},
    {navigator: {languages: ['fr-CA'], language: 'en'}},
    {cookie: 'LINGUINI_LOCALE=%ZZ', url: 'http://['},
  ];
  for (const [sources, expected] of [
    [[path, cookie, language], ['en', 'fr', 'fr', 'en', 'en', 'en', 'fr', 'en']],
    [[path, cookie, storage, language], ['en', 'fr', 'fr', 'fr', 'en', 'en', 'fr', 'en']],
    [[], inputs.map(() => 'en')],
    [[path], ['en', 'fr', 'en', 'en', 'en', 'en', 'en', 'en']],
    [[cookie], ['en', 'en', 'fr', 'en', 'en', 'en', 'en', 'en']],
    [[storage], ['en', 'en', 'en', 'fr', 'en', 'en', 'en', 'en']],
    [[language], ['en', 'en', 'en', 'en', 'en', 'en', 'fr', 'en']],
    [[language, cookie], ['en', 'en', 'en', 'en', 'en', 'en', 'fr', 'en']],
  ]) {
    const web = createWebI18n(runtime, {locale: {sources}}, environment);
    assert.deepEqual(web.options.locale.sources, sources.map(source => source.id));
    assert.deepEqual(web.options.locale.switch, {
      writesPath: sources.includes(path), writesCookie: sources.includes(cookie),
      writesLocalStorage: sources.includes(storage),
    });
    assert.deepEqual(inputs.map(input => web.resolveLocaleSync(input)), expected);
    assert.deepEqual(await Promise.all(inputs.map(input => web.resolveLocale(input))), expected);
  }
  const override = {writesPath: true, writesCookie: false, writesLocalStorage: true};
  const web = createWebLocaleI18n(runtime, {locale: {sources: [cookie], switch: override}}, environment);
  assert.deepEqual(web.options.locale.switch, override);
});

test('prefix modes preserve links, canonical URLs, and alternate locales under a mount', () => {
  const original = '/app/en/shop?x=1#part';
  const translated = '/app/fr/shop?x=1#part';
  for (const [localePrefix, en, fr, canonical, stripped] of [
    ['always', original, translated, translated, '/app/shop?x=1#part'],
    ['except-default', '/app/shop?x=1#part', translated, translated, '/app/shop?x=1#part'],
    ['never', original, original, undefined, original],
  ]) {
    const web = createWebLocaleI18n(runtime, {routing: {localePrefix}}, environment);
    assert.equal(web.localizeHref(original, 'en'), en);
    assert.equal(web.localizeHref(original, 'fr'), fr);
    assert.equal(web.localizeUrl(original, 'fr').pathname, new URL(fr, environment.origin).pathname);
    assert.equal(web.delocalizeUrl(original).href, environment.origin + stripped);
    assert.equal(web.getCanonicalRedirect(original, 'fr'), canonical);
    assert.deepEqual(alternateLinks(web, original).map(link => link.href),
      [en, fr, en].map(path => environment.origin + path));
    assert.equal(localizeLinkHref(web, original, 'fr'), fr);
    for (const attributes of [{download: true}, {ignored: true}, {rel: 'help EXTERNAL'}]) {
      assert.equal(localizeLinkHref(web, original, 'fr', attributes), original);
    }
    assert.equal(web.localizeHref('/app/en-products', 'fr'),
      localePrefix === 'never' ? '/app/en-products' : '/app/fr/en-products');
    assert.equal(web.localizeHref('/shop', 'fr'), localePrefix === 'never' ? '/app/shop' : '/app/fr/shop');
    assert.equal(web.localizeHref('https://example.test/app/fr/shop', 'fr'), 'https://example.test/app/fr/shop');
    for (const href of ['#anchor', '//external.test/a', 'mailto:a@example.test', 'https://external.test/app/en/shop']) {
      assert.equal(web.localizeHref(href, 'fr'), href);
      assert.equal(localizeLinkHref(web, href, 'fr'), href);
    }
  }
});

test('URL failures and locale normalization are shared by the public routing operations', () => {
  const web = createWebLocaleI18n(runtime, {routes: {exclude: ['/api/**']}}, environment);
  const invalid = 'http://[';
  for (const operation of [
    () => web.localizeUrl(invalid, 'fr'), () => web.delocalizeUrl(invalid),
    () => web.getCanonicalRedirect(invalid, 'fr'), () => web.shouldExclude(invalid),
  ]) assert.throws(operation, {name: 'TypeError', message: 'Linguini: invalid URL'});
  assert.equal(shouldLocalizeHref(web, invalid), false);
  assert.equal(localizeLinkHref(web, invalid, 'fr'), invalid);
  assert.equal(web.matchLocale('fr-CA'), undefined);
  const normalized = createWebLocaleI18n({...runtime, normalizeLocale: value => value === 'fr-CA' ? 'fr' : undefined}, {}, environment);
  assert.equal(normalized.matchLocale('fr-CA'), 'fr');
  assert.equal(normalized.localizeHref('/app/shop', 'fr-CA'), '/app/fr/shop');
});

test('failed request preparation skips the message factory', async () => {
  const failure = new Error('locale loading failed');
  const web = createWebI18n({
    ...runtime,
    async prepareLinguini() { throw failure; },
    createLinguini() { assert.fail('message factory ran after a failed load'); },
  }, {locale: {sources: [pathLocale()]}}, environment);
  await assert.rejects(web.resolveRequest(new Request('https://example.test/app/fr')), error => error === failure);
});
