import assert from 'node:assert/strict';
import test from 'node:test';
import {cookieLocale, createWebLocaleI18n, localStorageLocale, pathLocale, requestLanguage} from '../dist/index.js';
import {matchesRoute} from '../dist/routes.js';

function resolver(source, {locales = ['en', 'de', 'fr'], base = ''} = {}) {
  const baseLocale = 'en';
  const web = createWebLocaleI18n({locales, baseLocale}, {locale: {sources: [source]}}, {base});
  const context = {locales, baseLocale, options: web.options, matchLocale: web.matchLocale};
  return input => {
    const resolved = source.resolve(input, context);
    assert.equal(web.resolveLocaleSync(input), resolved ?? baseLocale);
    return resolved;
  };
}

test('path locale matches whole segments relative to the configured mount', () => {
  for (const [url, base, expected] of [
    ['https://example.test/shop/de/orders', '/shop', 'de'],
    ['https://example.test/shopkeeper/de', '/shop', undefined],
    ['https://example.test/shop', '/shop', undefined],
    ['https://example.test/de/shop', '', 'de'],
    ['https://example.test/shop', '', undefined],
    ['https://example.test/FR', '', 'fr'],
    [new URL('https://example.test/FR'), '', 'fr'],
    [new URL('https://example.test/de'), '/', 'de'],
    ['not a URL', '', undefined],
    [undefined, '', undefined],
  ]) assert.equal(resolver(pathLocale(), {base})({url}), expected);
});

test('cookie locale resolves exact names and decodes well-formed values', () => {
  const resolve = resolver(cookieLocale());
  for (const [cookie, expected] of [
    ['other=fr; LINGUINI_LOCALE=de', 'de'],
    ['LINGUINI_LOCALE=fr', 'fr'],
    ['LINGUINI_LOCALE=%66%72', 'fr'],
    ['LINGUINI_LOCALE=de=ignored', undefined],
    ['LINGUINI_LOCALE=%ZZ', undefined],
    ['LINGUINI_LOCALE=%E0%A4%A', undefined],
    ['NOT_LINGUINI_LOCALE=de', undefined],
    [undefined, undefined],
  ]) assert.equal(resolve({cookie}), expected);
});

test('storage locale respects the key and treats missing, invalid, and denied values as absent', () => {
  const resolve = resolver(localStorageLocale({key: 'locale'}));
  for (const [getItem, expected] of [
    [key => key === 'locale' ? 'de' : null, 'de'],
    [() => 'fr', 'fr'],
    [() => null, undefined],
    [() => 'unknown', undefined],
    [() => { throw new Error('denied'); }, undefined],
    [undefined, undefined],
  ]) assert.equal(resolve({localStorage: getItem && {getItem}}), expected);
});

test('route matching keeps boundaries, predicate results, and reusable regular expressions', () => {
  const excludeApiRoot = url => url.pathname === '/api';
  for (const [pathname, exact, recursive] of [
    ['/api', true, true], ['/api/orders', false, true], ['/apiculture', false, false],
  ]) {
    const url = new URL(pathname, 'https://example.test');
    assert.equal(matchesRoute('/api', url), exact);
    assert.equal(matchesRoute('/api/**', url), recursive);
    assert.equal(matchesRoute('/**', url), true);
    assert.equal(matchesRoute(excludeApiRoot, url), exact);
  }
  const url = new URL('https://example.test/api/orders');
  for (const pattern of [/^\/api/g, /^\/api/y]) {
    assert.equal(matchesRoute(pattern, url), true);
    assert.equal(matchesRoute(pattern, url), true);
    assert.equal(pattern.lastIndex, 0);
  }
  assert.equal(matchesRoute('/health', new URL('https://example.test/health')), true);
});

const acceptLanguage = header => ({headers: new Headers({'accept-language': header})});

