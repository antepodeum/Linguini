import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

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

const rows = [];
for (const mode of ['static', 'dynamic']) {
  const { libs } = read('bloom-vite_svelte-' + mode + '.json');
  for (const [id, lib] of Object.entries(libs)) {
    const data = lib[mode];
    if (!data || data.isFallback || (mode === 'dynamic' && id === 'base')) continue;
    const directory = 'results/' + data.appName;
    let noisy = false;
    for (const locale of ['en', 'fr']) {
      const pages = read(directory + '/pages-bundle-' + locale + '.json');
      assert.equal(pages.results.length, 10, data.appName);
      assert.equal(new Set(pages.results.map(r => r.page)).size, 10);
      for (const probe of ['rendering', 'reactivity']) {
        const sample = read(directory + '/' + probe + '-' + locale + '.json');
        assert.equal(sample.iterations, 15, data.appName);
        for (const metric of probe === 'rendering' ? ['e2ePageLoad', 'hydration'] : ['e2e']) {
          if (sample[metric]?.cv > .15) noisy = true;
        }
      }
    }
    const version = id === 'linguini'
      ? read(directory + '/components-size.json').packages['@antepodeum/linguini-svelte']
      : lib.global.version;
    const failed = existsSync(join(process.env.BLOOM, directory, 'content-failed'));
    const values = measurements(lib.global, data);
    if (id === 'linguini') {
      assert.equal(data.components.count, 33);
      assert.equal(failed, false);
      assert.ok(version && values.every(value => value !== null));
    }
    rows.push({ id, mode, version, failed, noisy, values });
  }
}
assert.equal(rows.length, 12);
for (const row of rows) console.log(JSON.stringify(row));
