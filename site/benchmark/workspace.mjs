import { cpSync, mkdirSync, readdirSync, symlinkSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const packages = fileURLToPath(new URL('../../packages/', import.meta.url));

export function linkVitePlugin(dir) {
  symlinkSync(join(packages, 'vite'), join(dir, 'node_modules/@antepodeum/linguini-vite'), 'junction');
}

// Resolve the adapter and the application against one copy of the host runtime.
export function installAdapter(dir, template, adapters) {
  const modules = join(dir, 'node_modules');
  mkdirSync(join(modules, '@antepodeum'), { recursive: true });
  for (const name of readdirSync(join(template, 'node_modules'))) {
    if (name.startsWith('.vite') || name === '@inlang' || name === '@antepodeum') continue;
    symlinkSync(join(template, 'node_modules', name), join(modules, name), 'junction');
  }
  for (const name of adapters) {
    const target = join(modules, '@antepodeum/linguini-' + name);
    for (const item of ['dist', 'package.json']) {
      cpSync(join(packages, name, item), join(target, item), { recursive: true });
    }
  }
}
