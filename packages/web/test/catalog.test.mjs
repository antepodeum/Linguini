import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createCatalog, createLocaleStore} from '../dist/catalog.js';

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
