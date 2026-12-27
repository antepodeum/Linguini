import assert from 'node:assert/strict';
import test from 'node:test';
import {chromium} from 'playwright';
import {serve,createSsrServer} from './browser-host.mjs';
import {assertComputedMessages,assertHomepageMessages} from './ssr-messages.mjs';
import {execFile} from 'node:child_process';
import {mkdtemp,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {promisify} from 'node:util';

async function assertMessageLab(page,locale,native) {
  const section = name => page.getByRole('region',{name}).locator('p').allTextContents();
  assert.deepEqual(await section('Computed message values'),[native.hero.title,native.hero.tagline]);
  assert.deepEqual(await section('Computed message functions'),[
    native.playground.number_format(1299.5),native.playground.currency_format(1299.5),native.playground.number_format({value:1299.5}),
  ]);
  assert.equal(await page.locator('[data-fallback]').textContent(),'Base-only message fallback');
  assert.equal(await page.locator('[data-skeleton]').textContent(),locale === 'fr' ? '2 janv. 2024' : 'Jan 2, 2024');
}

test('built homepage SSR runs outside the source project working directory', async context => {
  const cwd=await mkdtemp(join(tmpdir(),'linguini-ssr-cwd-'));
  context.after(()=>rm(cwd,{recursive:true,force:true}));
  const helper=new URL('./browser-host.mjs',import.meta.url).href;
  const script=`
    import assert from 'node:assert/strict';
    import {createSsrServer} from ${JSON.stringify(helper)};
    const server=await createSsrServer();
    await Promise.all(['en','fr','ru'].map(async locale=>{
      const response=await server.respond(new Request('http://localhost/'+locale+'/'),{getClientAddress:()=> '127.0.0.1'});
      assert.equal(response.status,200,locale);
      const html=await response.text();
      assert.ok(html.includes('<pre'),locale);
      assert.ok(html.includes('<span style="color:'),locale);
    }));
  `;
  await promisify(execFile)(process.execPath,['--input-type=module','--eval',script],{cwd});
});

test('French prerender hydrates its selected locale and loads only its page payload before explicit switching', {timeout:30_000}, async context => {
  const {payloads} = await import('../.svelte-kit/output/server/linguini-page-manifest.js');
  const payload = (locale, route = '/chunk-lab') => '/' + payloads[route][locale];
  // Hold both framework entry modules until the SSR-declared locale preload arrives.
  // Other preload responses can finish, avoiding HTTP/1 connection starvation.
  // An import discovered by client execution cannot satisfy this gate.
  const origin = await serve(context,{preload:payload('fr')});
  const browser = await chromium.launch();
  context.after(() => browser.close());
  const session = await browser.newContext();
  const page = await session.newPage();
  page.setDefaultTimeout(5000);
  page.setDefaultNavigationTimeout(5000);
  const requests = [];
  const errors = [];
  page.on('request', request => requests.push(new URL(request.url()).pathname));
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => {
    if (/hydration_/i.test(message.text())) errors.push(message.text());
  });
  const files = new Set(Object.values(payloads).flatMap(locales => Object.values(locales).map(file => '/' + file)));
  const requestedPayloads = () => requests.filter(url => files.has(url));
  const fr = (await import('../src/lib/generated/linguini/locales/fr/main.js')).main.hero.tagline;
  const en = (await import('../src/lib/generated/linguini/locales/en/main.js')).main.hero.tagline;
  assert.notEqual(fr, en, 'the hydration probe must distinguish locales');

  const html = await (await fetch(origin + '/fr/chunk-lab/')).text();
  assert.ok(html.includes(fr), 'French text must be present before any client execution');
  assert.ok(html.includes(`media="(scripting: enabled)" href="${payload('fr')}"`), 'SSR must preload only its selected page/locale for script-enabled clients');
  await page.goto(origin + '/fr/chunk-lab/', {waitUntil:'networkidle'});
  assert.deepEqual(requestedPayloads(), [payload('fr')]);
  assert.equal(await page.locator('main p').nth(1).textContent(), fr);
  await page.getByRole('button',{name:'Read deferred copy'}).click();
  await page.getByRole('status',{name:'Deferred copy'}).filter({hasText:fr}).waitFor();
  assert.deepEqual(requestedPayloads(), [payload('fr')], 'a deferred read of prepared messages must not fetch another payload');
  assert.deepEqual(errors, []);

  await page.getByRole('link', {name:'EN', exact:true}).click();
  await page.waitForURL('**/en/chunk-lab/');
  await page.waitForFunction(expected => document.querySelectorAll('main p')[1]?.textContent === expected, en);
  assert.equal(await page.locator('html').getAttribute('lang'), 'en');
  assert.deepEqual(requestedPayloads(), [payload('fr'), payload('en')]);
  await page.getByRole('button',{name:'Read deferred copy'}).click();
  await page.getByRole('status',{name:'Deferred copy'}).filter({hasText:en}).waitFor();
  assert.deepEqual(requestedPayloads(), [payload('fr'), payload('en')]);
  assert.deepEqual(errors, []);

  const ru = (await import('../src/lib/generated/linguini/locales/ru/main.js')).main.hero.tagline;
  async function navigate(href, expected) {
    await page.evaluate(href => {
      const anchor = document.createElement('a');
      anchor.href = href;
      anchor.setAttribute('data-linguini-no-localize','');
      anchor.textContent = 'Navigate payload probe';
      anchor.id = 'payload-navigation';
      document.body.append(anchor);
    }, href);
    await page.locator('#payload-navigation').click();
    await page.waitForURL('**' + href);
    await page.getByText(expected, {exact:true}).first().waitFor();
    assert.equal(await page.locator('html').getAttribute('lang'), href.split('/')[1]);
    await page.locator('#payload-navigation').evaluate(element => element.remove()).catch(() => {});
  }
  await navigate('/ru/', ru);
  assert.deepEqual(requestedPayloads(), [payload('fr'), payload('en'), payload('ru', '/')]);
  await navigate('/ru/chunk-lab/', ru);
  assert.deepEqual(requestedPayloads(), [payload('fr'), payload('en'), payload('ru', '/'), payload('ru')]);
  await navigate('/fr/chunk-lab/', fr);
  assert.deepEqual(requestedPayloads(), [payload('fr'), payload('en'), payload('ru', '/'), payload('ru')], 'a prepared page/locale must not be requested again');
  assert.deepEqual(errors, []);

  for (const locale of ['fr','en']) {
    const native = (await import(`../src/lib/generated/linguini/locales/${locale}/main.js`)).main;
    await navigate(`/${locale}/message-lab/`,native.hero.tagline);
    await page.getByRole('heading',{name:'Message lab',exact:true}).waitFor();
    await assertMessageLab(page,locale,native);
  }
  assert.deepEqual(requestedPayloads(), [payload('fr'),payload('en'),payload('ru','/'),payload('ru'),payload('fr','/message-lab'),payload('en','/message-lab')]);
  assert.deepEqual(errors, []);

  const noJavaScript = await browser.newContext({javaScriptEnabled:false});
  const staticPage = await noJavaScript.newPage();
  const staticRequests = [];
  staticPage.on('request', request => staticRequests.push(new URL(request.url()).pathname));
  await staticPage.goto(origin + '/fr/chunk-lab/');
  assert.equal(await staticPage.locator('main p').nth(1).textContent(), fr);
  await staticPage.goto(origin + '/fr/message-lab/');
  await assertMessageLab(staticPage,'fr',(await import('../src/lib/generated/linguini/locales/fr/main.js')).main);
  assert.deepEqual(staticRequests.filter(file => files.has(file)), []);
});

