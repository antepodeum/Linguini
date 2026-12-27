# @antepodeum/linguini-next

Use the Next.js 16 App Router and React 19 with a leading `[locale]` segment.
Install `@antepodeum/linguini-next` and `@antepodeum/linguini-web`. Run
`linguini build --no-bundler` before `next build`.

## Server components

For a page using the `greeting` namespace, load only its compiled messages.

```ts
// catalog.ts
import { createCatalog } from "@antepodeum/linguini-web/catalog";

export const catalog = createCatalog("en", {
  en: () => import("./generated/locales/en/greeting.js").then(m => m.greeting),
  fr: () => import("./generated/locales/fr/greeting.js").then(m => m.greeting),
});
```

```tsx
// app/[locale]/page.tsx
import { createNextLinguini } from "@antepodeum/linguini-next";
import { catalog } from "../../catalog";

const { getLinguini, generateStaticParams } = createNextLinguini(catalog);
export { generateStaticParams };

export default async function Page({ params }: PageProps<"/[locale]">) {
  const { l } = await getLinguini(params);
  return <h1>{l.hello("Ada")}</h1>;
}
```

Use `getLocale(params)` in a layout to set `<html lang={...}>` without loading
messages. Both server helpers return a 404 for unsupported languages. Omit
`generateStaticParams` for routes rendered on demand.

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
    {l.hello({ name: "Ada" })}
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
