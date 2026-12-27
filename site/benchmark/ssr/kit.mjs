import assert from 'node:assert/strict';
import { cpSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { runCompiler } from '../../scripts/compiler.mjs';
import { catalogs, component } from '../svelte-source.mjs';
import { workload } from './workload.mjs';

const vite = 'node node_modules/vite/bin/vite.js';
const options = {
  host: 'sveltekit', framework: 'svelte', workspace: 'site', icon: 'lucide-svelte',
  dependencies: ['@sveltejs', 'vite', 'typescript'],
  adapters: ['web', 'svelte', 'sveltekit'],
  preview: vite + ' preview --host 127.0.0.1 --port 4173 --strictPort',
  build: vite + ' build',
};

function setup({ dir, template, put }) {
  const locales = catalogs(dir, template);
  put('linguini.toml', `[project]
name = "bloom"
default_locale = "en"
locales = ${JSON.stringify(locales)}
[paths]
schema = "linguini/schema"
locale = "linguini/locale"
[targets.ts]
out = "src/lib/generated"
[targets.ts.bundler]
sources = ["src"]
locale_loading = "dynamic"
`);
  put('src/lib/web.ts', `import { createWebRouting } from "@antepodeum/linguini-web";
import * as locale from "$linguini/locale.js";

export const policy = { routing: { localePrefix: "always" } } as const;
export const web = createWebRouting(locale, policy);
`);
  put('src/hooks.ts', `import { createReroute } from "@antepodeum/linguini-sveltekit";
import { web } from "$lib/web";
export const reroute = createReroute(web);
`);
  put('src/lib/server/locale.ts', `import { createServer } from "@antepodeum/linguini-sveltekit/server";
import { createWebLocaleI18n, pathLocale } from "@antepodeum/linguini-web";
import * as locale from "$linguini/locale.js";
import { policy } from "$lib/web";
export const { handle, load } = createServer(createWebLocaleI18n(locale, {
  ...policy, locale: { sources: [pathLocale()] },
}));
`);
  put('src/hooks.server.ts', 'export { handle } from "$lib/server/locale";\n');
  put('src/routes/+layout.server.ts', 'export { load } from "$lib/server/locale";\n');
  put('src/routes/+layout.ts', `import { createClientLoad } from "@antepodeum/linguini-sveltekit/load";
export const load = createClientLoad();
`);
  runCompiler(['build', '--svelte', '--svelte-host-module', '@antepodeum/linguini-sveltekit/client'],
    { cwd: dir, stdio: ['ignore', 'ignore', 'pipe'] });
}

function link(source, localized) {
  // The host router owns the path and the completed navigation updates the layout.
  return (localized ? component(source) : source)
    .replace('import { route } from "$lib/routerStore";', 'import { page } from "$app/state";')
    .replaceAll('$route.kind === "ok" ? $route.locale : "en"', 'page.url.pathname.split("/")[1]')
    .replaceAll('$route.kind === "ok" && $route.page', '(page.url.pathname.split("/")[2] ?? "")')
    .replace('import { get } from "svelte/store";', 'import { goto } from "$app/navigation";')
    .replace('import { navigate, pathname } from "$lib/routerStore";', 'import { page } from "$app/state";')
    .replaceAll('get(pathname)', 'page.url.pathname').replace('$pathname', 'page.url.pathname')
    .replace('    navigate(', '    void goto(')
    .replace(/\n      false,\n/, '\n')
    .replace('  import { getCurrentLocale } from "$linguini/svelte-locale.svelte.js";\n', '')
    .replace('if (getCurrentLocale() === locale) document', 'document');
}

for (const localized of [false, true]) {
  const app = workload(options, localized);
  const { dir, template, put, source } = app;
  const routes = localized ? 'src/routes' : 'src/routes/[locale]';
  for (const folder of ['lib/i18n', 'assets', 'styles.css', 'lib/performanceMeasure.ts', 'public']) {
    const path = folder === 'public' ? folder : 'src/' + folder;
    cpSync(join(template, path), join(dir, folder === 'public' ? 'static' : path), { recursive: true });
  }
  put('src/app.html', source('index.html')
    .replace('lang="en"', localized ? 'lang="%linguini.lang%"' : 'lang="%locale%"')
    .replace('</head>', '%sveltekit.head%\n  </head>')
    .replace(/<div id="app"><\/div>[^]*?<\/body>/, '<div id="app">%sveltekit.body%</div>\n  </body>'));
  put('svelte.config.js', localized
    ? 'import { linguiniAliases } from "@antepodeum/linguini-sveltekit/vite";\nexport default { kit: { alias: await linguiniAliases() } };\n'
    : 'export default {};\n');
  put('vite.config.ts', `import { sveltekit } from "@sveltejs/kit/vite";
import tailwind from "@tailwindcss/vite";
${localized ? 'import linguini from "@antepodeum/linguini-sveltekit/vite";' : ''}
export default {
  plugins: [tailwind(), ${localized ? 'linguini({ buildOnStart: false }), ' : ''}sveltekit()],
  resolve: { dedupe: ["svelte"] },
  ssr: { noExternal: ["lucide-svelte", "test-utils"] },
};
`);
  put('tsconfig.json', '{"extends":"./.svelte-kit/tsconfig.json","compilerOptions":{"moduleResolution":"bundler"}}');
  for (const folder of ['components', 'pages']) {
    for (const file of readdirSync(join(template, 'src', folder), { recursive: true })) {
      if (!file.endsWith('.svelte') || file === 'NotFound.svelte') continue;
      const path = 'src/' + folder + '/' + file;
      const code = link(source(path), localized);
      assert.doesNotMatch(code, /from "[^"]*(?:paraglide|routerStore)/, path);
      put(path, code);
      if (folder === 'pages') {
        const slug = file === 'Home.svelte' ? '' : file.split('.')[0].toLowerCase();
        const prefix = '../'.repeat((localized ? 1 : 2) + Number(Boolean(slug)));
        put(join(routes, slug, '+page.svelte'), `<script>
  import Page from "${prefix}pages/${file}";
</script>
<Page />
`);
      }
    }
  }
  put('src/routes/+layout.svelte', `<script>
  import "../styles.css";
  import { page } from "$app/state";
  import Layout from "../components/Layout.svelte";
  let { children } = $props();
</script>
<Layout locale={page.url.pathname.split("/")[1]}>{@render children()}</Layout>
`);
  if (localized) setup(app);
  else put('src/hooks.server.ts', `export const handle = ({ event, resolve }) => resolve(event, {
  transformPageChunk: ({ html }) => html.replace("%locale%", event.params.locale),
});
`);
}