test('finite computed values, callable references, named calls, and sparse fallback render in concurrent SSR', async () => {
  await assertComputedMessages(await createSsrServer());
});

test('live SSR preloads one selected payload through headers and scripting-disabled clients fetch none', {timeout:30_000}, async context => {
  const {payloads} = await import('../.svelte-kit/output/server/linguini-page-manifest.js');
  const files = new Set(Object.values(payloads).flatMap(locales => Object.values(locales).map(file => '/' + file)));
  const selected = '/' + payloads['/message-lab'].fr;
  const origin = await serve(context,{preload:selected,ssr:await createSsrServer()});
  const browser = await chromium.launch();
  context.after(() => browser.close());
  for (const enabled of [true,false]) {
    const session = await browser.newContext({javaScriptEnabled:enabled});
    const page = await session.newPage();
    const requests = [], errors = [];
    page.on('request',request => requests.push(new URL(request.url()).pathname));
    page.on('pageerror',error => errors.push(error.message));
    page.on('console',message => {if (/hydration_/i.test(message.text())) errors.push(message.text());});
    await page.goto(origin + '/fr/message-lab/',{waitUntil:'networkidle',timeout:5000}).catch(error => {
      throw new Error(`${error.message}; scripting=${enabled}; requests=${JSON.stringify(requests)}; errors=${JSON.stringify(errors)}`,{cause:error});
    });
    const native = (await import('../src/lib/generated/linguini/locales/fr/main.js')).main;
    await assertMessageLab(page,'fr',native);
    assert.deepEqual(requests.filter(file => files.has(file)),enabled ? [selected] : []);
    assert.deepEqual(errors,[]);
    await session.close();
  }
});

