# @antepodeum/linguini-web

TypeScript runtime adapters for locale resolution, URL routing, and cookie persistence.
The package is independent of native codegen and does not import a generated message catalog.
Applications configure resolver capabilities in their own modules and hooks. Source is maintained
in TypeScript; npm contains compiled ESM JavaScript, declarations, and source maps.

Use `createWebRouting(locale, policy)` for localized links and controls when the locale is
already known. Use `createWebLocaleI18n` with `locale.sources` in the request handler to
choose a locale and apply canonical redirects.

Routing and metadata objects hold normalized policy. Import
`serializeLocaleCookie` from the package for `serializeLocaleCookie(web, locale, input)`, or
`persistLocaleCookie` from `@antepodeum/linguini-web/server` for
`persistLocaleCookie(web, target, locale, input)`. Client controls and framework adapters compose
these operations; routing-only bundles can omit their implementations.

Link-safety helpers are explicit imports too: `shouldLocalizeHref`, `shouldLocalizeLink`,
`localizeHrefAttribute`, and `localizeLinkHref`. Pass the routing object first, for example
`localizeLinkHref(web, href, locale, attributes, input)`. Routing objects, request contexts,
and controls omit these optional methods. DOM link handling imports the same shared helper.
Ordinary `localizeHref` and `localizeUrl` remain available on routing objects and controls.

Client controls ignore superseded changes and invalidate pending changes on destruction.
An optional `getRequestIdentity` callback also invalidates changes prepared for an older
request; the SvelteKit adapter supplies this capability automatically.

## Route-specific catalogs

Run `linguini build --no-bundler` and import the namespace used by your page.
The loader uses the project's base locale and includes every configured language.

```ts
import { createPageCatalog, createLocaleStore } from "@antepodeum/linguini-web/catalog";
import page from "./generated/catalogs/shop.js";

const shop = createPageCatalog(page);

await shop.prepareLinguini("fr");
const store = createLocaleStore(shop, "fr");
console.log(store.getSnapshot().l.shop.title);
await store.setLocale("en");
```

The catalog shares loaded modules and in-flight requests. Create the store inside
each server request or application root. The current locale stays visible during
loading. A failed switch rejects and leaves the previous messages available.

Use `createPageCatalog(page, l => l.shop)` to expose the namespace's members
directly. Keep the namespace if it has a function called `then`, which JavaScript
would treat as a promise callback. Use `createCatalog(baseLocale, sources)`
for custom loaders, including pages that compose several namespaces.

## Preparing the layout

For components that always render together, create one layout per application
entry and call `include` in each statically imported component module.

```ts
// layout.ts
import { createLayoutCatalog } from "@antepodeum/linguini-web/catalog";
import { baseLocale, locales } from "./generated/locale.js";

export const layout = createLayoutCatalog({ baseLocale, locales });
```

```ts
// header.ts
import { layout } from "./layout.js";
import page from "./generated/catalogs/header.js";

export const header = layout.include(page);
```

```ts
// app.ts
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import { header } from "./header.js";
import { layout } from "./layout.js";

await layout.prepareLinguini("en");
const store = createLocaleStore(layout, "en");
console.log(header(store.getSnapshot().locale).header.title);
```

The first preparation fixes the set of components. A locale switch loads all
their namespaces in parallel before updating the store. Read each namespace
through its component accessor. Keep lazy routes on separate page catalogs.

## Loading related namespaces together

If a page always renders the same set of components, you can group their
generated catalogs at build time. Run this after generating the catalogs.

```js
import { groupCatalogModules } from "@antepodeum/linguini-project/catalog-groups";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { baseLocale, locales } from "./generated/locale.js";

const files = groupCatalogModules({ checkout: ["cart", "totals"] }, locales, baseLocale);
for (const [file, source] of files) {
  const path = join("generated", file);
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, source);
}
```

Import `./generated/grouped/cart.js` and `./generated/grouped/totals.js`
as page catalogs. Both imports use the same dynamic entry for each language.
The bundler determines the final chunk boundaries. Keep optional panels
separate so opening the page does not load their messages.
