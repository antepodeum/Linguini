import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { linkComponent } from './vite-components.mjs';

export const fixture = file => readFileSync(new URL('./fixtures/' + file, import.meta.url), 'utf8');

function layout(code, host, mode) {
  if (host === 'vue') {
    return code.replace(/import .*paraglide\/runtime.*\n/, '')
      .replace(/\/\/ Paraglide messages[^]*?\n\}\);/, 'const locale = computed(() => route.meta.i18n.getSnapshot().locale);');
  }
  if (host === 'react' && mode === 'static') {
    return code.replace(/import .*paraglide\/runtime.*\n/, 'import { LocaleProvider, resolveLocale } from "../bindings";\n')
      .replace(/  const \{ locale = "en" \} = useParams\(\);[^]*?\n  setLocale.*\n/,
        '  const locale = resolveLocale(useParams().locale);\n')
      .replace(/      <Profiler [^]*?<\/Profiler>/, block =>
        '      <LocaleProvider value={locale}>\n' + block.replace(/^/gm, '  ') + '\n      </LocaleProvider>');
  }
  if (host === 'react') {
    return code.replace(/import .*paraglide\/runtime.*\n/, 'import { useLinguini } from "../bindings";\n')
      .replace('const { locale = "en" } = useParams();',
        'const { locale = "en" } = useParams<{ locale: import("../messages").Locale }>();')
      .replace(/  \/\/ Paraglide messages.*\n  setLocale.*\n/, `  const { locale: active, setLocale } = useLinguini();
  useEffect(() => { void setLocale(locale); }, [locale, setLocale]);
`)
      .replace('document.documentElement.lang = locale;', 'document.documentElement.lang = active;')
      .replace('}, [locale]);', '}, [active]);')
      .replace('key={locale}', 'key={active}');
  }
  return code.replace(/import .*paraglide\/runtime.*\n/, 'import { useLinguini } from "../bindings";\n')
    .replace('import { useParams } from "@solidjs/router";\n', '')
    .replace('const params = useParams<{ locale: string }>();', 'const current = useLinguini();')
    .replace(/    const loc = params.locale[^]*?setParaglideLocale.*\n/, '    document.documentElement.lang = current().locale;\n');
}

function wireRouter({ host, put, read }, mode) {
  if (host === 'react' && mode === 'static') return;
  if (host === 'vue') {
    const resolve = mode === 'component'
      ? `router.beforeResolve(async (to, from) => {
  const samePage = to.matched.at(-1) === from.matched.at(-1);
  to.meta.i18n = await pageStore(to.path, samePage ? from.meta.i18n?.session : undefined);
});`
      : `router.beforeResolve(async to => {
  to.meta.i18n = await pageStore(to.path);
});`;
    put('src/router/index.ts', 'import { pageStore } from "../client";\n' +
      'declare module "vue-router" { interface RouteMeta { i18n: Awaited<ReturnType<typeof pageStore>> } }\n' +
      read('src/router/index.ts').replace('export default router;', resolve + '\nexport default router;'));
    put('src/App.vue', `<script setup lang="ts">
import { useRoute } from "vue-router";
import { provideLinguini } from "./bindings";
const route = useRoute();
provideLinguini(() => route.meta.i18n);
</script>
` + (mode === 'component'
      ? read('src/App.vue').replace('<router-view />', '<Suspense><router-view /></Suspense>')
      : read('src/App.vue')));
    put('src/main.ts', read('src/main.ts').replace('createApp(App).use(router).mount("#app");',
      'const app = createApp(App).use(router);\nawait router.isReady();\napp.mount("#app");'));
  } else if (host === 'react' && mode === 'scoped-dynamic') {
    put('src/bindings.tsx', fixture('react-page.tsx'));
    put('src/main.tsx', 'import { prepareRoute } from "./bindings";\n' +
      read('src/main.tsx').replace('createRoot(document', 'await prepareRoute(location.pathname);\ncreateRoot(document'));
    put('src/App.tsx', 'import { RouteProvider } from "./bindings";\n' +
      read('src/App.tsx').replace('element={<Layout />}', 'element={<RouteProvider><Layout /></RouteProvider>}'));
  } else if (host === 'react') {
    put('src/main.tsx', `import { pageStore } from "./client";
import { LinguiniProvider } from "./bindings";
` + read('src/main.tsx')
      .replace('createRoot(document', 'const store = await pageStore(location.pathname);\ncreateRoot(document')
      .replace('<App />', '<LinguiniProvider store={store}><App /></LinguiniProvider>'));
  } else {
    const provider = fixture('solid-page.tsx');
    put('src/route-provider.tsx', mode === 'component' ? provider.replaceAll('pageStore', 'routeStore') : provider);
    put('src/App.tsx', 'import { RouteProvider } from "./route-provider";\n' +
      read('src/App.tsx').replace('<Router>', '<Router root={RouteProvider}>'));
  }
}

