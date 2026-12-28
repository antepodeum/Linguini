import assert from 'node:assert/strict';

// Count the same lazy catalog reader in the library probe as in the components.
export function includePageReader({ host, read, put }) {
  const file = 'scripts/EmptyComponent.tsx';
  const page = `{
  baseLocale: "en",
  sources: { en: async () => ({ default: { home: "Home" } }) },
}`;
  const layout = `import { createLayoutCatalog } from "@antepodeum/linguini-web/catalog";
const catalog = createLayoutCatalog({ baseLocale: "en", locales: ["en"] as const });
const title = catalog.include(${page});
await catalog.prepareLinguini("en");`;
  if (host === 'vue') {
    put('scripts/EmptyComponent.vue', `<script setup lang="ts">
import { onScopeDispose } from "vue";
import { createVueLinguini } from "@antepodeum/linguini-vue";
import { createPageCatalog, createPageSession } from "@antepodeum/linguini-web/catalog";
${layout}
const { provideLinguini } = createVueLinguini(createPageSession(catalog));
const current = provideLinguini();
const page = createPageCatalog(${page});
onScopeDispose(current.value.l.mount(page.prepareLinguini));
const messages = await page.prepareLinguini(current.value.locale);
</script>
<template>{{ title(current.locale).home }}{{ messages.home }}</template>`);
    return;
  }
  if (host === 'react') {
    put(file, `import { createReactLinguini } from "@antepodeum/linguini-react";
import { createMountedPageHook } from "@antepodeum/linguini-react/router";
import { createPageSession } from "@antepodeum/linguini-web/catalog";
${layout}
const { LinguiniProvider, useLinguini } = createReactLinguini(createPageSession(catalog));
const useMessages = createMountedPageHook(${page});
function Example() {
  const current = useLinguini();
  return <>{title(current.locale).home}{useMessages(current).home}</>;
}
export default function EmptyComponent() {
  return <LinguiniProvider><Example /></LinguiniProvider>;
}`);
    return;
  }
  const source = read(file);
  if (host === 'solid') {
    const probe = source.replace(/const catalog = .*;/, layout)
      .replace('createSolidLinguini(catalog)', 'createSolidLinguini(createPageSession(catalog))')
      .replace('function Example() {', `import { Show } from "solid-js";
import { createPageResource } from "@antepodeum/linguini-solid";
import { createPageCatalog, createPageSession } from "@antepodeum/linguini-web/catalog";
const page = createPageCatalog(${page});
function Example() {`)
      .replace('return <>{current().l.home}</>;', `const messages = createPageResource(current, page);
  return <>{title(current().locale).home}<Show when={messages()} keyed>{ready => ready.home}</Show></>;`);
    assert.match(probe, /createPageResource\(current, page\)/);
    put(file, probe);
    return;
  }
  if (source.includes('createTanStackLinguini')) {
    const probe = source.replace('const { LinguiniProvider, useLinguini } = createTanStackLinguini(catalog);',
      `import { withPageNavigation } from "@antepodeum/linguini-react/router";
const { LinguiniProvider, createPageHook } = withPageNavigation(createTanStackLinguini(catalog));
const useMessages = createPageHook(${page});`)
      .replace('useLinguini().l.home', 'useMessages().home');
    assert.match(probe, /withPageNavigation\(createTanStackLinguini/);
    put(file, probe);
    return;
  }
  const probe = source.replace('function Example() {', `import { createPageHook } from "@antepodeum/linguini-react/router";
const useMessages = createPageHook(${page});
function Example() {`)
    .replace('useLinguini().l.home', 'useMessages(useLinguini().locale).home');
  assert.match(probe, /useMessages\(.*\.locale\)/);
  put(file, probe);
}

export function probes({host, put, read}, mode) {
  const example = `const catalog = {baseLocale: "en" as const, createLinguini: () => ({ home: "Home" })};`;
  if (host === 'svelte') {
    put('scripts/router.ts', `import { writable } from "svelte/store";
import { createRouteLinguini } from "@antepodeum/linguini-svelte";
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
const path = writable("en");
export const catalog = createPageCatalog({
  baseLocale: "en", sources: { en: async () => ({ default: { home: "Home" } }) },
});
export const { store } = await createRouteLinguini(path, {
  resolve: route => ({ route, locale: "en" as const, catalog }),
  navigate: (_, locale) => path.set(locale),
});`);
    put('scripts/EmptyComponent.svelte', `<script lang="ts">
  import { createSvelteLinguini } from "@antepodeum/linguini-svelte";
  import { catalog, store } from "./router";
  const { provideLinguini } = createSvelteLinguini(catalog);
  const current = provideLinguini(store());
</script>
{current.l.home}
`);
    return;
  }
  if (host === 'vue') {
    put('scripts/Wrapper.vue', `<script setup lang="ts">
import { provideLinguini } from "../src/bindings";
import { pageStore } from "../src/client";
provideLinguini(await pageStore(location.pathname));
</script>
<template><slot /></template>`);
    put('scripts/EmptyComponent.vue', `<script setup lang="ts">
import { createVueLinguini } from "@antepodeum/linguini-vue";
${example}
const {provideLinguini} = createVueLinguini(catalog);
const current = provideLinguini();
</script>
<template>{{ current.l.home }}</template>`);
    return;
  }
  if (host === 'react') {
    put('scripts/LibWrapper.tsx', 'export default function Wrapper({ children }: React.PropsWithChildren) { return <>{children}</>; }');
    if (mode === 'static') {
      put('scripts/Wrapper.tsx', `import { LocaleProvider, resolveLocale } from "../src/bindings";
export default function Wrapper({ children }: React.PropsWithChildren) {
  return <LocaleProvider value={resolveLocale(location.pathname.split("/")[1])}>{children}</LocaleProvider>;
}`);
      put('scripts/EmptyComponent.tsx', `import { createLocaleContext } from "@antepodeum/linguini-react";
const { LocaleProvider, resolveLocale, useLocale } = createLocaleContext({
  baseLocale: "en", isLocale: (value): value is "en" => value === "en",
});
const messages = { en: { home: "Home" } };
function Example() {
  return <>{messages[useLocale()].home}</>;
}
export default function EmptyComponent() {
  return <LocaleProvider value={resolveLocale(location.pathname.split("/")[1])}><Example /></LocaleProvider>;
}`);
      return;
    }
    if (mode === 'scoped-dynamic') {
      put('scripts/Wrapper.tsx', `import { BrowserRouter } from "react-router-dom";
import { prepareRoute, RouteProvider } from "../src/bindings";
await prepareRoute(location.pathname);
export default function Wrapper({ children }: React.PropsWithChildren) {
  return <BrowserRouter><RouteProvider>{children}</RouteProvider></BrowserRouter>;
}`);
      put('scripts/EmptyComponent.tsx', `import { createRouterLinguini } from "@antepodeum/linguini-react/router";
${example}
const { LinguiniProvider, useLinguini } = createRouterLinguini({ ...catalog, locales: ["en"] });
function Example() {
  return <>{useLinguini().l.home}</>;
}
export default function EmptyComponent() {
  return <LinguiniProvider locale="en" setLocale={() => {}}><Example /></LinguiniProvider>;
}`);
      return;
    }
  }
  const fn = host === 'react' ? 'createReactLinguini' : 'createSolidLinguini';
  put('scripts/EmptyComponent.tsx', `import { ${fn} } from "@antepodeum/linguini-${host}";
${example}
const { LinguiniProvider, useLinguini } = ${fn}(catalog);
function Example() {
  const current = useLinguini();
  return <>{current${host === 'solid' ? '()' : ''}.l.home}</>;
}
export default function EmptyComponent() {
  return <LinguiniProvider><Example /></LinguiniProvider>;
}`);
  put('scripts/Wrapper.tsx', `import { LinguiniProvider } from "../src/bindings";
import { pageStore } from "../src/client";
const store = await pageStore(location.pathname);
export default function Wrapper(props: ${host === 'solid' ? 'import("solid-js").ParentProps' : 'React.PropsWithChildren'}) {
  return <LinguiniProvider store={store}>{props.children}</LinguiniProvider>;
}`);
  if (host === 'solid') {
    const script = 'scripts/measure-components.ts';
    put(script, read(script).replace('  additionalExternalPackages:', `  wrapperTemplate: component => \`
    import Component from '\${component}';
    import Wrapper from '\${import.meta.dir}/Wrapper.tsx';
    export default function Wrapped() {
      return <Wrapper><Component /></Wrapper>;
    }
  \`,
  additionalExternalPackages:`));
  }
}
