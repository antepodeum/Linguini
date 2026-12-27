# @antepodeum/linguini-solid

Create a Solid provider from a generated catalog. Call the accessor inside JSX
or another reactive computation so reads follow locale changes.

```tsx
import { createSolidLinguini } from "@antepodeum/linguini-solid";
import * as catalog from "./generated/index.js";

const { LinguiniProvider, useLinguini } = createSolidLinguini(catalog);

function Greeting() {
  const i18n = useLinguini();
  return <button onClick={() => i18n().setLocale("fr")}>
    {i18n().l.main.greet("Ada")}
  </button>;
}

export function App() {
  return <LinguiniProvider><Greeting /></LinguiniProvider>;
}
```

For SSR, await `catalog.prepareLinguini(locale)` before rendering
`<LinguiniProvider locale={locale}>` and again before hydrating the same locale
in the browser. Each provider has its own state. Pass a request-local `store`
for external navigation or use a
[route-specific catalog](../web/README.md#route-specific-catalogs).
