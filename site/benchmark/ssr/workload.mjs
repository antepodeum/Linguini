import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { pages } from '../catalog.mjs';

const root = fileURLToPath(new URL('../../../', import.meta.url));
const apps = join(process.env.BLOOM, 'apps-benchmark');
const read = path => readFileSync(path, 'utf8');

export function workload({ host, framework, workspace, dependencies: tools, adapters, icon, preview, build }, localized) {
  const name = host + (localized ? '-linguini' : '-base-app');
  const dir = join(apps, name);
  const template = join(apps, 'vite-' + framework + (localized ? '-static/paraglide-js-app' : '-base-app'));
  const runtime = join(root, workspace);
  const source = file => read(join(template, file));
  const put = (file, data) => {
    const path = join(dir, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, data);
  };

  mkdirSync(dir);
  function link(path, dep) {
    const target = join(dir, 'node_modules', dep);
    mkdirSync(dirname(target), { recursive: true });
    symlinkSync(path, target, 'junction');
  }
  for (const dep of [framework, ...tools]) link(join(runtime, 'node_modules', dep), dep);
  for (const dep of ['tailwindcss', '@tailwindcss', icon, 'test-utils', '@playwright']) {
    link(join(template, 'node_modules', dep), dep);
  }
  if (localized) {
    for (const name of adapters) {
      const dep = '@antepodeum/linguini-' + name;
      link(workspace === 'packages/' + name ? runtime : join(runtime, 'node_modules', dep), dep);
    }
  }

  const pkg = JSON.parse(source('package.json'));
  const scripts = { build, 'test:ssr': 'node node_modules/@playwright/test/cli.js test ssr.test.ts' };
  put('ssr.test.ts', read(new URL('./check.ts', import.meta.url)).replace('PAGES', JSON.stringify(pages)));
  for (const probe of ['pages', 'rendering', 'reactivity', 'content']) {
    const file = (probe === 'content' ? 'content-consistency' : probe) + '.test.ts';
    const test = source(file)
      .replace('registerContentConsistencyTest(test, expect, pkg.name);',
        'registerContentConsistencyTest(test, expect, pkg.name, { framework: "vite-' + framework + '" });')
      .replace(/benchmarkCategory: "[^"]+"/, 'benchmarkCategory: "' + host + '"');
    if (probe === 'content') assert.ok(test.includes('framework: "vite-' + framework + '"'));
    put(file, test);
    scripts['test:' + probe] = 'node node_modules/@playwright/test/cli.js test ' + file;
  }
  const config = source('playwright.config.ts')
    .replaceAll('localhost:4173', '127.0.0.1:4173')
    .replace('url: "http://127.0.0.1:4173"', 'url: "http://127.0.0.1:4173/en"')
    .replace('webServer: {', 'webServer: {\n    env: { HOST: "127.0.0.1", PORT: "4173" },')
    .replace(/command:\s*"[^"]*preview[^"]*"/, 'command: ' + JSON.stringify(preview));
  assert.ok(config.includes(preview));
  put('playwright.config.ts', config);
  const version = dependency => JSON.parse(read(join(dir, 'node_modules', dependency, 'package.json'))).version;
  const dependencies = Object.fromEntries([framework, host === 'sveltekit' ? '@sveltejs/kit' : host,
    ...(localized ? adapters.map(item => '@antepodeum/linguini-' + item) : []),
  ].map(dep => [dep, version(dep)]));
  put('package.json', JSON.stringify({ name, type: pkg.type, private: true, scripts, dependencies }, null, 2));
  return { dir, localized, template, put, source };
}