test('shared locale metadata declares its original URL dependency to SvelteKit navigation', async () => {
  const server = await createSsrServer();
  for (const locale of ['fr','ru']) {
    const response = await server.respond(new Request(`http://localhost/${locale}/chunk-lab/__data.json`), {getClientAddress:() => '127.0.0.1'});
    assert.equal(response.status, 200);
    const data = await response.json();
    assert.equal(data.type, 'data');
    assert.ok(data.nodes[0].data, 'the shared root must serialize locale metadata');
    assert.equal(data.nodes[0].uses.url, 1, 'the root load must rerun when the localized URL changes');
  }
});

test('a locale preload completed after cross-page navigation cannot overwrite the incoming page', {timeout:30_000}, async context => {
  const {payloads} = await import('../.svelte-kit/output/server/linguini-page-manifest.js');
  const files = new Set(Object.values(payloads).flatMap(locales => Object.values(locales).map(file => '/' + file)));
  const initial = '/' + payloads['/chunk-lab'].fr;
  const delayed = '/' + payloads['/chunk-lab'].en;
  const incoming = '/' + payloads['/'].ru;
  const origin = await serve(context);
  const browser = await chromium.launch();
  let release,started;
  const gate = new Promise(resolve => {release=resolve;});
  const requested = new Promise(resolve => {started=resolve;});
  context.after(async () => {release();await browser.close();});
  const session = await browser.newContext();
  const requests = [],errors = [];
  const page = await session.newPage();
  page.on('request',request => requests.push(new URL(request.url()).pathname));
  page.on('pageerror',error => errors.push(error.message));
  await session.route('**' + delayed,async route => {
    started();await gate;await route.continue();
  });
  await page.goto(origin + '/fr/chunk-lab/',{waitUntil:'networkidle'});
  const completed = page.waitForResponse(response => new URL(response.url()).pathname === delayed).then(response => response.finished());
  await page.getByRole('link',{name:'EN',exact:true}).click();
  await requested;
  await page.evaluate(() => {
    const anchor = document.createElement('a');
    anchor.href = '/ru/';anchor.id = 'pending-locale-navigation';
    anchor.setAttribute('data-linguini-no-localize','');
    anchor.textContent = 'Continue navigation';document.body.append(anchor);
  });
  await page.locator('#pending-locale-navigation').click();
  await page.waitForURL('**/ru/');
  const native = (await import('../src/lib/generated/linguini/locales/ru/main.js')).main;
  await page.getByText(native.hero.tagline,{exact:true}).first().waitFor();
  const persistence = () => page.evaluate(() => [document.cookie, localStorage.getItem('LINGUINI_SITE_LOCALE')]);
  const before = await persistence();
  release();await completed;
  // Join the existing module evaluation and let its preparation continuations finish.
  await page.evaluate(async url => {
    await import(url);
    await new Promise(resolve => requestAnimationFrame(() => resolve()));
  },origin + delayed);
  await page.waitForLoadState('networkidle');
  assert.equal(new URL(page.url()).pathname,'/ru/');
  assert.equal(await page.locator('html').getAttribute('lang'), 'ru');
  assert.equal(await page.locator('html').getAttribute('dir'), 'ltr');
  assert.ok(await page.getByText(native.hero.tagline,{exact:true}).first().isVisible());
  assert.deepEqual(await persistence(),before);
  assert.deepEqual(requests.filter(file => files.has(file)),[initial,delayed,incoming]);
  assert.deepEqual(errors,[]);
});

test('built SvelteKit SSR isolates concurrent locales and renders values, calls, forms, and formatters', async () => {
  await assertHomepageMessages(await createSsrServer());
});

