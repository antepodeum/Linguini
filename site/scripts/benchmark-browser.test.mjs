import assert from 'node:assert/strict';
import test from 'node:test';
import { readFile } from 'node:fs/promises';
import { chromium } from 'playwright';
import { serve } from './browser-host.mjs';

async function openBenchmarks(context) {
  const origin = await serve(context);
  const browser = await chromium.launch();
  context.after(() => browser.close());
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  context.after(() => assert.deepEqual(errors, []));
  return { origin, page, panel: page.locator('#benchmarks') };
}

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
});

test('each framework exposes only its measured modes and ranks verified results', { timeout: 45_000 }, async context => {
  const { page, origin, panel } = await openBenchmarks(context);
  await page.goto(origin + '/en/', { waitUntil: 'networkidle' });
  for (const host of ['svelte', 'vue', 'react', 'solid', 'tanstack', 'nextjs']) {
    const report = JSON.parse(await readFile(new URL('../benchmark/' + host + '.json', import.meta.url)));
    await panel.locator('[data-host="' + host + '"]').press('Enter');
    await panel.locator('ol[data-report="' + host + '"]').waitFor();
    assert.equal(await panel.locator('.hosts [aria-pressed=true]').getAttribute('data-host'), host);
    const supportsScope = report.rows.some(row => row.mode.startsWith('scoped-'));
    const scope = panel.locator('.scope');
    assert.equal(await scope.count(), Number(supportsScope));
    for (const mode of new Set(report.rows.map(row => row.mode))) {
      if (mode === 'base') continue;
      if (supportsScope && mode.startsWith('scoped-') !== (await scope.getAttribute('aria-pressed') === 'true')) {
        await scope.press('Space');
      }
      await panel.locator('.strategy button').nth(Number(mode.endsWith('dynamic'))).press('Enter');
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
      for (const [i, ids] of winners.entries()) {
        if (!ids.length) assert.ok(legend.includes(metricLabels[i]), legend);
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
      }
    }
  }
});
