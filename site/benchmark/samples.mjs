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

// A zero percentage can mean the detector found no translations at all.
// Verify the raw fingerprint counts before rounding or comparing any scores.
export function checkDelivery(row, { eagerLocales = false, eagerPages = [] } = {}) {
  const { path, locale, page, localeLeakage, pageLeakage } = row;
  const scripts = new Set();
  for (const { type, url } of row.bundleFiles) {
    if (type !== 'js') continue;
    assert.ok(!scripts.has(url), path + ' duplicate script download ' + url);
    scripts.add(url);
  }
  assert.ok(localeLeakage[locale]?.count > 0, path + ' missing active language');
  assert.ok(pageLeakage[page]?.count > 0, path + ' missing active page');
  for (const language of ['en', 'fr']) {
    if (language === locale) continue;
    const count = localeLeakage[language]?.count;
    if (eagerLocales) assert.ok(count > 0, path + ' missing static language ' + language);
    else assert.equal(count, 0, path + ' unexpected language ' + language);
  }
  for (const other of pages) {
    if (other !== page && !eagerPages.includes(other)) {
      assert.equal(pageLeakage[other]?.count, 0, path + ' unexpected page ' + other);
    }
  }
}
