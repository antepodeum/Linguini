import assert from 'node:assert/strict';

export async function assertComputedMessages(server) {
  await Promise.all(['fr','ru','en','fr','en','ru'].map(async locale => {
    const response = await server.respond(new Request(`http://localhost/${locale}/message-lab/`),{getClientAddress:()=>'127.0.0.1'});
    assert.equal(response.status,200);
    const html = await response.text();
    const skeletonDates = {fr:'2 janv. 2024',ru:'2 янв. 2024 г.',en:'Jan 2, 2024'};
    assert.ok(html.includes(skeletonDates[locale]),`${locale} omitted its compiled skeleton date`);
    const native = (await import(`../src/lib/generated/linguini/locales/${locale}/main.js`)).main;
    for (const value of [native.hero.title,native.hero.tagline,native.playground.number_format(1299.5),native.playground.currency_format(1299.5),'Base-only message fallback']) {
      assert.ok(html.includes(value.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')), `${locale} finite SSR omitted ${JSON.stringify(value)}`);
    }
    const header = response.headers.get('link');
    const {payloads} = await import('../.svelte-kit/output/server/linguini-page-manifest.js');
    assert.ok(header?.includes(`</${payloads['/message-lab'][locale]}>; rel="modulepreload"; media="(scripting: enabled)"`));
  }));
}

export async function assertHomepageMessages(server) {
  const locales = ['fr', 'ru', 'en', 'ru', 'en', 'fr'];
  await Promise.all(locales.map(async locale => {
    const response = await server.respond(new Request(`http://localhost/${locale}/`), {getClientAddress:() => '127.0.0.1'});
    assert.equal(response.status, 200);
    const html = await response.text();
    const messages = (await import(`../src/lib/generated/linguini/locales/${locale}/main.js`)).main;
    assert.ok(html.includes(`<html lang="${locale}" dir="ltr">`));
    const values = [
      messages.hero.tagline,
      messages.playground.sentence({fruit:'apple', size:'small', count:3, amount:1299.5, date:'2026-05-19'}),
      messages.playground.cart_summary(3, 'apple'),
      messages.playground.number_format({value:1299.5}),
      messages.playground.currency_format(1299.5),
      messages.playground.date_format({date:'2026-05-19'}),
      messages.playground.override_format({date:'2026-05-19', amount:1299.5}),
      messages.playground.size_line('small'),
    ];
    for (const value of values) {
      const escaped = value.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
      assert.ok(html.includes(escaped), `${locale} SSR did not render ${JSON.stringify(value)}`);
    }
  }));
}
