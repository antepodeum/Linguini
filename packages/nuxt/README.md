# @antepodeum/linguini-nuxt

Use Nuxt 4 pages under `app/pages/[locale]/`. Install
`@antepodeum/linguini-nuxt` and `@antepodeum/linguini-web`, then run
`linguini build --no-bundler` before starting Nuxt or building for production.

```ts
// nuxt.config.ts
export default defineNuxtConfig({
  modules: ["@antepodeum/linguini-nuxt/module"],
});
```

```ts
// app/i18n.ts
import { createNuxtLinguini } from "@antepodeum/linguini-nuxt";
import { createCatalog } from "@antepodeum/linguini-web/catalog";

const catalog = createCatalog("en", {
  en: () => import("../generated/locales/en/greeting.js").then(m => m.greeting),
  fr: () => import("../generated/locales/fr/greeting.js").then(m => m.greeting),
});

export const { plugin, useLinguini } = createNuxtLinguini(catalog);
```

The module registers the plugin and auto-imports `useLinguini`. Its reactive
value follows the current route. Middleware loads the selected language
before rendering and returns a 404 for unsupported languages.

```vue
<!-- app/pages/[locale]/index.vue -->
<script setup lang="ts">
const current = useLinguini();
</script>

<template>
  <button @click="current.setLocale(current.locale === 'fr' ? 'en' : 'fr')">
    {{ current.l.hello("Ada") }}
  </button>
</template>
```

Pass a second argument to `createNuxtLinguini` to change the route parameter
(`param`), select a compatible catalog per path (`source`), or set the HTML
direction (`direction`). Switching preserves other route parameters, query
and fragment. Routes without the language parameter skip the middleware.

If your bindings live elsewhere, set `linguini: { config: "~/my-bindings" }`
in `nuxt.config.ts`.
