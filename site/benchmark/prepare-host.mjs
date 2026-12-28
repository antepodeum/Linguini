import { componentCatalogs, layoutCatalogs } from './component-catalogs.mjs';
import { linkTanStack } from './tanstack-app.mjs';
import { linkNext } from './next-app.mjs';
import { includePageReader, probes } from './probes.mjs';
import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { catalogSource, compileCatalogs, readCatalogs, scopeKeys } from './catalog.mjs';
import { installAdapter, linkVitePlugin } from './workspace.mjs';
import { fixture, linkVite } from './vite-app.mjs';
import { modesFor } from './hosts.mjs';

const root = join(process.env.BLOOM, 'apps-benchmark');
const version = JSON.parse(readFileSync(new URL('../../packages/web/package.json', import.meta.url))).version;

function preloadLayout({ dir, read, put }, pkg) {
  const plugin = '@antepodeum/linguini-vite';
  linkVitePlugin(dir);
  pkg.devDependencies[plugin] = version;
  const vite = read('vite.config.ts');
  assert.match(vite, /  plugins: \[/);
  put('vite.config.ts', `import linguini from "${plugin}";\n` +
    vite.replace('  plugins: [', `  plugins: [
    linguini({
      buildOnStart: false,
      preloadLocale: { from: "path", catalogs: ${JSON.stringify(layoutCatalogs)} },
    }),`));
}

function copyApp(framework, mode, templateName, adapters, preload) {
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
  if (framework === 'vite-vue' || (framework === 'vite-react' && mode === 'dynamic')) {
    put('navigation.test.ts', fixture(framework.slice('vite-'.length) + '-navigation.test.ts'));
    pkg.scripts['test:content'] += ' navigation.test.ts';
  }
  for (const dependencies of [pkg.dependencies, pkg.devDependencies]) {
    for (const key of Object.keys(dependencies)) if (key.startsWith('@inlang/')) delete dependencies[key];
  }
  for (const adapter of adapters) pkg.dependencies['@antepodeum/linguini-' + adapter] = version;
  installAdapter(dir, template, adapters);
  if (preload) preloadLayout({ dir, read, put }, pkg);
  put('package.json', JSON.stringify(pkg, null, 2));
  return { dir, template, read, put, host: framework.slice(5) };
}

const targets = {
  'vite-react': ['paraglide-app', ['web', 'react'], linkVite],
  'vite-solid': ['paraglide-js-app', ['web', 'solid'], linkVite],
  'vite-vue': ['paraglide-js-app', ['web', 'vue'], linkVite],
  nextjs: ['paraglide-next-app', ['web', 'react', 'next'], linkNext],
  'tanstack-start-react': ['paraglide-app', ['web', 'react', 'tanstack-start'], linkTanStack],
};

export async function prepareHost(target, modes = modesFor(target.replace(/^vite-/, '')), { clientCatalogs = false } = {}) {
  const framework = target === 'react-page' ? 'vite-react' : target;
  assert.ok(Object.hasOwn(targets, framework), framework);
  const [template, adapters, link] = targets[framework];
  for (const mode of modes) {
    if (target === 'react-page') mkdirSync(join(root, framework + '-' + mode), { recursive: true });
    if (!existsSync(join(root, framework + '-' + mode))) continue;
    const eager = mode === 'static' || mode === 'scoped-static';
    const route = target === 'react-page';
    const app = copyApp(framework, mode, template, adapters, link === linkVite && !eager && !route);
    const catalogs = readCatalogs(join(app.template, adapters.includes('react') ? 'messages' : 'locales'));
    const server = link !== linkVite && (eager || !clientCatalogs);
    const delivery = server ? 'server' : eager ? 'static' : 'component';
    const sources = link(app, catalogs.keys, route ? mode : delivery);
    const groups = route
      ? scopeKeys(catalogs.keys, sources)
      : componentCatalogs(app, catalogs.keys, sources, target, {
        scoped: mode.startsWith('scoped-'), dynamic: !eager, server,
      });
    await compileCatalogs(app.dir, catalogs, groups);
    if (route) {
      for (const [path, code] of catalogSource(Object.keys(catalogs.inputs), Object.keys(groups), mode)) {
        app.put('src/' + path, code);
      }
    }
    if (link === linkVite) probes(app, mode);
    if (!route && !eager && !server) includePageReader(app);
    console.log(framework, mode, Object.values(groups).map(keys => keys.length));
  }
}

if (import.meta.main) {
  for (const target of process.argv.slice(2)) await prepareHost(target);
}
