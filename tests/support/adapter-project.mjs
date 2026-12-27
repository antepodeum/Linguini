import { cpSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runCompiler } from '../../site/scripts/compiler.mjs';

const fixture = fileURLToPath(new URL('../fixtures/providers/', import.meta.url));

export function project(t, name, args = ['--no-bundler']) {
  const consumer = process.env.LINGUINI_CONSUMER;
  if (!consumer) throw new Error('Run node packages/scripts/check-packed-adapters.mjs');
  const dir = mkdtempSync(join(consumer, name + '-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  symlinkSync(join(consumer, 'node_modules'), join(dir, 'node_modules'), 'junction');
  const pkg = JSON.parse(readFileSync(join(consumer, 'package.json')));
  writeFileSync(join(dir, 'package.json'), JSON.stringify({ ...pkg, name: 'linguini-' + name }));
  for (const file of ['linguini.toml', 'schema', 'locales', 'catalog.ts']) {
    cpSync(join(fixture, file), join(dir, file), { recursive: true });
  }
  cpSync(join(fixture, name), dir, { recursive: true });
  runCompiler(['build', ...args], { cwd: dir });
  return dir;
}
