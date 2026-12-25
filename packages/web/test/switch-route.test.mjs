import assert from 'node:assert/strict';
import test from 'node:test';
import {createWebLocaleI18n} from '../dist/index.js';
import {createLocaleSwitchHandler, persistLocaleCookie} from '../dist/server.js';

const origin = 'https://app.example';
const runtime = {locales: ['en', 'fr'], baseLocale: 'en'};

for (const base of ['', '/app']) {
  for (const [suffix, query, status] of [['', 'return', 307], ['/set', 'next', 303]]) {
    test(`switch route keeps the base, status, and selected transports (${base || '/'} / ${status})`, () => {
      for (const [writesPath, writesCookie] of [[true, false], [false, true], [true, true], [false, false]]) {
        const web = createWebLocaleI18n(runtime, {
          routing: {localePrefix: 'always'},
          locale: {switch: {writesPath, writesCookie, writesLocalStorage: false}},
          cookie: {name: 'LANG'},
        }, {base, origin});
        const configuration = {path: '/locale/{locale}' + suffix, returnQuery: query, status};
        if (!writesPath && !writesCookie) {
          assert.throws(() => createLocaleSwitchHandler(web, configuration), /requires path or cookie/);
          continue;
        }
        const handle = createLocaleSwitchHandler(web, configuration);
        function event(path, target, referer) {
          const url = new URL(base + path, origin);
          if (target !== undefined) url.searchParams.set(query, target);
          return {url, request: new Request(url, {headers: referer ? {referer} : {}})};
        }
        for (const path of ['/other', `/locale/de${suffix}`, `/locale/%zz${suffix}`,
          `/locale/fr/extra${suffix}`, `/locale/${suffix}`, `/locale/fr${suffix}/extra`,
          `/locale/fr%2fextra${suffix}`]) {
          assert.equal(handle(event(path)), undefined, path);
        }
        const endpoint = '/locale/fr' + suffix;
        const fallback = writesPath ? (base ? base + '/fr' : '/fr/') : base || '/';
        const destination = base + (writesPath ? '/fr/account' : '/account');
        for (const [target, expected] of [
          [base + '/account?tab=1#top', destination + '?tab=1#top'],
          [base + '/account/?tab=1#top', destination + '/?tab=1#top'],
          [origin + base + '/account', destination],
          ['https://evil.example/account', fallback], ['//evil.example/account', fallback],
          ['\\\\evil.example/account', fallback], ['/%2f%2fevil.example', fallback],
          ['%2f%2fevil.example', fallback], ['%252f%252fevil.example', fallback],
          ['/%5cevil.example', fallback], ['%zz', fallback], ['javascript:alert(1)', fallback],
        ]) {
          const response = handle(event(endpoint, target));
          assert.equal(response.status, status);
          assert.equal(response.headers.get('location'), expected, target);
          if (writesCookie) assert.match(response.headers.get('set-cookie'), /^LANG=fr;/);
          else assert.equal(response.headers.get('set-cookie'), null);
        }
        const previous = origin + base + '/previous';
        assert.equal(handle(event(endpoint, '//evil.example', previous)).headers.get('location'),
          base + (writesPath ? '/fr/previous' : '/previous'));
        assert.equal(handle(event(endpoint, undefined, 'https://evil.example/previous')).headers.get('location'), fallback);
        assert.equal(handle(event('/locale/%66r' + suffix, base + '/encoded')).headers.get('location'),
          base + (writesPath ? '/fr/encoded' : '/encoded'));
      }
    });
  }
}

test('cookie persistence retains the selected receiver and propagates transport errors', () => {
  const web = createWebLocaleI18n(runtime, {}, {origin});
  const failure = new Error('cookie sink rejected the write');
  const cookies = {
    set(name, value, options) {
      assert.equal(this, cookies);
      assert.equal(name, 'LINGUINI_LOCALE');
      assert.equal(value, 'fr');
      assert.equal(options.httpOnly, true);
      assert.equal(options.secure, true);
      throw failure;
    },
  };
  const headers = {append() { assert.fail('cookie sink should have precedence'); }};
  assert.throws(() => persistLocaleCookie(web, {cookies, headers}, 'fr', {origin, httpOnly: true}),
    error => error === failure);
});
