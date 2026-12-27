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