export function linkVite(app, keys, mode) {
  const {dir, host, put, read} = app;
  const title = host[0].toUpperCase() + host.slice(1);
  const scopedReact = host === 'react' && mode === 'scoped-dynamic';
  if (host === 'react' && mode === 'static') {
    put('src/bindings.ts', fixture('react-static.ts'));
  } else if (scopedReact) {
    put('src/client.ts', fixture('client.ts'));
  } else {
    const bindings = fixture('bindings.ts').replaceAll('HOST', title)
      .replace('ADAPTER', host).replace('PROVIDER', host === 'vue' ? 'provideLinguini' : 'LinguiniProvider');
    put('src/bindings.ts', mode === 'component'
      ? 'import { createPageSession } from "@antepodeum/linguini-web/catalog";\n' +
        bindings.replace('pageCatalog()', 'createPageSession(pageCatalog())')
      : bindings);
  }
  if (scopedReact) put('src/scope.ts', fixture('scope.ts'));
  const sources = new Map();
  for (const file of readdirSync(join(dir, 'src'), { recursive: true })) {
    if (!/\.(tsx|vue)$/.test(file)) continue;
    const filename = 'src/' + file;
    let code = read(filename);
    if (file.startsWith('components/Layout.')) code = layout(code, host, mode);
    else code = linkComponent(code, host, keys)
      .replace('from "../paraglide/runtime"', 'from "../messages"');
    if (scopedReact && file === 'components/Layout.tsx') {
      code = code.replace('import { Outlet, useParams }', 'import { Outlet }')
        .replace(/  const \{ locale = "en" \}[^]*?\[locale, setLocale\]\);/,
        '  const { locale: active } = useLinguini();');
    }
    if (scopedReact && file === 'components/LocaleSwitcher.tsx') {
      code = code.replace(/import .*from "react-router-dom";/, 'import { useLinguini } from "../bindings";')
        .replace(/  const \{ locale = "en" \}[^]*?useLocation\(\);/, '  const { locale, setLocale } = useLinguini();')
        .replace(/  const handleLocaleChange[^]*?\n  \};\n/, '')
        .replace('handleLocaleChange(e.target.value)', 'setLocale(e.target.value as typeof locale)');
    }
    if (scopedReact && code.includes('useLinguini()')) {
      const page = file.startsWith('components/MockBanner.') ? 'banner'
        : file.startsWith('pages/NotFound.') ? 'not_found' : file.match(/^components\/pages\/(\w+)\//)?.[1];
      if (page) {
        const scope = `{ l: Scope["${page}"] }`;
        code = code.replace(/import \{ useLinguini \} from "(.*)bindings";/,
          '$&\nimport type { Scope } from "$1scope";')
          .replace('useLinguini();', `useLinguini() as ${scope} & ReturnType<typeof useLinguini>;`);
      }
    }
    assert.doesNotMatch(code, /paraglide|\bm\["|\bm\.\w+\(/i, file);
    put(filename, code);
    sources.set(file, code);
  }
  wireRouter(app, mode);
  return sources;
}
