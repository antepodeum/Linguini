import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runPnpm } from './pnpm-command.mjs';

const root = fileURLToPath(new URL('../', import.meta.url));
const read = file => JSON.parse(readFileSync(file, 'utf8'));
const manifest = name => read(join(root, name, 'package.json'));

function pnpm(args, cwd) {
  const result = runPnpm(args, cwd);
  assert.equal(result.status, 0, result.stderr + result.stdout);
  return result.stdout.trim();
}

const consumer = mkdtempSync(join(tmpdir(), 'linguini-adapters-'));
try {
  const overrides = {};
  const store = pnpm(['store', 'path'], join(root, 'nuxt'));
  for (const name of ['project', 'web', 'vite', 'svelte', 'react', 'solid', 'vue', 'next', 'tanstack-start', 'nuxt']) {
    const archive = join(consumer, name + '.tgz');
    pnpm(['pack', '--out', archive], join(root, name));
    overrides[manifest(name).name] = 'file:./' + name + '.tgz';
  }
  const { react, 'react-dom': dom, ...reactTools } = manifest('react').devDependencies;
  const { nuxt, vue, 'vue-tsc': vueTsc, '@playwright/test': playwright } = manifest('nuxt').devDependencies;
  const dependencies = {
    ...overrides, ...reactTools, react, 'react-dom': dom, vue, nuxt, 'vue-tsc': vueTsc,
    '@playwright/test': playwright,
    svelte: manifest('svelte').devDependencies.svelte,
    '@sveltejs/vite-plugin-svelte': '7.1.2',
    'svelte-check': '4.4.8',
    'solid-js': manifest('solid').devDependencies['solid-js'],
    next: manifest('next').devDependencies.next,
    '@tanstack/react-router': manifest('tanstack-start').devDependencies['@tanstack/react-router'],
    '@tanstack/react-start': '1.170.0',
    '@vitejs/plugin-react': '6.3.1',
    'vite-plugin-solid': '2.11.17',
    vite: '8.4.1',
  };
  writeFileSync(join(consumer, 'package.json'), JSON.stringify({ private: true, type: 'module', dependencies }));
  writeFileSync(join(consumer, 'pnpm-workspace.yaml'), 'overrides:\n' +
    Object.entries(overrides).map(([name, value]) => `  '${name}': ${JSON.stringify(value)}`).join('\n') + '\n');
  pnpm(['install', '--prefer-offline', '--ignore-scripts', '--store-dir', store], consumer);

  for (const name of Object.keys(overrides)) {
    const dir = join(consumer, 'node_modules', name);
    const pkg = read(join(dir, 'package.json'));
    assert.equal(pkg.name, name);
    for (const entry of Object.values(pkg.exports ?? {})) {
      if (typeof entry === 'string') continue;
      for (const file of [entry.types, entry.default].filter(Boolean)) {
        assert.ok(existsSync(join(dir, file)), name + ': missing ' + file);
      }
    }
  }

  execFileSync(process.execPath, ['--test', '--test-concurrency=1', 'tests/support/providers.mjs', 'tests/support/routers.mjs'], {
    cwd: join(root, '..'), stdio: 'inherit', env: { ...process.env, LINGUINI_CONSUMER: consumer },
  });
} finally {
  rmSync(consumer, { recursive: true, force: true });
}
