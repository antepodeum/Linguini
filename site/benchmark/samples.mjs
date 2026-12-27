import assert from 'node:assert/strict';
import { pages } from './catalog.mjs';

export const probes = { rendering: ['e2ePageLoad', 'hydration'], reactivity: ['e2e'] };

export function checkSamples(read, directory, browser, paired = false) {
  const noisy = new Set();
  for (const locale of ['en', 'fr']) {
    if (!paired) {
      const file = directory + '/pages-bundle-' + locale + '.json';
      const results = read(file);
      assert.equal(results.locale, locale, file);
      assert.deepEqual(results.results.map(r => r.page).sort(), pages.toSorted(), file);
    }
    for (const [probe, fields] of Object.entries(probes)) {
      const file = directory + '/' + probe + '-' + locale + '.json';
      const sample = read(file);
      assert.equal(sample.locale, locale, file);
      assert.equal(sample.environment.browserVersion, browser, file);
      assert.equal(sample.iterations, 15, file);
      for (const metric of fields) {
        const { raw, cv } = sample[metric];
        assert.equal(raw.length, 15, file + ' ' + metric);
        assert.ok(raw.every(n => Number.isFinite(n) && n >= 0), file);
        if (cv > .15) noisy.add(metric);
      }
    }
  }
  return [...noisy];
}
