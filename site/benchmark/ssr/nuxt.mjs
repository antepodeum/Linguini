import assert from 'node:assert/strict';
import { cpSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { catalogSource, compileCatalogs, readCatalogs, scopeKeys } from '../catalog.mjs';
import { fixture } from '../vite-app.mjs';
import { linkComponent } from '../vite-components.mjs';
import { workload } from './workload.mjs';

const options = {
  host: 'nuxt', framework: 'vue', workspace: 'packages/nuxt', icon: 'lucide-vue-next',
  dependencies: ['nuxt', '@nuxt', 'typescript'],
  adapters: ['nuxt', 'vue', 'web'],
  preview: 'node .output/server/index.mjs',
  build: 'node node_modules/nuxt/bin/nuxt.mjs build',
};

async function setup({ dir, put }, catalogs, sources) {
  const groups = scopeKeys(catalogs.keys, sources);
  delete groups.not_found;
  await compileCatalogs(dir, catalogs, groups);
  for (const [file, content] of catalogSource(Object.keys(catalogs.inputs), Object.keys(groups), 'scoped-dynamic')) {
    put('app/' + file, content);
  }
  put('app/client.ts', fixture('client.ts'));
  put('app/i18n.ts', `import { createNuxtLinguini } from "@antepodeum/linguini-nuxt";
import { pageCatalog } from "./client";
import { pageKey } from "./messages";

export const { plugin, useLinguini } = createNuxtLinguini(pageCatalog("home"), {
  source: path => pageCatalog(pageKey(path)),
});
`);
}

function link(file, source, catalogs) {
  let code = source.replace(/import (.*) from "vue-router";/, 'import $1 from "nuxt/app";')
    .replace('watch(mode,', 'if (import.meta.client) watch(mode,');
  if (file === 'Layout.vue') {
    code = code.replace('<router-view />', '<slot />')
      .replace('watch(\n', 'if (import.meta.client) watch(\n')
      .replace(/import .*paraglide\/runtime.*\n/, '')
      .replace(/\/\/ Paraglide messages[^]*?\n\}\);/, 'const locale = computed(() => route.params.locale);');
  } else if (file === 'LocaleSwitcher.vue' && catalogs) {
    code = code.replace(/const router = useRouter\(\);/, 'const current = useLinguini();')
      .replace(/const handleLocaleChange[^]*?\n\};/, 'const handleLocaleChange = current.value.setLocale;')
      .replace('useRoute, useRouter', 'useRoute');
  } else if (catalogs) {
    code = linkComponent(code, 'vue', catalogs.keys).replace(/import \{ useLinguini \} from ".*";\n/, '');
  }
  assert.doesNotMatch(code, /from "[^"]*(?:paraglide|vue-router)/, file);
  return code;
}

for (const localized of [false, true]) {
  const app = workload(options, localized);
  const { dir, template, put, source } = app;
  const catalogs = localized ? readCatalogs(join(template, 'locales')) : null;
  const sources = new Map();
  for (const folder of ['hooks', 'i18n', 'style.css']) {
    cpSync(join(template, 'src', folder), join(dir, 'app', folder), { recursive: true });
  }
  cpSync(join(template, 'public'), join(dir, 'public'), { recursive: true });
  for (const file of readdirSync(join(template, 'src/components'), { recursive: true })) {
    if (!file.endsWith('.vue')) continue;
    const code = link(file, source('src/components/' + file), catalogs);
    put('app/components/' + file, code);
    sources.set('components/' + file, code);
  }
  for (const file of readdirSync(join(template, 'src/pages'))) {
    if (!file.endsWith('.vue') || file === 'NotFound.vue') continue;
    const name = file === 'Home.vue' ? 'index' : file.split('.')[0].toLowerCase();
    const code = source('src/pages/' + file).replaceAll('../components/', '../../components/');
    put('app/pages/[locale]/' + name + '.vue', code);
    sources.set('pages/' + file, code);
  }

  const theme = source('index.html').match(/<script>([^]*?)<\/script>/)[1];
  assert.match(theme, /hydration_start/);
  put('nuxt.config.ts', `import tailwind from "@tailwindcss/vite";

export default defineNuxtConfig({
  compatibilityDate: "2026-01-01",
  devtools: { enabled: false },
  modules: ${JSON.stringify(localized ? ['@antepodeum/linguini-nuxt/module'] : [])},
  css: ["~/style.css"],
  app: { head: {
    title: "i18n Benchmark",
    script: [{ innerHTML: ${JSON.stringify(theme)} }],
  } },
  vite: { plugins: [tailwind()], resolve: { dedupe: ["vue"] } },
  build: { transpile: ["test-utils", "lucide-vue-next"] },
});
`);
  put('app/app.vue', `<script setup lang="ts">
import Layout from "./components/Layout.vue";
${localized ? '' : 'const route = useRoute();\nuseHead(() => ({ htmlAttrs: { lang: route.params.locale } }));'}
</script>
<template>
  <Layout><NuxtPage /></Layout>
</template>
`);
  if (localized) await setup(app, catalogs, sources);
}
