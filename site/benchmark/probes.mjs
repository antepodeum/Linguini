export function probes({host, put, read}) {
  const example = `const catalog = {baseLocale: "en", createLinguini: () => ({ home: "Home" })};`;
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
export default function Wrapper(props) {
  return <LinguiniProvider store={store}>{props.children}</LinguiniProvider>;
}`);
  if (host === 'react') {
    put('scripts/LibWrapper.tsx', 'export default function Wrapper({ children }) { return <>{children}</>; }');
  } else {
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
