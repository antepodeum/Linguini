import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { applications, hosts, libraryId } from './hosts.mjs';
import { checkDelivery, checkSamples } from './samples.mjs';
import { summarize } from './summary.mjs';

const read = file => JSON.parse(readFileSync(join(process.env.BLOOM, file), 'utf8'));
const round = value => Number(value.toFixed(1));

function range(section, average, field) {
  const values = Object.values(section.byLocale).map(data => data[field]).filter(Boolean);
  if (average == null) return null;
  return values.length ? [average, Math.min(...values.map(v => v.min)), Math.max(...values.map(v => v.max))]
    : [average, average, average];
}

// Use the same fields, ranges, KB conversion and precision as Intlayer's benchmarkMetrics.ts.
// Null means the probe wasn't available. In particular it must never rank as zero.
function measurements(global, { components, pageBundle, rendering, reactivity }) {
  const bytes = global.libSize.gzip;
  return [
    global.libSize.status === 'ok' ? [bytes, bytes, bytes] : null,
    components.gzipAvg == null ? null : [components.gzipAvg, components.gzipMin, components.gzipMax],
    pageBundle.jsGzipAvg == null ? null : [pageBundle.jsGzipAvg, pageBundle.jsGzipMin, pageBundle.jsGzipMax],
    range(pageBundle, pageBundle.localeLeakAvgPct, 'localeLeakPct'),
    range(pageBundle, pageBundle.otherPageContentLeakAvgPct, 'otherPageContentLeakPct'),
    range(rendering, rendering.e2ePageLoadAvgMs, 'e2ePageLoad'),
    range(rendering, rendering.hydrationAvgMs, 'hydration'),
    range(reactivity, reactivity.e2eAvgMs, 'e2e')
  ].map((values, i) => values?.map(v => round(v / (i < 3 ? 1024 : 1))) ?? null);
}

const host = process.argv[2] ?? 'svelte';
const inventory = applications(host);
const [framework, runtime] = hosts[host];
const summaries = summarize(host, new Set(inventory.map(app => app.mode)));
const base = inventory[0].name;
const { packages, environment } = read('results/' + base + '/rendering-en.json');
const { browserVersion: chromium } = environment;
const componentCount = summaries.get(base).data.components.count;
assert.ok(componentCount && chromium && packages[runtime]);
const exists = file => existsSync(join(process.env.BLOOM, file));
const dates = new Set();
function readSample(file) {
  const sample = read(file);
  if (sample.timestamp) dates.add(new Date(sample.timestamp).toISOString().slice(0, 10));
  return sample;
}

const rows = inventory.map(({ name, mode, path }) => {
  const directory = 'results/' + name;
  if (exists(directory + '/run-failed')) {
    assert.ok(mode !== 'base' && !path.endsWith('/linguini-app'), name);
    const id = libraryId(host, mode, name);
    return { id, mode, unavailable: true, version: null, values: Array(8).fill(null) };
  }
  const summary = summaries.get(name);
  assert.ok(summary, 'Missing measurement for ' + name);
  const { id, data, global } = summary;
  assert.equal(id, mode === 'base' ? 'base' : libraryId(host, mode, name), name);
  assert.equal(data.measuredCategory, mode, name);
  assert.equal(id === 'linguini', path.endsWith('/linguini-app'), name);
  const noisy = checkSamples(readSample, directory, chromium);
  if (mode !== 'base') checkSamples(read, 'paired-baselines/' + name, chromium, true);
  const values = measurements(global, data);
  if (exists(directory + '/components-failed')) values[1] = null;
  if (exists(directory + '/library-failed')) values[0] = null;
  const failed = exists(directory + '/content-failed');
  // Bloom can report the manifest tag even when the probe resolved the package.
  let version = read(directory + '/rendering-en.json').packages[id] ?? global.version;
  if (id === 'linguini') {
    for (const locale of ['en', 'fr']) {
      const visits = read(directory + '/pages-bundle-' + locale + '.json').results;
      for (const row of visits) {
        assert.equal(row.locale, locale, row.path);
        checkDelivery(row, {
          eagerLocales: framework.startsWith('vite-') && mode.endsWith('static'),
          eagerPages: host === 'svelte' && mode === 'static' ? ['home'] : [],
        });
      }
    }
    const versions = read(directory + '/components-size.json').packages;
    version = versions['@antepodeum/linguini-' + (runtime === 'svelte' ? 'svelte' : 'web')];
    assert.equal(data.components.count, componentCount, name);
    assert.equal(failed, false, name);
    assert.ok(version && values.every(value => value !== null), name);
  }
  for (const triple of values) {
    if (triple) assert.ok(triple.every(Number.isFinite) && triple[1] <= triple[0] && triple[0] <= triple[2], name);
  }
  return { id, mode, version, values, ...(failed && { failed }), ...(noisy.length && { noisy }) };
});

const commit = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: process.env.BLOOM, encoding: 'utf8' }).trim();
const days = [...dates].sort();
assert.ok(days.length, 'Missing benchmark dates');
const metadata = {
  host, date: days.length === 1 ? days[0] : days[0] + ' – ' + days.at(-1), commit, chromium, componentCount,
  runtime: packages[runtime], ...(framework !== 'nextjs' && { vite: packages.vite }),
};
console.log(JSON.stringify(metadata, null, 2).slice(0, -2) + ',\n  "rows": [\n' +
  rows.map(row => '    ' + JSON.stringify(row)).join(',\n') + '\n  ]\n}');