test('request language handles headers, navigator preference, and denied header access', () => {
  const resolve = resolver(requestLanguage());
  for (const [input, expected] of [
    [acceptLanguage('fr-CA, de;q=0.8'), 'fr'],
    [acceptLanguage('de;q=0.9, fr;q=0.7'), 'de'],
    [acceptLanguage('de;q=1, fr;q=0.7'), 'de'],
    [acceptLanguage('fr;q=0, *;q=0.5'), 'en'],
    [acceptLanguage('fr;q=invalid, en;q=0.5'), 'en'],
    [acceptLanguage('*'), 'en'],
    [{headers: {get() { throw new Error('denied'); }}}, undefined],
    [{navigator: {languages: ['fr-CA', 'en-US'], language: 'de'}}, 'fr'],
    [{navigator: {languages: ['fr-CA', 'en-US'], language: 'en-US'}}, 'fr'],
    [{navigator: {languages: 'fr', language: 'de'}}, 'de'],
    [{navigator: {languages: 'fr', language: 'en'}}, 'en'],
    [{}, undefined],
  ]) assert.equal(resolve(input), expected);
});

test('request language preserves specificity, exclusions, quality, and tie-breaking', () => {
  const resolve = resolver(requestLanguage(), {locales: ['en', 'en-US', 'en-GB', 'fr', 'fr-CA', 'de']});
  for (const [header, expected] of [
    ['EN-us;q=0.7, fr;q=0.6', 'en'],
    ['en-US;q=0, *;q=0.5', 'en-GB'],
    ['en-US;q=0, en;q=1, fr;q=0.5', 'en-GB'],
    ['fr;q=0.1, fr-CA;q=0.8, en;q=0.7', 'fr'],
    ['fr;q=0.1, fr;q=1, en;q=0.5', 'en'],
    ['fr;q=1, fr;q=0, en;q=0.5', 'fr'],
    ['*;q=0.5', 'en'],
    ['fr;q=0.5, en;q=0.5', 'fr'],
    ['*;q=0, fr-CA;q=0.4', 'fr'],
    ['*;q=0', undefined],
    ['fr;q=1.001, de;q=0.001', 'de'],
    ['fr;q=.8, de;q=1.000', 'de'],
    ['fr;q=0.1234, en', 'en'],
    ['fr; Q = 0.8; q=0, en;q=0.7', 'fr'],
  ]) assert.equal(resolve(acceptLanguage(header)), expected, header);
  assert.equal(resolver(requestLanguage(), {locales: ['fr', 'en']})(acceptLanguage('*')), 'en');
  assert.equal(resolver(requestLanguage(), {locales: ['fr-CA', 'fr']})(acceptLanguage('*')), 'fr-CA');
});

test('request language agrees with ranked candidates across 512 mixed headers', () => {
  const locales = ['fr-CA', 'en-GB', 'de', 'EN-us', 'fr', 'en'];
  const ranges = ['*', 'en', 'EN-us', 'en-GB', 'fr', 'fr-CA', 'de', 'invalid_', 'zz'];
  const qualities = ['0', '0.1', '0.5', '1', 'invalid'];
  const resolve = resolver(requestLanguage(), {locales});
  for (let index = 0; index < 512; index++) {
    const preferences = Array.from({length: 5}, (_, order) => ({
      range: ranges[(index + order * 7 + Math.floor(index / 11)) % ranges.length],
      quality: qualities[(index * (order + 1) + order) % qualities.length],
      order,
    }));
    const header = preferences.map(({range, quality}) => `${range};q=${quality}`).join(',');
    const ranked = preferences.filter(({range, quality}) => range !== 'invalid_' && quality !== 'invalid')
      .map(({range, quality, order}) => ({
        range: range.toLowerCase(), quality: Number(quality), order,
        depth: range === '*' ? 0 : range.split('-').length,
      }))
      .sort((a, b) => b.depth - a.depth || a.order - b.order);
    const candidates = locales.flatMap(locale => {
      const match = locale.toLowerCase();
      const preference = ranked.find(({range}) => range === '*'
        || range === match || range.startsWith(match + '-') || match.startsWith(range + '-'));
      return preference?.quality > 0 ? [{locale, ...preference}] : [];
    }).sort((a, b) => b.quality - a.quality || a.order - b.order
      || Number(b.locale === 'en') - Number(a.locale === 'en'));
    assert.equal(resolve(acceptLanguage(header)), candidates[0]?.locale, header);
  }
});
