import { linkTanStack } from './tanstack-app.mjs';
import { linkNext } from './next-app.mjs';
import { probes } from './probes.mjs';
import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { catalogSource, compileCatalogs, identifier, pages, readCatalogs } from './catalog.mjs';
import { installAdapter } from './workspace.mjs';
import { linkVite } from './vite-app.mjs';
import { modesFor } from './hosts.mjs';

const root = join(process.env.BLOOM, 'apps-benchmark');
const version = JSON.parse(readFileSync(new URL('../../packages/web/package.json', import.meta.url))).version;

function scopeKeys(keys, sources) {
  const groups = {};
  for (const page of [...pages, 'not_found']) {
    const used = new Set();
    const usesBanner = [...sources].some(([file, code]) =>
      file.startsWith('components/pages/' + page + '/') && code.includes('<MockBanner'));
    for (const [file, code] of sources) {
      if (file.startsWith('components/pages/') && !file.startsWith('components/pages/' + page + '/')) continue;
      if (file.startsWith('pages/NotFound') && page !== 'not_found') continue;
      if (file.startsWith('components/MockBanner') && !usesBanner) continue;
      for (const match of code.matchAll(/\bl\.(\w+)/g)) used.add(match[1]);
      if (code.includes('faq_list_q${i}')) {
        for (let i = 1; i <= 8; i++) for (const k of ['q', 'a']) used.add('faq_list_' + k + i);
      }
    }
    groups[page] = keys.filter(key => used.has(identifier(key)));
    assert.ok(groups[page].length > 0 && groups[page].length < keys.length, page);
  }
  return groups;
}

function copyApp(framework, mode, templateName, adapters) {
  const template = join(root, framework + '-static', templateName);
  const dir = join(root, framework + '-' + mode, 'linguini-app');
  mkdirSync(dir);
  const read = path => readFileSync(join(dir, path), 'utf8');
  const put = (path, code) => writeFileSync(join(dir, path), code);
  const pkg = JSON.parse(readFileSync(join(template, 'package.json')));
  const name = framework.startsWith('vite-')
    ? framework + '-linguini-' + mode
    : framework.split('-')[0] + '-' + mode + '-linguini-app';
  for (const file of ['src', 'app', 'components', 'hooks', 'i18n', 'next.config.ts', 'postcss.config.mjs', 'scripts', 'public', 'index.html', 'vite.config.ts', 'playwright.config.ts',
    'tsconfig.json', 'tsconfig.node.json', 'tsconfig.app.json', 'content-consistency.test.ts',
    'pages.test.ts', 'reactivity.test.ts', 'rendering.test.ts']) {
    if (!existsSync(join(template, file))) continue;
    cpSync(join(template, file), join(dir, file), {
      recursive: true,
      filter: path => !path.includes('.wrapper.') && path !== join(template, 'src/paraglide'),
    });
  }
  for (const file of ['pages.test.ts', 'reactivity.test.ts', 'rendering.test.ts',
    'scripts/measure-components.ts', 'scripts/measure-lib-size.ts']) {
    put(file, read(file).replaceAll(framework + '-static', framework + '-' + mode));
  }
  if (existsSync(join(dir, 'vite.config.ts'))) put('vite.config.ts', read('vite.config.ts').replaceAll(pkg.name, name)
    .replace(/import .*from "@inlang\/[^"]+";\n/g, '')
    .replace(/    paraglideVitePlugin\(\{[^]*?\}\),\n/, ''));
  pkg.name = name;
  delete pkg.scripts['compile:paraglide'];
  delete pkg.scripts.extract;
  pkg.scripts.build = pkg.scripts.build.split(' && ').at(-1);
  for (const dependencies of [pkg.dependencies, pkg.devDependencies]) {
    for (const key of Object.keys(dependencies)) if (key.startsWith('@inlang/')) delete dependencies[key];
  }
  for (const adapter of adapters) pkg.dependencies['@antepodeum/linguini-' + adapter] = version;
  put('package.json', JSON.stringify(pkg, null, 2));
  installAdapter(dir, template, adapters);
  return { dir, template, read, put, host: framework.slice(5) };
}

const targets = {
  'vite-react': ['paraglide-app', ['web', 'react'], linkVite],
  'vite-solid': ['paraglide-js-app', ['web', 'solid'], linkVite],
  'vite-vue': ['paraglide-js-app', ['web', 'vue'], linkVite],
  nextjs: ['paraglide-next-app', ['web', 'react', 'next'], linkNext],
  'tanstack-start-react': ['paraglide-app', ['web', 'react', 'tanstack-start'], linkTanStack],
};

for (const target of process.argv.slice(2)) {
  const framework = target === 'react-page' ? 'vite-react' : target;
  assert.ok(Object.hasOwn(targets, framework), framework);
  const [template, adapters, link] = targets[framework];
  for (const mode of modesFor(target.replace(/^vite-/, ''))) {
    if (target === 'react-page') mkdirSync(join(root, framework + '-' + mode), { recursive: true });
    if (!existsSync(join(root, framework + '-' + mode))) continue;
    const app = copyApp(framework, mode, template, adapters);
    const catalogs = readCatalogs(join(app.template, adapters.includes('react') ? 'messages' : 'locales'));
    const sources = link(app, catalogs.keys, mode);
    const groups = mode.startsWith('scoped-') ? scopeKeys(catalogs.keys, sources) : {main: catalogs.keys};
    await compileCatalogs(app.dir, catalogs, groups);
    for (const [path, code] of catalogSource(Object.keys(catalogs.inputs), Object.keys(groups), mode)) {
      app.put((link === linkNext ? 'i18n/' : 'src/') + path, code);
    }
    if (link === linkVite) probes(app, mode);
    console.log(framework, mode, Object.values(groups).map(keys => keys.length));
  }
}
