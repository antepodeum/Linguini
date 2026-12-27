# @antepodeum/linguini-react

Bind a generated Linguini catalog to a React tree. The hook keeps the generated
types, including function parameters and named arguments.

```tsx
import { createReactLinguini } from "@antepodeum/linguini-react";
import * as catalog from "./generated/index.js";

export const { LinguiniProvider, useLinguini } = createReactLinguini(catalog);

function Greeting() {
  const { locale, l, setLocale } = useLinguini();
  return <button onClick={() => setLocale(locale === "fr" ? "en" : "fr")}>
    {l.main.greet("Ada")}
  </button>;
}

export function App() {
  return <LinguiniProvider><Greeting /></LinguiniProvider>;
}
```

For SSR, resolve the locale for each request and await
`catalog.prepareLinguini(locale)` before rendering
`<LinguiniProvider locale={locale}>`. Prepare the same locale before hydration.
A locale change publishes the new messages together after loading succeeds.

For router integration, pass a request-local `store` instead of `locale`.
Use a [route-specific catalog](../web/README.md#route-specific-catalogs) to
keep unrelated pages out of the bundle.

## Router-owned locales

With React 19, import `createRouterLinguini` from `@antepodeum/linguini-react/router`.
Pass the catalog once, then render the returned provider with the route's
`locale` and a `setLocale` callback that navigates. The provider renders eager
messages immediately and suspends while an import is pending. Call
`prepare(locale)` from a route loader to start loading earlier. Catalogs built
with `createCatalog` or `createPageCatalog` also reuse messages prepared with
`catalog.prepareLinguini(locale)`. Use the Next.js or TanStack Start integration
when those frameworks handle navigation.

## Component messages with React 19

Bind a generated catalog once at module scope. Render the component inside a
Suspense boundary. The hook loads the selected language on first use and
shares its pending import with other renders.

```tsx
import { createPageHook } from "@antepodeum/linguini-react/router";
import cart from "./generated/catalogs/cart.js";
import { useLinguini } from "./i18n.js";

const useCart = createPageHook(cart);

export function CartTitle() {
  const { locale } = useLinguini();
  const { cart } = useCart(locale);
  return <h1>{cart.title}</h1>;
}
```

Use a provider with just the shared messages for the surrounding layout.
Importing the whole catalog there also loads the cart before it is rendered.
