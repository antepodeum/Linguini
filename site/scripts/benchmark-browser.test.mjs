import assert from 'node:assert/strict';
import test from 'node:test';
import { readFile } from 'node:fs/promises';
import { chromium } from 'playwright';
import { serve } from './browser-host.mjs';

async function openBenchmarks(context, origin) {
  origin ??= await serve(context);
  const browser = await chromium.launch();
  context.after(() => browser.close());
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  context.after(() => assert.deepEqual(errors, []));
  return { origin, page, panel: page.locator('#benchmarks') };
}

test('the dev server serves every selected report without a locale redirect', async context => {
  const { createServer } = await import('vite');
  const server = await createServer({
    cacheDir: 'node_modules/.vite-report-test',
    server: { host: '127.0.0.1', port: 0, watch: null, hmr: false },
  });
  context.after(() => server.close());
  await server.listen();
  const { page, panel, origin } = await openBenchmarks(context, server.resolvedUrls.local[0]);
  // The client entry and universal hooks load concurrently. Exercise hooks first.
  const hooks = page.waitForResponse(
    response => new URL(response.url()).pathname.endsWith('/src/hooks.ts'),
    { timeout: 90000 }
  );
  await page.route('**/runtime/client/entry.js*', async route => {
    await hooks;
    await route.continue();
  });
  await page.goto(origin.replace(/[/]?$/, '/en/'), { waitUntil: 'networkidle', timeout: 90000 });
  for (const host of ['solid', 'react', 'svelte']) {
    await panel.locator('[data-host="' + host + '"]').press('Enter');
    await panel.locator('ol[data-report="' + host + '"]').waitFor();
  }
  const { assets } = await server.ssrLoadModule('/src/lib/benchmarks/assets.ts');
  assert.equal(Object.keys(assets).length, 7);
  for (const [file, url] of Object.entries(assets)) {
    const response = await fetch(new URL(url, origin), { redirect: 'manual' });
    assert.equal(response.status, 200, url);
    assert.deepEqual(await response.json(), JSON.parse(await readFile('src/lib/benchmarks/' + file, 'utf8')));
  }
});

test('the first chart is server-rendered and framework reports load once on demand', async context => {
  const { page, origin, panel } = await openBenchmarks(context);
  const response = await fetch(origin + '/en/');
  assert.match(await response.text(), /<ol [^>]*data-report="svelte"/);
  const requests = [];
  let releaseVue;
  const gate = new Promise(resolve => { releaseVue = resolve; });
  let fail = true;
  await page.route(/\/assets\/[^/]+\.json$/, async route => {
    const host = new URL(route.request().url()).pathname.split('/').pop().split('.')[0];
    requests.push(host);
    if (host === 'vue') await gate;
    if (host === 'solid' && fail) {
      fail = false;
      return route.fulfill({ status: 503, body: '' });
    }
    await route.continue();
  });
  await page.goto(origin + '/en/', { waitUntil: 'networkidle' });
  assert.deepEqual(requests, []);
  const select = id => panel.locator('[data-host="' + id + '"]').press('Enter');
  const current = id => panel.locator('ol[data-report="' + id + '"]').waitFor();
  await select('vue');
  await panel.locator('[data-host="vue"][aria-busy=true]').waitFor();
  await current('svelte');
  await select('react');
  await current('react');
  const settled = page.waitForResponse(/\/vue\.[^/]+\.json$/);
  releaseVue();
  await (await settled).finished();
  await page.waitForLoadState('networkidle');
  assert.equal(await panel.locator('ol').getAttribute('data-report'), 'react');
  await select('vue');
  await current('vue');
  await select('solid');
  await panel.getByRole('alert').waitFor();
  await current('vue');
  await panel.getByRole('alert').getByRole('button').press('Enter');
  await current('solid');
  assert.equal(await panel.getByRole('alert').count(), 0);
  await select('svelte');
  await current('svelte');
  await select('react');
  await current('react');
  assert.deepEqual(requests, ['vue', 'react', 'solid', 'solid']);
  for (const host of ['sveltekit', 'nuxt', 'sveltekit', 'nuxt', 'svelte']) {
    await select(host);
    await current(host);
  }
  assert.deepEqual(requests, ['vue', 'react', 'solid', 'solid', 'sveltekit', 'nuxt']);
});

