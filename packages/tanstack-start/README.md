# @antepodeum/linguini-tanstack-start

Use TanStack Start with React 19 and a `$locale` route segment. Install
`@antepodeum/linguini-tanstack-start` and `@antepodeum/linguini-web`, then run
`linguini build --no-bundler` before your Vite build.

```ts
// src/i18n.ts
import { createTanStackLinguini } from "@antepodeum/linguini-tanstack-start";
import { createCatalog } from "@antepodeum/linguini-web/catalog";

const catalog = createCatalog("en", {
  en: () => import("../generated/locales/en/greeting.js").then(m => m.greeting),
  fr: () => import("../generated/locales/fr/greeting.js").then(m => m.greeting),
});

export const { loader, LinguiniProvider, useLinguini } = createTanStackLinguini(catalog);
```

```tsx
// src/routes/$locale/route.tsx
import { createFileRoute, Outlet } from "@tanstack/react-router";
import { loader, LinguiniProvider } from "../../i18n";

export const Route = createFileRoute("/$locale")({
  loader,
  component: () => <LinguiniProvider><Outlet /></LinguiniProvider>,
});
```

The loader rejects unknown locales and preloads the current language.
Only the locale goes into route data. Server and client components use
the same compiled message functions.

```tsx
// src/routes/$locale/index.tsx
import { createFileRoute } from "@tanstack/react-router";
import { useLinguini } from "../../i18n";

export const Route = createFileRoute("/$locale/")({ component: Page });

function Page() {
  const { locale, l, setLocale } = useLinguini();
  return <button onClick={() => setLocale(locale === "en" ? "fr" : "en")}>
    {l.hello("Ada")}
  </button>;
}
```

For page-specific catalogs, bind each loader and provider at the matching
route. Use `useParams({ strict: false })` in the document shell to set the
HTML language. Switching languages preserves nested parameters, search
and fragment through TanStack Router.
