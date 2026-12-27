import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { checkSamples } from '../samples.mjs';

const host = process.argv[2];
assert.ok(host === 'sveltekit' || host === 'nuxt');
const root = process.env.BLOOM;
const read = file => JSON.parse(readFileSync(join(root, file), 'utf8'));
const app = 'results/' + host + '-linguini';
const base = 'results/' + host + '-base-app';
const paired = 'paired-baselines/' + host + '-linguini';
const { timestamp, packages, environment } = read(app + '/rendering-en.json');
const runtimeKey = host === 'sveltekit' ? '@sveltejs/kit' : 'nuxt';
const runtime = packages[runtimeKey];
const version = packages['@antepodeum/linguini-' + host];
const chromium = environment.browserVersion;
assert.ok(runtime && version && chromium);
const locales = ['en', 'fr'];

function range(values, centers = values) {
  assert.ok(values.every(value => Number.isFinite(value) && value >= 0));
  const mean = centers.reduce((sum, value) => sum + value, 0) / centers.length;
  return [mean, Math.min(...values), Math.max(...values)].map(value => Number(value.toFixed(1)));
}

function pages(directory, translated) {
  assert.ok(!existsSync(join(root, directory, 'content-failed')));
  const rows = locales.flatMap(locale => {
    const data = read(directory + '/pages-bundle-' + locale + '.json');
    assert.equal('results/' + data.app, directory);
    assert.equal(data.packages[runtimeKey], runtime);
    for (const row of data.results) {
      assert.equal(row.locale, locale);
      assert.ok(row.jsFileCount > 0 && row.htmlGzipSize > 0 && row.jsGzipSize > 0, row.path);
      if (translated) {
        // A missing fingerprint set would incorrectly look like zero leakage.
        assert.ok(row.localeLeakage[locale].count > 0 && row.pageLeakage[row.page].count > 0, row.path);
      }
    }
    return data.results;
  });
  return [
    range(rows.map(row => row.htmlGzipSize / 1024)),
    range(rows.map(row => row.jsFileCount)),
    range(rows.map(row => row.jsGzipSize / 1024)),
    translated ? range(rows.map(row => row.localeLeakagePercent)) : null,
    translated ? range(rows.map(row => row.otherPageContentLeakagePercent ?? row.pageLeakagePercent)) : null,
  ];
}

function timings(directory) {
  function measure(probe, field) {
    const samples = locales.map(locale => {
      const sample = read(directory + '/' + probe + '-' + locale + '.json');
      assert.equal(sample.packages[runtimeKey], runtime);
      return sample[field].raw;
    });
    const medians = samples.map(raw => raw.toSorted((a, b) => a - b)[Math.floor(raw.length / 2)]);
    assert.ok(medians.every(value => value > 0), field);
    return range(samples.flat(), medians);
  }
  return [measure('rendering', 'e2ePageLoad'), measure('rendering', 'hydration'), measure('reactivity', 'e2e')];
}

// Use the base run immediately preceding the adapter for timings. Only the
// standalone base run has bundle probes, and its content is English throughout.
checkSamples(read, base, chromium);
const baseNoise = checkSamples(read, paired, chromium, true);
const noise = checkSamples(read, app, chromium);
const commit = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: root, encoding: 'utf8' }).trim();
const rows = [
  { id: 'base', mode: 'base', version: null, values: [...pages(base, false), ...timings(paired)], noisy: baseNoise },
  { id: 'linguini', mode: 'scoped-dynamic', version, values: [...pages(app, true), ...timings(app)], noisy: noise },
];
console.log(JSON.stringify({ host, ssr: true, date: timestamp.slice(0, 10), commit, chromium, runtime, rows }, null, 2));