test('each framework exposes only its measured modes and ranks verified results', { timeout: 45_000 }, async context => {
  const { page, origin, panel } = await openBenchmarks(context);
  await page.goto(origin + '/en/', { waitUntil: 'networkidle' });
  for (const host of ['svelte', 'sveltekit', 'vue', 'nuxt', 'react', 'solid', 'tanstack', 'nextjs']) {
    const report = JSON.parse(await readFile(new URL('../src/lib/benchmarks/data/' + host + '.json', import.meta.url)));
    await panel.locator('[data-host="' + host + '"]').press('Enter');
    await panel.locator('ol[data-report="' + host + '"]').waitFor();
    assert.equal(await panel.locator('.hosts [aria-pressed=true]').getAttribute('data-host'), host);
    const supportsScope = !report.ssr && report.rows.some(row => row.mode.startsWith('scoped-'));
    const scope = panel.locator('.scope');
    assert.equal(await scope.count(), Number(supportsScope));
    assert.equal(await panel.locator('.strategy button').count(), report.ssr ? 0 : 2);
    if (report.ssr) assert.equal(await panel.locator('.delivery').textContent(), 'SSR · Per page · Dynamic');
    for (const mode of new Set(report.rows.map(row => row.mode))) {
      if (mode === 'base') continue;
      if (supportsScope && mode.startsWith('scoped-') !== (await scope.getAttribute('aria-pressed') === 'true')) {
        await scope.press('Space');
      }
      if (!report.ssr) await panel.locator('.strategy button').nth(Number(mode.endsWith('dynamic'))).press('Enter');
      const rows = report.rows.filter(row => row.mode === mode || row.id === 'base');
      const winners = rows[0].values.map((_, index) => {
        const eligible = rows.filter(row => row.id !== 'base' && !row.failed && !row.unavailable && row.values[index]);
        const best = Math.min(...eligible.map(row => row.values[index][0]));
        return eligible.length < 2 ? [] : eligible.filter(row => row.values[index][0] === best).map(row => row.id).sort();
      });
      const missingIcons = await panel.locator('ol img').evaluateAll(async images => {
        await Promise.all(images.map(image => { image.loading = 'eager'; return image.decode(); }));
        return images.filter(image => !image.naturalWidth).map(image => image.src);
      });
      assert.deepEqual(missingIcons, []);
      await panel.locator('.metrics button').first().press('Enter');
      await panel.locator('.toggle').press('Enter');
      assert.equal(await panel.locator('.legend .winner').count(), Number(winners.some(ids => ids.length)));
      const metricLabels = await panel.locator('.metrics button').allTextContents();
      const legend = await panel.locator('.legend').textContent();
      const active = panel.locator('thead button[aria-pressed=true]');
      assert.equal(await active.count(), 1);
      assert.ok((await active.textContent()).startsWith(metricLabels[0]));
      if (report.ssr) {
        assert.equal(await panel.locator('th[aria-sort]').count(), 0);
        await panel.locator('thead button').nth(1).press('Space');
        assert.equal((await active.textContent()).trim(), 'JS files');
        assert.equal(await panel.locator('th[aria-sort]').count(), 0);
        assert.deepEqual(await panel.locator('tbody tr').evaluateAll(rows => rows.map(row => row.dataset.library)),
          ['linguini', 'base']);
        assert.deepEqual(metricLabels.slice(0, 3), ['HTML', 'JS files', 'JavaScript']);
        assert.match(legend, /without a translation library\. No ranking\./);
        assert.equal(await panel.locator('table .winner').count(), 0);
      } else {
        assert.equal(await panel.locator('th[aria-sort=other] button[aria-pressed=true]').count(), 1);
        for (const [i, ids] of winners.entries()) {
          if (!ids.length) assert.ok(legend.includes(metricLabels[i]), legend);
        }
      }
      const results = await panel.locator('tbody tr').evaluateAll(entries => entries.map(row => [
        row.dataset.library, !!row.querySelector('.warning'), Array.from(row.querySelectorAll('td'), cell => [
          cell.textContent.trim(), !!cell.querySelector('.winner'), !!cell.querySelector('.noisy')
        ])
      ]));
      assert.equal(results.length, rows.length);
      for (const row of rows) {
        const displayed = results.find(([id]) => id === row.id);
        const timing = ['e2ePageLoad', 'hydration', 'e2e'];
        assert.deepEqual(displayed, [row.id, !!row.failed, row.values.map((value, i) => [
          String(value?.[0] ?? '—'), winners[i].includes(row.id), !!row.noisy?.includes(timing[i - 5])
        ])], [host, mode, row.id].join('/'));
      }
      await panel.locator('.toggle').press('Enter');
      for (const [i, expected] of winners.entries()) {
        await panel.locator('.metrics button').nth(i).press('Enter');
        const order = await panel.locator('li').evaluateAll(items => items.map(item => item.dataset.library));
        assert.equal(order.at(-1), 'base');
        const excluded = rows.filter(row => row.failed || row.unavailable).map(row => row.id);
        assert.deepEqual(order.slice(-excluded.length - 1, -1).sort(), excluded.sort());
        if (expected.length) assert.ok(expected.includes(order[0]));
        const medals = await panel.locator('li:has(.winner)').evaluateAll(items => items.map(item => item.dataset.library).sort());
        assert.deepEqual(medals, expected, [host, mode, i].join('/'));
        const readings = await panel.locator('li .reading > span:last-of-type').allTextContents();
        const unit = i < 3 ? (report.ssr && i === 1 ? '' : ' KiB') : i < 5 ? ' %' : ' ms';
        assert.deepEqual(readings.map(value => value.trim()), order.map(id => {
          const value = rows.find(row => row.id === id).values[i];
          return value ? value[0] + unit : '—';
        }), [host, mode, i].join('/'));
      }
    }
  }
});

