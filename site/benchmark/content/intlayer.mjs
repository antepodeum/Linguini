import assert from 'node:assert/strict';
import { readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { root, read, replace, apps } from './files.mjs';

function alignAbout(host, app) {
  // The reference and peer apps still use the original React wording.
  const reference = read(join(root, 'test-utils/fixtures/content', host, 'en/about.txt')).split('\n');
  for (const [component, prefix] of [
    ['AboutHeader', 'This is an open-source test application'],
    ['AboutGrid', 'The same 10-page app'],
    ['WhatWeMeasure', 'How much extra time the library adds'],
  ]) {
    const file = join(app, 'src/components/pages/about', component + '.content.ts');
    const line = reference.find((text) => text.startsWith(prefix));
    assert.ok(line, prefix);
    const source = read(file);
    const entry = source
      .split('\n')
      .find(
        (text) =>
          text.trimStart().startsWith('en: ' + JSON.stringify(prefix).slice(0, -1)) ||
          text.trimStart().startsWith("en: '" + prefix)
      );
    assert.ok(entry, file);
    writeFileSync(file, source.replace(entry, entry.replace(/["'].*["']/, JSON.stringify(line))));
  }
}

export function alignIntlayer(host) {
  for (const mode of ['static', 'dynamic']) {
    const app = join(root, 'apps-benchmark', 'vite-' + host + '-' + mode, host + '-intlayer-app');
    alignAbout('vite-' + host, app);
    // Both apps declare dictionaries. Extracting the "Hero" performance mark
    // can replace Svelte's hero dictionary or read Vue's binding too early.
    replace(
      join(app, 'intlayer.config.ts'),
      'compiler: {\n    enabled: true',
      'compiler: {\n    enabled: false'
    );
  }
  if (host !== 'vue') return;
  for (const mode of ['static', 'dynamic']) {
    const vue = join(apps, 'vite-vue-' + mode, 'vue-intlayer-app');
    replace(
      join(vue, 'src/components/pages/settings/PreferencesSection.content.ts'),
      'Chinese (zh)',
      'Chinese Simplified (zh-CN)'
    );
  }

  // The compat loader expects namespaced keys and literal email addresses.
  const compat = join(apps, 'vite-vue-static/intlayer-compat-vue-i18n-app');
  for (const name of readdirSync(join(compat, 'locales'))) {
    const file = join(compat, 'locales', name);
    const messages = JSON.parse(read(file));
    if (messages.mockBanner) {
      messages.shared.mockBanner = messages.mockBanner;
      delete messages.mockBanner;
      messages.shared.contactEmail = messages.shared.contactEmail.replace("{'@'}", '@');
      writeFileSync(file, JSON.stringify(messages, null, 2) + '\n');
    }
  }
  replace(join(compat, 'src/components/MockBanner.vue'), 't("mockBanner")', 't("shared.mockBanner")');
}
