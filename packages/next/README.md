# @antepodeum/linguini-next

Use the Next.js 16 App Router and React 19 with a leading `[locale]` segment.
Install `@antepodeum/linguini-next` and `@antepodeum/linguini-web`. Run
`linguini build --no-bundler` before `next build`.

## Server components

For a page using the `greeting` namespace, load only its compiled messages.

```ts
// catalog.ts
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import page from "./generated/catalogs/greeting.js";

export const catalog = createPageCatalog(page);
```

```tsx
// app/[locale]/page.tsx
import { createNextLinguini } from "@antepodeum/linguini-next";
import { catalog } from "../../catalog";

const { getLinguini, generateStaticParams } = createNextLinguini(catalog);
export { generateStaticParams };

export default async function Page({ params }: PageProps<"/[locale]">) {
  const { l } = await getLinguini(params);
  return <h1>{l.greeting.hello("Ada")}</h1>;
}
```

Use `getLocale(params)` in a layout to set `<html lang={...}>` without loading
messages. Both server helpers return a 404 for unsupported languages. Omit
`generateStaticParams` for routes rendered on demand.

Keep display-only components on the server. If a button needs a click
handler, pass its translated label to the client component. Next.js includes
the label in the page response so hydration can reuse it.

```tsx
// Inside the server page
const { l } = await getLinguini(params);
return <GreetingButton label={l.greeting.hello("Ada")} />;
```

For values the visitor edits in the browser, use a client catalog so the
component can call the message with new arguments.

## Switching languages on a server-rendered page

If the server renders the translations, a client control only needs the
locale list and the router. It can switch languages without loading a catalog.

```tsx
"use client";
import { useNextLocale } from "@antepodeum/linguini-next/client";
import { locales, type Locale } from "./generated/locale.js";

export function Language() {
  const { locale, setLocale } = useNextLocale(locales);
  return <select value={locale} onChange={event => setLocale(event.target.value as Locale)}>
    {locales.map(code => <option key={code}>{code}</option>)}
  </select>;
}
```

The server page above loads one language on demand. To import every
language eagerly on the server, use `./generated/catalogs/greeting.static.js`
and select `greeting[await getLocale(params)]`. Either approach works with
`generateStaticParams`.
Pass the rendered strings as props or through a
[message context](../react/README.md#server-rendered-strings).
Importing a static catalog in a client component bundles every language.

## Interactive components

Keep the provider and its consumers in a client module. Importing the same
catalog there keeps message functions callable after hydration.

```tsx
"use client";
import { createNextClient } from "@antepodeum/linguini-next/client";
import { catalog } from "../../catalog";

const { LinguiniProvider, useLinguini } = createNextClient(catalog);

function Button() {
  const { l, locale, setLocale } = useLinguini();
  return <button onClick={() => setLocale(locale === "fr" ? "en" : "fr")}>
    {l.greeting.hello({ name: "Ada" })}
  </button>;
}

export function Switch() {
  return <LinguiniProvider><Button /></LinguiniProvider>;
}
```

A switch preserves the query, fragment and scroll position. Pass
`{ replace: true }` to replace the current history entry or supply
`pathname(path, locale)` for a custom segment layout. A provider can receive
a different `source` catalog with the same message interface on each page.
