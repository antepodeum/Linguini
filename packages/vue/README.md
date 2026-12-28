# @antepodeum/linguini-vue

Use a generated Linguini catalog in Vue 3.5. Create the bindings once.

```ts
// i18n.ts
import { createVueLinguini } from "@antepodeum/linguini-vue";
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import main from "./generated/catalogs/main.js";

export const catalog = createPageCatalog(main);

export const { provideLinguini, useLinguini } = createVueLinguini(catalog);
```

Before mounting or hydrating, call `await catalog.prepareLinguini(locale)` with
the locale selected by your router. Call `provideLinguini(locale)` in the
root component’s setup. Descendants receive
a shallow ref with the current locale, typed messages and locale setter.

```vue
<script setup lang="ts">
import { useLinguini } from "./i18n";
const i18n = useLinguini();
</script>

<template>
  <button @click="i18n.setLocale('fr')">{{ i18n.l.main.greet("Ada") }}</button>
</template>
```

For SSR, await `catalog.prepareLinguini(locale)` per request and before
hydration, then call `provideLinguini(locale)`. A ref or getter can select
an already prepared route locale. You can also supply a request-local store
from a [route-specific catalog](../web/README.md#route-specific-catalogs).

## Lazy components

For a layout shared across routes, pass `createPageSession(layout)` to
`createVueLinguini` once per app or SSR request. Prepare the layout before
rendering. In a component under `<Suspense>`, load its own catalog in setup.

```vue
<script setup lang="ts">
import { usePageMessages } from "@antepodeum/linguini-vue";
import { useLinguini } from "./i18n";
import { checkout } from "./catalogs";

const messages = await usePageMessages(useLinguini(), checkout);
</script>

<template>{{ messages.checkout.title }}</template>
```

Create `checkout` once with `createPageCatalog`. While the component is mounted,
locale changes prepare its messages alongside the layout. Use `messages.value`
inside computed properties. Vue unwraps the ref in templates.

## Fixed-locale Vite builds

```ts
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import linguini from "@antepodeum/linguini-vue/vite";

export default defineConfig({ plugins: [linguini(), vue()] });
```

Use the generated `lgl` namespace in inline `<script>`/`<script setup>` blocks and template
interpolations or bound attributes. Configure application source roots under
`targets.ts.bundler.sources`. Client and SSR builds retain
only the page's used messages and their function dependencies in one composed chunk.

Direct `lgl` imports with this plugin use the project's base locale. Use the provider above for request-specific or switchable locales.
