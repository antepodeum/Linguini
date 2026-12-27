export function probes({host, put, read}, mode) {
  const example = `const catalog = {baseLocale: "en", createLinguini: () => ({ home: "Home" })};`;
  if (host === 'svelte') {
    put('scripts/EmptyComponent.svelte', `<script lang="ts">
  import { createSvelteLinguini } from "@antepodeum/linguini-svelte";
  ${example}
  const { provideLinguini } = createSvelteLinguini(catalog);
  const current = provideLinguini();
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
