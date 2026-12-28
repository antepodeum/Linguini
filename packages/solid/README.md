# @antepodeum/linguini-solid

Create a Solid provider from a generated catalog. Call the accessor inside JSX
or another reactive computation so reads follow locale changes.

```tsx
import { createSolidLinguini } from "@antepodeum/linguini-solid";
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import main from "./generated/catalogs/main.js";
import type { Locale } from "./generated/locale.js";

export const catalog = createPageCatalog(main);

const { LinguiniProvider, useLinguini } = createSolidLinguini(catalog);

function Greeting() {
  const i18n = useLinguini();
  return <button onClick={() => i18n().setLocale("fr")}>
    {i18n().l.main.greet("Ada")}
  </button>;
}

export function App({ locale }: { locale: Locale }) {
  return <LinguiniProvider locale={locale}><Greeting /></LinguiniProvider>;
}
```

Call `await catalog.prepareLinguini(locale)` before mounting the app. This
loads only the selected language of the `main` namespace. Use a separate
namespace for messages that belong to another route.

For SSR, await `catalog.prepareLinguini(locale)` before rendering
`<LinguiniProvider locale={locale}>` and again before hydrating the same locale
in the browser. Each provider has its own state. Pass a request-local `store`
for external navigation or use a
[route-specific catalog](../web/README.md#route-specific-catalogs).

When using Solid Router with a different catalog per page, read the store
resource inside a `Suspense` boundary in the router's root component. This
keeps the previous page visible until the next page's messages are ready.
See the [Solid Router example](../../site/benchmark/fixtures/solid-page.tsx).
