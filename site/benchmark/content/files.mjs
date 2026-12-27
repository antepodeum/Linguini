import assert from 'node:assert/strict';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export const root = process.env.BLOOM;
export const read = (file) => readFileSync(file, 'utf8');

export function replace(file, from, to) {
  const contents = read(file);
  if (contents.includes(to)) return;
  assert.ok(contents.includes(from), file);
  writeFileSync(file, contents.replaceAll(from, to));
}

export const apps = join(root, 'apps-benchmark');
export const languages = readdirSync(join(apps, 'vite-react-static/react-i18next-app/src/i18n/locales'))
  .filter((name) => name.endsWith('.json'))
  .map((name) => name.slice(0, -5));
export const original = join(apps, 'tanstack-start-react-dynamic/intlayer-compat-lingui-app/src');
export const dictionary = (folder, locale) => JSON.parse(read(join(folder, locale + '.json')));
export const reference = (locale) =>
  dictionary(join(apps, 'vite-react-static/react-i18next-app/src/i18n/locales'), locale);
export const json = (file, value) => writeFileSync(file, JSON.stringify(value, null, 2) + '\n');
