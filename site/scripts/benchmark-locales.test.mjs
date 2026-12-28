import assert from 'node:assert/strict';
import test from 'node:test';
import { checkScripts, chunkLocales } from '../benchmark/check-locales.mjs';

test('locale attribution follows downloaded modules even when two translations are identical', () => {
  const chunks = new Map([
    ['/app.js', chunkLocales(['catalogs/header.js'])],
    ['/home.js', chunkLocales(['locales/en/header.js', 'locales/en/hero.js'])],
    ['/other.js', chunkLocales(['locales/ko/header.js'])],
  ]);
  const en = new Set(['en']);
  const row = { path: '/en/', bundleFiles: [
    { type: 'html', url: '/en/' },
    { type: 'js', url: '/app.js' },
    { type: 'js', url: '/home.js' },
  ] };
  checkScripts(row, chunks, en);
  row.bundleFiles.push({ type: 'js', url: '/other.js' });
  assert.throws(() => checkScripts(row, chunks, en), /script languages/);
  checkScripts(row, chunks, new Set(['en', 'ko']));
  chunks.delete('/other.js');
  assert.throws(() => checkScripts(row, chunks, en), /Missing module information/);
});

test('eager and deferred per-message modules both identify their source language', () => {
  assert.deepEqual(chunkLocales([
    'bundler/messages/x7469746c65/x656e.js',
    'bundler/messages/x6d61696e/x6672.js?linguini-scope=00686f6d65-6672',
  ]), new Set(['en', 'fr']));
});