test('each integration shows its own consumer, adapter and setup guide', async context => {
  const { page, origin } = await openBenchmarks(context);
  const { integrations } = await import('../src/lib/integrations.ts');
  const { examples } = await import('../examples/checkout.mjs');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(origin + '/en/', { waitUntil: 'networkidle' });
  const guide = page.locator('#web');
  assert.equal(await guide.locator('[data-host]').count(), 8);
  assert.equal(await guide.locator('pre').textContent(), examples['svelte-ts'].source);
  for (const width of [1440, 760, 375]) {
    await page.setViewportSize({ width, height: 900 });
    const labels = await page.locator('.controls, .fields').evaluateAll(groups =>
      groups.map(group => document.getElementById(group.getAttribute('aria-labelledby')).innerText));
    assert.equal(new Set(labels).size, 2);
    await guide.locator('.switches button').first().press('Enter');
    await page.locator('.hero .file a').press('Enter');
    await page.waitForURL('**/#web');
    assert.equal(await guide.locator('.switches button').last().getAttribute('aria-pressed'), 'true');
    const height = (await guide.boundingBox()).height;
    for (const language of ['js', 'ts']) {
      await guide.locator('.languages button').nth(Number(language === 'ts')).press('Space');
      for (const [id, example] of Object.entries(integrations)) {
        const button = guide.locator('[data-host="' + id + '"]');
        await button.press('Enter');
        assert.equal(await button.getAttribute('aria-pressed'), 'true');
        assert.equal(await button.evaluate(el => el === document.activeElement), true);
        assert.equal(await button.locator('svg, img').count(), 1);
        const code = guide.locator('pre');
        assert.equal(await code.textContent(), examples[id + '-' + language].source);
        assert.ok(await code.locator('span[style]').count() > 5);
        const file = language === 'js' ? example.file.replace('.tsx', '.jsx') : example.file;
        assert.equal(await guide.locator('.switches [aria-pressed=true]').textContent(), file);
        assert.equal(await page.locator('.hero .file select').inputValue(), id);
        assert.equal(await code.evaluate(el => el.scrollWidth <= el.clientWidth), true, id + ' at ' + width);
        const link = await guide.locator('.guide').getAttribute('href');
        const path = id === 'sveltekit' ? 'docs/web-sveltekit.md' : 'packages/' + example.adapter + '/README.md';
        assert.ok(link.endsWith('/' + path));
        assert.ok(await readFile('../' + path, 'utf8'));
        assert.ok((await guide.locator('.binding').textContent()).includes(example.setup));
        assert.equal((await guide.boundingBox()).height, height, id + ' at ' + width);
      }
    }
  }
});

test('benchmark switches keep the baseline visible and reset scrolled rankings', async context => {
  const { page, panel, origin } = await openBenchmarks(context);
  await page.goto(origin + '/en/', { waitUntil: 'networkidle' });
  for (const width of [1440, 820, 375]) {
    await page.setViewportSize({ width, height: 900 });
    await panel.locator('[data-host="svelte"]').press('Enter');
    await panel.locator('ol[data-report="svelte"]').waitFor();
    await panel.locator('.metrics button').nth(2).press('Space');
    const chart = panel.locator('ol');
    assert.ok(await chart.evaluate(node => node.lastElementChild.getBoundingClientRect().bottom
      <= node.getBoundingClientRect().bottom + 1), 'base app at ' + width);
    const height = (await panel.boundingBox()).height;
    await panel.locator('[data-host="nextjs"]').press('Enter');
    await panel.locator('ol[data-report="nextjs"]').waitFor();
    assert.equal((await panel.boundingBox()).height, height);
    await panel.locator('.toggle').press('Enter');
    const viewport = panel.locator('.scroll');
    await viewport.evaluate(node => { node.scrollTop = node.scrollHeight; });
    assert.ok(await viewport.evaluate(node => node.tabIndex === 0 && node.scrollTop > 0));
    await panel.locator('.metrics button').first().press('Enter');
    assert.equal(await viewport.evaluate(node => node.scrollTop), 0);
    await panel.locator('.toggle').press('Enter');
  }
});
