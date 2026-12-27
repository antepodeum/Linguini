import assert from 'node:assert/strict';
import { readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { apps, read, replace, json, languages, original, dictionary, reference } from './files.mjs';

function careers(folder, { next = false, compiled = false } = {}) {
  const pages = join(folder, 'components/pages/careers');
  const positions = 'components/pages/careers/OpenPositions.tsx';
  writeFileSync(join(folder, positions), (next ? '"use client";\n\n' : '') + read(join(original, positions)));
  const benefits = join(pages, 'CareersBenefits.tsx');
  const source = read(benefits);
  if (!source.includes('careers-benefits.remoteFirst')) {
    const entries = [
      ['remoteFirst', 'workFromAnywhereInThe'],
      ['competitivePay', 'topOfMarketCompensation'],
      ['openSourceTime', 'x20TimeForOssContributions'],
    ];
    const call = (key) =>
      'i18n._({ id: "careers-benefits.' +
      key +
      '", message: ' +
      JSON.stringify(reference('en').careersBenefits[key]) +
      ' })';
    writeFileSync(
      benefits,
      source.replace(
        /const benefits = \[[^]*?\];/,
        'const benefits = [\n' +
          entries
            .map(([label, value]) => '    { label: ' + call(label) + ', value: ' + call(value) + ' },')
            .join('\n') +
          '\n  ];'
      )
    );
  }
  for (const locale of languages) {
    const copy = reference(locale);
    const dir = join(folder, 'locales', locale);
    const additions = {};
    for (const [prefix, values] of [
      ['careers-benefits', copy.careersBenefits],
      ['open-positions', copy.openPositions],
    ]) {
      for (const [key, value] of Object.entries(values)) additions[prefix + '.' + key] = value;
    }
    const names = readdirSync(dir);
    for (const file of names.filter((name) => name.endsWith('.json'))) {
      const path = join(dir, file);
      const messages = JSON.parse(read(path));
      if ('settings.preferences.chinese' in messages) {
        const baseline = dictionary(join(original, 'locales', locale), 'messages');
        additions['settings.preferences.chinese'] = baseline['preferences-section.chineseSimplifiedZhCn'];
      }
      json(path, { ...messages, ...additions });
    }
    if (compiled) {
      const module = names.includes('careers.mjs') ? 'careers.mjs' : 'messages.mjs';
      patchCompiledLiterals(join(dir, module), additions);
    }
  }
}

// The standalone Lingui examples ship precompiled catalogs. Only the missing
// literal messages change. Preserve compiled ICU tokens and namespace boundaries.
function patchCompiledLiterals(file, additions) {
  const source = read(file);
  const match = /JSON\.parse\((.*)\)/.exec(source);
  assert.ok(match, file);
  const compiled = JSON.parse(JSON.parse(match[1]));
  for (const [id, text] of Object.entries(additions)) {
    assert.equal(typeof text, 'string', id);
    assert.doesNotMatch(text, /[{}]/, id);
    compiled[id] = [text];
  }
  writeFileSync(
    file,
    source.replace(match[1], () => JSON.stringify(JSON.stringify(compiled)))
  );
}

function alignProductKeys(folder) {
  const component = read(join(folder, 'components/pages/products/ProductsGrid.tsx'));
  for (const locale of languages) {
    const path = join(folder, 'locales', locale, 'products.mjs');
    const used = Object.entries(productLabels(locale)).filter(([key]) =>
      component.includes(JSON.stringify(key))
    );
    patchCompiledLiterals(path, Object.fromEntries(used));
  }
}

export function alignLingui(host) {
  for (const mode of ['static', 'dynamic', 'scoped-static', 'scoped-dynamic']) {
    if (host === 'nextjs') {
      const folder = join(apps, 'nextjs-' + mode, 'lingui-app');
      careers(folder, { next: true, compiled: true });
      if (mode === 'scoped-static') alignProductKeys(folder);
    }
    if (host === 'tanstack') {
      const folder = join(apps, 'tanstack-start-react-' + mode, 'lingui-app/src');
      if (mode !== 'dynamic') careers(folder, { compiled: true });
      if (mode !== 'static') alignProductKeys(folder);
    }
  }

  for (const mode of ['static', 'dynamic']) {
    if (host === 'nextjs')
      careers(join(apps, 'nextjs-' + mode, 'intlayer-compat-lingui-app'), { next: true });
    if (host !== 'tanstack') continue;
    const dir = join(apps, 'tanstack-start-react-' + mode);
    careers(join(dir, 'intlayer-compat-lingui-app/src'));
  }
  if (host === 'tanstack') {
    useTranslatedRoutes();
    alignCompatibilityCatalogs();
  }
}

function useTranslatedRoutes() {
  // These two routes in the scoped static example still contain literal English.
  // Their siblings already use the app's per-route Lingui provider and keys.
  for (const page of ['settings', 'team']) {
    const dir = 'lingui-app/src/components/pages/' + page;
    const source = join(apps, 'tanstack-start-react-scoped-dynamic', dir);
    const target = join(apps, 'tanstack-start-react-scoped-static', dir);
    for (const file of readdirSync(source).filter((name) => name.endsWith('.tsx'))) {
      const component = read(join(source, file));
      assert.ok(component.includes('useLingui'), file);
      writeFileSync(join(target, file), component);
    }
  }
}

function alignCompatibilityCatalogs() {
  for (const locale of languages) {
    const file = join(original, 'locales', locale, 'messages.json');
    json(file, { ...JSON.parse(read(file)), ...productLabels(locale) });
  }
  // Give the compat loader a single namespace separator for imperative lookups.
  for (const mode of ['static', 'dynamic']) {
    const folder = join(apps, 'tanstack-start-react-' + mode, 'intlayer-compat-lingui-app/src');
    for (const locale of languages) {
      const dir = join(folder, 'locales', locale);
      for (const name of readdirSync(dir).filter((name) => name.endsWith('.json'))) {
        const file = join(dir, name);
        const messages = JSON.parse(read(file));
        if (mode === 'static') {
          for (const [key, value] of Object.entries(messages)) {
            if (key.startsWith('settings.')) {
              messages[key.replace('settings.', 'settings-')] = value;
              delete messages[key];
            }
          }
        } else {
          messages['banner.warning'] = messages.mockBanner;
        }
        json(file, messages);
      }
    }
    if (mode === 'static') {
      const settings = join(folder, 'components/pages/settings');
      for (const name of readdirSync(settings).filter((name) => name.endsWith('.tsx'))) {
        const file = join(settings, name);
        writeFileSync(file, read(file).replaceAll('"settings.', '"settings-'));
      }
    } else {
      replace(join(folder, 'components/MockBanner.tsx'), 'i18n._("mockBanner")', 'i18n._("banner.warning")');
      const pricing = join(folder, 'components/pages/pricing/PricingTiers.tsx');
      replace(
        pricing,
        'message: "5 benchmark runs/day"',
        'message: "{runs} benchmark runs/day", values: { runs: 5 }'
      );
      replace(pricing, 'message: "3 libraries"', 'message: "{libs} libraries", values: { libs: 3 }');
    }
  }
}

// The dynamic application uses the old products.* IDs with the newer
// products-grid.* dictionary. Use the same keys as the working static component.
function productLabels(locale) {
  const folder = join(apps, 'tanstack-start-react-static/intlayer-compat-lingui-app/src/locales', locale);
  const entries = Object.entries(dictionary(folder, 'messages'));
  return Object.fromEntries(entries.filter(([key]) => key.startsWith('products.')));
}