test('phone playground preserves inputs on language change and displays the measured build', {timeout:30_000}, async context => {
  const origin = await serve(context);
  const browser = await chromium.launch();
  context.after(() => browser.close());
  const page = await browser.newPage({viewport:{width:390,height:844}});
  const requests = [];
  page.on('request', request => {
    const path = new URL(request.url()).pathname;
    if (path.includes('/assets/linguini/')) requests.push(path);
  });
  const {payloads} = await import('../.svelte-kit/output/server/linguini-page-manifest.js');
  const {default:report} = await import('../src/lib/benchmarks/data/svelte.json', {with:{type:'json'}});
  await page.goto(origin + '/en/', {waitUntil:'networkidle'});
  const bounds = await page.locator('.controls select').boundingBox();
  assert.ok(bounds && bounds.y >= 0 && bounds.y + bounds.height <= 844);
  await page.locator('#quantity').fill('2');
  await page.locator('.controls select').selectOption('pear');
  assert.equal(await page.locator('output').textContent(), 'Cart has 2 pears');
  await page.locator('header summary').press('Enter');
  await page.locator('a[lang=ru]').press('Enter');
  await page.waitForURL('**/ru/');
  await page.getByText('В корзине 2 груши', {exact:true}).waitFor();
  const chart = page.locator('#benchmarks');
  const units = ['KiB','KiB','KiB','%','%','ms','ms','ms'];
  const colors = new Map();
  for (const [index,mode] of ['static','dynamic'].entries()) {
    await chart.locator('.strategy button').nth(index).press('Enter');
    const apps = new Map();
    for (const row of report.rows) {
      if (row.mode === mode || row.id === 'base') apps.set(row.id, row);
    }
    assert.equal(apps.size, mode === 'static' ? 8 : 5);
    const order = i => {
      const sorted = [...apps.values()].filter(row => row.id !== 'base')
        .sort((a,b) => (a.values[i]?.[0] ?? Infinity) - (b.values[i]?.[0] ?? Infinity));
      return [...sorted.filter(row => !row.failed), ...sorted.filter(row => row.failed), apps.get('base')];
    };
    const winners = units.map((_, i) => {
      const ranked = report.rows.filter(row => row.mode === mode && row.id !== 'base' && !row.failed && !row.unavailable && row.values[i])
        .sort((a,b) => a.values[i][0] - b.values[i][0]);
      return ranked.length < 2 ? [] : ranked.filter(row => row.values[i][0] === ranked[0].values[i][0]).map(row => row.id).sort();
    });
    for (const [i,unit] of units.entries()) {
      await chart.locator('.metrics button').nth(i).press('Space');
      const readings = await chart.locator('li').evaluateAll(nodes => nodes.map(node => [
        node.dataset.library,
        node.querySelector('.reading > span:last-of-type').textContent,
        node.querySelector('.reading small').textContent,
        node.querySelector('.name small').textContent,
        getComputedStyle(node.querySelector('.bar')).backgroundColor,
        node.querySelector('.winner')?.getAttribute('aria-label')
      ]));
      assert.deepEqual(readings.map(row => row[0]), order(i).map(row => row.id));
      assert.ok(!winners[i].length || readings[0][5], 'the lowest verified bar wins');
      assert.deepEqual(readings.filter(row => row[5]).map(row => row[0]).sort(), winners[i]);
      for (const [id,label,range,version,color] of readings) {
        if (!colors.has(id)) colors.set(id, color);
        assert.equal(color, colors.get(id));
        const row = apps.get(id);
        const value = row.values[i];
        assert.equal(label, value ? value[0] + ' ' + unit : '—');
        assert.equal(range, value && value[2] !== value[1] ? value[1] + '–' + value[2] : '');
        assert.equal(version, row.version ?? 'Svelte ' + report.runtime);
      }
    }
    assert.equal(new Set(colors.values()).size, 8);
    assert.equal(await chart.locator('.icon img').count(), apps.size - 1);
    const tile = chart.locator('[data-library="linguini"] .icon');
    const tileColor = await tile.evaluate(node => getComputedStyle(node).backgroundColor);
    assert.notEqual(tileColor, 'rgba(0, 0, 0, 0)');
    await chart.locator('.toggle').press('Enter');
    assert.equal(await tile.evaluate(node => getComputedStyle(node).backgroundColor), tileColor);
    const activeColumnVisible = () => chart.locator('th[aria-sort]').evaluate(column => {
      const bounds = column.getBoundingClientRect();
      const left = column.parentElement.cells[0].getBoundingClientRect().right;
      const right = column.closest('.scroll').getBoundingClientRect().right;
      return bounds.left >= left - 1 && bounds.right <= right + 1;
    });
    assert.ok(await activeColumnVisible(), 'locale switch column on opening the table');
    await chart.locator('.metrics button').first().press('Enter');
    assert.ok(await activeColumnVisible(), 'library column after changing the metric');
    await chart.locator('thead button').nth(2).press('Enter');
    assert.ok(await activeColumnVisible(), 'page column after sorting from the header');
    const table = await chart.locator('tbody tr').evaluateAll(nodes => nodes.map(node => [
      node.dataset.library, Array.from(node.querySelectorAll('td'), cell => [
        cell.textContent.trim(), !!cell.querySelector('.winner')
      ])
    ]));
    const expected = order(2);
    assert.deepEqual(table, expected.map(row => [row.id, row.values.map((v,i) =>
      [String(v?.[0] ?? '—'), winners[i].includes(row.id)])]));
    await chart.locator('.toggle').press('Enter');
  }
  assert.deepEqual(requests,['/' + payloads['/'].en,'/' + payloads['/'].ru]);
});
