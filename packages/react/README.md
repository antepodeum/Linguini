# @antepodeum/linguini-react

Bind a generated Linguini catalog to a React tree. The hook keeps the generated
types, including function parameters and named arguments.

```tsx
import { createReactLinguini } from "@antepodeum/linguini-react";
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import main from "./generated/catalogs/main.js";
import type { Locale } from "./generated/locale.js";

export const catalog = createPageCatalog(main);

export const { LinguiniProvider, useLinguini } = createReactLinguini(catalog);

function Greeting() {
  const { locale, l, setLocale } = useLinguini();
  return <button onClick={() => setLocale(locale === "fr" ? "en" : "fr")}>
    {l.main.greet("Ada")}
  </button>;
}

export function App({ locale }: { locale: Locale }) {
  return <LinguiniProvider locale={locale}><Greeting /></LinguiniProvider>;
}
```

Call `await catalog.prepareLinguini(locale)` before mounting the app. This
loads only the selected language of the `main` namespace. Use a separate
namespace for messages that belong to another route.

For SSR, resolve the locale for each request and await
`catalog.prepareLinguini(locale)` before rendering
`<LinguiniProvider locale={locale}>`. Prepare the same locale before hydration.
A locale change publishes the new messages together after loading succeeds.

For router integration, pass a request-local `store` instead of `locale`.
Use a [route-specific catalog](../web/README.md#route-specific-catalogs) to
keep unrelated pages out of the bundle.

## Server-rendered strings

Pass a small set of strings from a server page or loader to several
components through one provider. Define the bindings in a client module.

```tsx
"use client";
import { createMessageContext } from "@antepodeum/linguini-react/router";

export const { MessagesProvider, useMessages } = createMessageContext<{ title: string }>();

export function Title() {
  return <h1>{useMessages().title}</h1>;
}
```

Render `<MessagesProvider value={{ title: l.main.greet("Ada") }}><Title /></MessagesProvider>`
in the server page. The client receives the greeting as text. Use a page
catalog instead when the client needs to call the function with new arguments.

## Router-owned locales

If the router already owns the locale and components use static catalogs,
read the route once in the layout. No store or effect is needed.

```tsx
import { createLocaleContext } from "@antepodeum/linguini-react";
import { Outlet, useParams } from "react-router-dom";
import { baseLocale, isLocale } from "./generated/locale.js";
import messages from "./generated/catalogs/cart.static.js";

const { LocaleProvider, resolveLocale, useLocale } = createLocaleContext({ baseLocale, isLocale });

export function Layout() {
  const locale = resolveLocale(useParams().locale);
  return <LocaleProvider value={locale}><Outlet /></LocaleProvider>;
}

export function CartTitle() {
  const cart = messages[useLocale()];
  return <h1>{cart.title}</h1>;
}
```

`resolveLocale` uses the base locale for missing or unsupported route values.
Change languages with the router's navigation API. A static catalog includes
every configured language for its namespace.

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

### Switching languages through a router

If changing the URL remounts the page, wrap your router bindings once with
`withPageNavigation`. Use the provider and hooks from the same wrapper.

```tsx
import { withPageNavigation } from "@antepodeum/linguini-react/router";
import { router } from "./i18n.js";
import cart from "./generated/catalogs/cart.js";

export const { LinguiniProvider, useLinguini, createPageHook } = withPageNavigation(router);
const useCart = createPageHook(cart);

export function CartTitle() {
  const { cart } = useCart();
  return <h1>{cart.title}</h1>;
}
```

Calling `useLinguini().setLocale` loads the mounted components’ next translations
in parallel before navigation. If loading fails, the promise rejects and the
current page stays visible. Keep a Suspense boundary for the first visit.

### Switching a mounted page

When the locale store owns navigation, use a [layout catalog](../web/README.md#preparing-the-layout)
and create one page session per mounted tree. A new component can suspend on
its first render. A language switch waits for the layout and the components
still mounted in that tree, so they can render the new text together.

```tsx
import { createReactLinguini } from "@antepodeum/linguini-react";
import { createMountedPageHook } from "@antepodeum/linguini-react/router";
import { createPageSession } from "@antepodeum/linguini-web/catalog";
import { layout } from "./layout.js";
import cart from "./generated/catalogs/cart.js";

const { LinguiniProvider, useLinguini } = createReactLinguini(createPageSession(layout));
const useCart = createMountedPageHook(cart);

function CartTitle() {
  const { cart } = useCart(useLinguini());
  return <h1>{cart.title}</h1>;
}
```

Await `layout.prepareLinguini(locale)` before rendering the provider. For multiple
roots or server requests, pass each provider its own
`createLocaleStore(createPageSession(layout), locale)` as the `store` prop.

If your router updates the store from a route effect, start loading on
selection. Keep the session that you passed to `createLocaleStore` and call
`session.prepareLinguini(nextLocale)` before navigating. This starts the
layout and mounted component imports together. The route effect can call
`store.setLocale(nextLocale)` while those imports are in flight. It reuses
them and publishes the new language only when the messages are ready.
Handle rejected preparations and switches in your navigation error handler.
