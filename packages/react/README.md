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
