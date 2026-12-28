# @antepodeum/linguini-tanstack-start

Use TanStack Start with React 19 and a `$locale` route segment. Install
`@antepodeum/linguini-tanstack-start` and `@antepodeum/linguini-web`, then run
`linguini build --no-bundler` before your Vite build.

```ts
// src/i18n.ts
import { createTanStackLinguini } from "@antepodeum/linguini-tanstack-start";
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import page from "../generated/catalogs/greeting.js";

const catalog = createPageCatalog(page);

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
    {l.greeting.hello("Ada")}
  </button>;
}
```

For page-specific catalogs, bind each loader and provider at the matching
route. Use `useParams({ strict: false })` in the document shell to set the
HTML language. Switching languages preserves nested parameters, search
and fragment through TanStack Router.

For lazy component catalogs, install `@antepodeum/linguini-react` and use
[page navigation](../react/README.md#switching-languages-through-a-router)
to prepare the visible components together before the locale route changes.
Keep the loader on the original router.

```ts
import { withPageNavigation } from "@antepodeum/linguini-react/router";

const router = createTanStackLinguini(catalog);
export const { loader } = router;
export const { LinguiniProvider, useLinguini, createPageHook } = withPageNavigation(router);
```

## Server-rendered strings

When the server knows the arguments, it can send the rendered text in the
route data. Load the selected language in a server module and keep the
compiled functions out of the browser.

```ts
// greeting.server.ts
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import page from "../generated/catalogs/greeting.js";
import { isLocale } from "../generated/locale.js";

const catalog = createPageCatalog(page);

export async function greetingText(locale: string, name: string) {
  if (!isLocale(locale)) throw new RangeError("Unknown locale");
  const { greeting } = await catalog.prepareLinguini(locale);
  return { title: greeting.hello(name) };
}
```

Call `greetingText` inside a Start server function and invoke that function
from the route loader. Read the result through
`Route.useLoaderData()` and pass it as props or through a
[message context](../react/README.md#server-rendered-strings).
Start includes the initial result in the document. Later navigations fetch
the new route data. Keep client-side formatters in a page catalog if the
user can change their inputs. For eager server imports, use
`../generated/catalogs/greeting.static.js` and call `greeting[locale].hello(name)`.
