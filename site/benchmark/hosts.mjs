import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

export const hosts = {
  svelte: ['vite-svelte', 'svelte'],
  'svelte-page': ['vite-svelte', 'svelte'],
  react: ['vite-react', 'react'],
  'react-page': ['vite-react', 'react'],
  vue: ['vite-vue', 'vue'],
  solid: ['vite-solid', 'solid-js'],
  nextjs: ['nextjs', 'next'],
  tanstack: ['tanstack-start-react', '@tanstack/react-start'],
};

export const modes = ['static', 'dynamic', 'scoped-static', 'scoped-dynamic'];

// The pinned React and Svelte comparison has no route-scoped peers. Keep the extra
// experiment independent even if both sets of apps share a checkout.
export function modesFor(host) {
  if (host === 'react-page' || host === 'svelte-page') return ['scoped-dynamic'];
  if (host === 'react' || host === 'svelte') return ['static', 'dynamic'];
  return modes;
}

// Bloom derives its library IDs from package names. Keep the same IDs for
// failed builds, where no summary exists and the folder can have another name.
export function libraryId(host, mode, name) {
  const [framework] = hosts[host];
  const vite = framework.startsWith('vite-');
  const prefix = vite ? framework + '-' : host + '-' + mode + '-';
  const suffix = vite ? '-' + mode : '-app';
  assert.ok(name.startsWith(prefix) && name.endsWith(suffix), name);
  const id = name.slice(prefix.length, -suffix.length).replace(/^intlayer-compat-/, '@intlayer/');
  return id === 'i18n' && ['svelte', 'vue'].includes(host) ? host + '-i18n' : id;
}

// Discover applications from the pinned workspace, including apps that failed
// before creating a results directory. A missing measurement must remain visible.
export function applications(host) {
  assert.ok(Object.hasOwn(hosts, host), host);
  const [framework] = hosts[host];
  const root = join(process.env.BLOOM, 'apps-benchmark');
  const inventory = [];
  function add(mode, path) {
    const { name } = JSON.parse(readFileSync(join(root, path, 'package.json')));
    inventory.push({ mode, name, path });
  }
  add('base', framework + '-base-app');
  for (const mode of modesFor(host)) {
    const dir = framework + '-' + mode;
    if (!existsSync(join(root, dir))) continue;
    for (const app of readdirSync(join(root, dir)).sort()) {
      if (app.endsWith('-app')) add(mode, dir + '/' + app);
    }
  }
  assert.equal(new Set(inventory.map(app => app.name)).size, inventory.length);
  return inventory;
}
