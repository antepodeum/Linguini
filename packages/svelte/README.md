# @antepodeum/linguini-svelte

For standalone Svelte, put Linguini before Svelte in the Vite plugin list.

```ts
import linguini from "@antepodeum/linguini-svelte/vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default { plugins: [linguini(), svelte()] };
```

Import messages, the locale list and the in-place language switcher from the same entry.

```ts
import { l, setLocale, locales, type Locale } from "$linguini";
```

Client builds load the selected locale by default. Set the initial locale
before importing the root component when your router chooses the language.
Load other routes with `import()` so their messages stay out of the first page.

If you import a component eagerly but render it conditionally, use
`linguini({ deferLocaleUntilMount: true })` with dynamic locale loading.
Enable `compilerOptions.experimental.async` in `svelte.config.js`. The
component waits for its messages during setup. You can show a pending
snippet in a surrounding `<svelte:boundary>` while they load.
Keep message reads in the instance script or markup. Module scripts run
on import. This option cannot be combined with `preloadLocale: "path"`.

The `Locale` type and `locales` tuple reflect the languages configured for your project.
For editor support, use the [TypeScript paths](../vite/README.md) with the Svelte entry.
For SvelteKit use the [Kit adapter](../sveltekit/README.md) instead.

## Server rendering with a page catalog

If you render Svelte yourself, create bindings once for the page's
[catalog](../web/README.md). Each loader imports only the page's messages.

```ts
// bindings.ts
import { createSvelteLinguini } from "@antepodeum/linguini-svelte";
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import page from "./generated/catalogs/shop.js";

export const catalog = createPageCatalog(page);
export const { provideLinguini, useLinguini } = createSvelteLinguini(catalog);
```

Call `await catalog.prepareLinguini(initial)` before server rendering and again
before hydration. Pass the same locale to the root component in both places.

```svelte
<script lang="ts">
  import { untrack } from "svelte";
  import { provideLinguini } from "./bindings";
  import Shop from "./Shop.svelte";

  let { initial }: { initial: "en" | "fr" } = $props();
  provideLinguini(untrack(() => initial));
</script>

<Shop />
```

Each component tree owns its locale. In `Shop.svelte`, keep the context object
intact so Svelte tracks reads when the language changes.

```svelte
<script lang="ts">
  import { useLinguini } from "./bindings";
  const current = useLinguini();
</script>

<h1>{current.l.shop.title}</h1>
<button onclick={() => current.setLocale("fr")}>Français</button>
```

## Client-side routing

If your router exposes a Svelte store, `createRouteLinguini` can load a
page's translations independently of when its component is imported.
Return the same catalog instance for each visit to a page. Include any
shared layout messages in that catalog.

```ts
import { createRouteLinguini } from "@antepodeum/linguini-svelte";
import { pathname, navigate, match, localizedPath } from "./router";
import { catalogs } from "./catalogs";

export const router = await createRouteLinguini(pathname, {
  resolve(path) {
    const route = match(path);
    return { route, locale: route.locale, catalog: catalogs[route.page] };
  },
  navigate(path, locale) {
    navigate(localizedPath(path, locale));
  },
});
```

Render from the `router.route` store. In the layout, call
`provideLinguini(router.store("layout"))`. In each page, call
`provideLinguini(router.store())`. The layout follows the active route
while an outgoing page keeps its own messages until it unmounts. Return
`layout: false` for routes that render outside the layout.

The initial load rejects on failure. For later failures, use the
`onError(error, path)` option to show a retry action that calls
`router.retry()`. Call `router.destroy()` when disposing the router.

## Locale state

Message-provider `setLocale` ignores earlier changes that finish late. The optional third
`createLinguiniRune` argument accepts `getRequestIdentity` to invalidate preparation after
a request replacement; the SvelteKit wrapper supplies this automatically.

`createLocaleSetter(state, options?)` prepares and publishes locale changes without a
message provider. Generated bindings create it once in the locale helper and re-export
it directly; the message provider receives that same function through its `setLocale`
option. With the Svelte Vite adapter, importing only this setter retains no catalogs.

The `@antepodeum/linguini-svelte/vite` entry composes the shared Vite plugin with Svelte
script scopes, static-link rewriting, and component cleanup. Install
`@antepodeum/linguini-vite` when using this entry. Vite remains an optional peer for
applications that only consume the locale runtime. SvelteKit composes this same adapter
through `@antepodeum/linguini-sveltekit/vite`.
