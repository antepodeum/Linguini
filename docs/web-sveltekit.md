# Web and SvelteKit

Web routing and SvelteKit hooks are reusable TypeScript runtime packages. Configure them in
application modules. Native codegen compiles messages, CLDR operations, types/maps, and small
project bindings. Routing, request-language, and persistence options remain application code.

For the source preview, use the local packages as shown in the
[site project](../site/package.json). The following commands require a published release.

```sh
npm install @antepodeum/linguini-web @antepodeum/linguini-sveltekit
npm install --save-dev @antepodeum/linguini-vite
```

## Translation build

```toml
[project]
name = "app"
default_locale = "en"
locales = ["en", "ru", "ar"]

[paths]
schema = "schema"
locale = "locales"

[targets.ts]
out = "src/lib/generated/linguini"
declaration = true
gitignore = true

[targets.ts.bundler]
sources = ["src"]
locale_loading = "dynamic"
```

Use the SvelteKit build adapter, which composes the shared Vite/Svelte integration:

```ts
// vite.config.ts
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";
import linguini from "@antepodeum/linguini-sveltekit/vite";

export default defineConfig({
  plugins: [linguini(), sveltekit()],
});
```

## Minimal SvelteKit setup

Add the generated aliases to the existing Kit configuration so the editor and Vite resolve
the same files. Keep any existing aliases alongside them.

```js
// svelte.config.js
import { linguiniAliases } from "@antepodeum/linguini-sveltekit/vite";

export default { kit: { alias: await linguiniAliases() } };
```

For URL-based language selection, share the locale metadata between the hooks. The base
language uses `/` and other languages use a prefix such as `/ru`. No cookie is required.

```ts
// src/lib/i18n.ts
import { createI18n } from "@antepodeum/linguini-sveltekit";
import * as locale from "$linguini/locale.js";

export const { web, reroute } = createI18n(locale);
```

```ts
// src/lib/i18n.server.ts
import { createServer } from "@antepodeum/linguini-sveltekit/server";
import { web } from "./i18n.js";

export const { handle, load } = createServer(web);
```

Re-export the hooks and server loader in their Kit entry points.

| File | Contents |
| --- | --- |
| `src/hooks.ts` | `export { reroute } from "$lib/i18n";` |
| `src/hooks.server.ts` | `export { handle } from "$lib/i18n.server";` |
| `src/routes/+layout.server.ts` | `export { load } from "$lib/i18n.server";` |

```ts
// src/routes/+layout.ts
import { createClientLoad } from "@antepodeum/linguini-sveltekit/load";

export const load = createClientLoad();
```

Use `<html lang="%linguini.lang%" dir="%linguini.dir%">` in `src/app.html`.
Import `{ l }` from `"$linguini"` in components. Run `svelte-kit sync` after adding aliases.

For a base path, pass `{ base }` from `$app/paths` as the third argument of `createI18n`.
The second argument accepts web options, including explicit locale sources. Pass server-only
options to `createServer(web, options)` to customize cookie writes, switching or payload
selection. If an app already has hooks, compose the functions with those hooks instead of
replacing them.

## Build and delivery

The adapter prepares the native Svelte import/type bindings and keeps exact message selection,
source maps, watch, and HMR in the shared Vite core. Direct native builds use
`linguini build --svelte --svelte-host-module @antepodeum/linguini-sveltekit/client`.
Standalone Svelte installs `@antepodeum/linguini-svelte` and uses
`@antepodeum/linguini-svelte/vite`; framework-independent consumers use the main Vite entry.

The build adapter re-shakes each page's components, layouts, and imported functions independently.
It compiles the surviving message/function/formatter closure into one self-contained file per
page and locale, folding sparse fallback per message. Internal numeric binding keys avoid
shipping canonical message paths or a client route/locale loader table. The maintained TypeScript
runtime owns preparation and locale state; generated assets contain compiled messages and their
selected dependencies. SSR still evaluates messages synchronously using its request locale.
Percent/scientific number styles, currency code display, and composed fractional-second dates
use the same compiled formatters in SSR and hydration. A sparse message can inherit fallback
text while its formatters follow the request locale; its dependencies are folded into that
page's selected payload.

With one effective locale, the production build imports static messages directly into the
application. A page using only those bindings makes no translation request. Messages also
needed by a lazy action on another page stay in the payload so that the action can load just
its selection. A page with those shared messages receives one file containing only that subset.

The root server load supplies only the selected payload URL alongside request metadata. The
universal root load prepares that payload before SvelteKit publishes the incoming page, including
cross-page/cross-locale navigation. Explicit locale changes prepare the same page's new locale
before publishing the client override. Browser module caching reuses already loaded payloads.
The hook adds a preload beside SvelteKit's hydration preloads, guarded by `(scripting: enabled)`.
For live SSR it adds the selected file to SvelteKit's HTTP `Link` hints; prerendered HTML
receives the matching link tag. Both paths preserve streaming and avoid a message request
when scripting is disabled. The server looks for a hydration link only inside the first
262,144 UTF-16 code units of the document and stops at the end of the head. If it finds no
link in that window, the root loader still prepares the messages without an early HTML hint.
Pages with an effective [`csr = false`](https://svelte.dev/docs/kit/page-options#csr) render
their messages on the server without a localization preload or browser message request. This
applies to inherited and page-level options, for prerendered HTML and live SSR. A child that
re-enables CSR receives its own selected-locale payload before hydration.
Deferred reads of messages already in the page payload reuse that preparation. Their unused
module exports do not widen the page: the build checks what the page consumes across dynamic
boundaries. When a lazy module needs additional messages, the adapter compiles only that
additional closure into one file per locale. A block-local `const mod = await import("./action")`
can read a specific export such as `mod.label`. Passing the namespace itself to another
function makes its export demand opaque. Calling the dynamic import prepares the selected
file before evaluating the module, preserving native namespace identity and live exports.
No additional locale file is requested before the action. Repeated actions on the same page
reuse its prepared messages. Other pages using the same closure reuse the browser cache.
Locale changes prepare active messages before switching. If a switch fails while an action
is loading, that action can still finish in the current locale. Navigating to another page
starts with its own initial messages.
Preparation code belongs to the owning page nodes or a shared runtime for callers used by
several pages.
The build selects the base loader when no action needs additional messages. If one action
loads all the messages another action needs, the second action can reuse that file, even
while it's loading. Builds with no such pairs omit the checks for shared messages.
SSR always uses that base loader. Applications keep the same public `/load` import.

Static callback reads such as `import('./action').then(module => module.render())` select only
the consumed exports, just like `await` and destructuring. Literal computed keys and templates
without substitutions also select finite exports. A callback with no parameters requests no
namespace exports; the imported module's initialization and its message dependencies still run.
If that module needs no messages, no additional locale payload is emitted. Escaping namespaces,
dynamic keys, and lazy modules exporting `then` retain the declared namespace and its dependencies.
Access through a function callback's own `arguments` is diagnosed; name its namespace parameter
instead. This avoids a host-dependent loss of exports during bundling.

Nested lazy imports receive their own additional closure. Messages guaranteed to be prepared
by the initial page or every parent import are omitted from the child's payload. A direct
path to that child retains the messages it needs independently. The build intersects all parent
paths, including cycles; transit-only modules emit no empty locale files. Owning-page discovery
follows planned application imports without traversing the framework's global route loaders.
The build tracks incoming paths separately for each selection of child exports. For example,
if one action prepares a title before importing `showTitle` and another prepares a price
before importing `showPrice`, neither child needs to fetch that message again. An empty
remaining set emits no additional payload, and equal remaining sets share one payload per locale.
The browser prepares only activated closures during subsequent locale changes. Nested values
and named function calls also work in server loads without browser payload preparation.

A lazy module can expose actions with different remaining message sets. Finite destructured
`await import()` calls select their own additional payload during the build. Calls already
covered by their page and parent imports need no extra locale file. The native module cache
and shared function state remain intact across these calls and locale changes.

Two actions can share a label while each needs its own text. They can be exports
of one lazy module or separate imports from the same caller. The first action
loads the label and its text together. Once that load completes, the other action
fetches just its own text for the same page and locale.

A shared caller can use a page's initial messages and load additional messages on another page.
Each page must have a proven import boundary. Calls covered by their current page and parents
use the native import without extra preparation; shared preparation does not import another
page's component. Separate page callers retain their own preparation behavior.

If an action needs a subset of a larger payload already loaded for the current page,
request and locale, it can run immediately. If that larger payload is still loading,
the action waits and fetches its own file only if the larger load fails. A shared
action uses the current page's coverage. If you open the smaller action first and then
the larger one, the next locale change loads only the larger file for those actions.

An action can also import the same child export directly or through a parent. If the
parent loads all the child's messages in one file, the nested call reuses it. Going
straight to the child fetches only the child's messages. If the parent supplies the
title and the child needs both a title and a price, the nested call fetches just
the price. A direct call still gets both messages in one file.

The adapter rejects message-bearing imports that the bundler inlines, ambiguous merged
boundaries, and callers whose ownership or export selection cannot be identified in the final
chunks. A lazy action can import a parent again if its first call has a known message set.

Finite dynamic message access requires an exact allow list. Unbounded access is diagnosed
instead of widening a page to the whole catalog:

```toml fragment=dynamic-policy
[targets.ts.bundler.dynamic]
mode = "bundle"
allow = ["home.title", "home.greeting"]
```

The default `mode = "error"` rejects computed accesses. Wildcards and namespace patterns are
not accepted in the allow list.

Message imports, transformed links, and loader cleanup stay in their owning component scripts,
including TypeScript components with quoted `generics` constraints. Script-like text in HTML/CSS
comments does not create a script scope; module and instance scripts remain separate.

## Application runtime configuration

Share URL and persistence settings in an ordinary application module. Resolver functions are
referenced only by the server factory, so unused request-language and cookie-reading code can
be removed from the client graph.

```ts
// src/lib/linguini-web.ts
import { base } from "$app/paths";
import {
  createWebRouting, createWebLocaleI18n, pathLocale, cookieLocale, requestLanguage,
} from "@antepodeum/linguini-web";
import type { LinguiniWebRoutingOptions } from "@antepodeum/linguini-web";
import * as locale from "$linguini/locale.js";

const policy = {
  routing: { localePrefix: "except-default", canonical: "redirect" },
  locale: { switch: { writesPath: true, writesCookie: true, writesLocalStorage: false } },
  cookie: { name: "APP_LOCALE", path: "auto", maxAge: 365 * 24 * 60 * 60 },
  links: { mode: "manual" },
  routes: { exclude: ["/_app/**", "/favicon.ico"] },
} satisfies LinguiniWebRoutingOptions;

export const web = createWebRouting(locale, policy, { base });

export function createRequestWeb() {
  return createWebLocaleI18n(locale, {
    ...policy,
    locale: { ...policy.locale, sources: [pathLocale(), cookieLocale(), requestLanguage()] },
  }, { base });
}
```

Resolvers run in configured order. An empty list selects the base locale. `pathLocale()` reads
its first localized path segment, `cookieLocale()` reads the configured cookie, and
`requestLanguage()` negotiates the request header. `localStorageLocale()` is available for
browser applications; SvelteKit rejects storage-only server resolution. Initial browser rendering
uses the serialized SSR locale instead of negotiating it again.

Locale matching uses the generated metadata's pinned CLDR canonicalization and parent lookup.
`createWebLocaleI18n` reads only declared locale metadata, without enumerating the runtime or
forwarding message factories, preparation functions, catalogs, or unrelated symbol properties.
Keep hook imports pointed at the generated locale metadata module; `createWebI18n` is the
explicit message-enabled API. Its `resolveRequest(request, input)` helper respects a supplied
`getCookie(name)` reader, including an absent result, without falling back to stale raw Cookie
headers. Without that reader, an explicit `input.cookie` takes precedence; otherwise the selected
headers and a distinct original request header bag are tried once each.
Persistence is a separate operation: import `serializeLocaleCookie` from
`@antepodeum/linguini-web` for `serializeLocaleCookie(web, locale, input)`, or
`persistLocaleCookie` from `@antepodeum/linguini-web/server` for
`persistLocaleCookie(web, target, locale, input)`. A framework cookie setter receives the
locale and structured options. A response header sink receives an appended `Set-Cookie`
header.
The client and SvelteKit adapters compose them internally; a routing-only web consumer can
omit both transports. Cookie policy remains part of the application's normalized options.
Unsupported values continue to the next resolver and finally to the base locale. Runtime adapters
parse actual URLs, headers, and cookies; they do not interpret CLDR formatting patterns.

### Choosing a locale policy

`routing.localePrefix` defaults to `"except-default"`, which leaves the base locale
unprefixed. Use `"always"` to prefix every locale or `"never"` to keep locale names
out of URLs. Canonical handling defaults to `"redirect"`. Use `"preserve"` to keep
the requested URL.

| Policy | `localePrefix` | `locale.sources` in request order | Writes when switching |
| --- | --- | --- | --- |
| Path only | `"always"` | `[pathLocale()]` | Path |
| Cookie only | `"never"` | `[cookieLocale()]` | Cookie |
| Hybrid (above) | `"except-default"` | `[pathLocale(), cookieLocale(), requestLanguage()]` | Path and cookie |
| [Pathless with negotiation](./examples/sveltekit-locale-provider.md) | `"never"` | `[cookieLocale(), requestLanguage()]` | Cookie |

Use the same `locale.switch` object on the server and client. This `LocaleSwitchPlan`
selects `writesPath`, `writesCookie` and `writesLocalStorage`. Without it,
`createWebLocaleI18n` infers the three flags from the configured sources.
`createWebRouting` takes no resolvers and defaults all three to false.
The optional switch route can apply the path and cookie parts of the plan.
A pathless switch endpoint requires `writesCookie: true`, even when the plan
also enables path or storage writes.
A server cannot read or write local storage. Without JavaScript, a choice kept
only in local storage cannot persist across requests.

### Persistence defaults

The cookie defaults to `LINGUINI_LOCALE`, a path of `"auto"` (the application base
or `/`), no domain attribute, `maxAge: 31536000` seconds, `sameSite: "lax"`,
`secure: "auto"` and `httpOnly: false`. Use a valid cookie name, an absolute
path or `"auto"`, and a positive integer lifetime. `sameSite: "none"` requires
`secure: true`. HttpOnly browser switching needs a server persistence callback
or the switch endpoint. The local storage key defaults to `LINGUINI_LOCALE`
and must be nonempty and free of control characters. Setting a key or cookie
name alone enables neither reading nor writing.
With `secure: "auto"`, persistence uses the per-call origin, then the configured environment
origin, then browser location. Both transports accept `CookieWriteOptions` with `origin`,
`maxAge`, `secure`, and `httpOnly`. An explicit secure flag overrides protocol detection.
Passing `secure: false` for `sameSite: "none"` or a nonpositive, fractional, or unsafe
`maxAge` throws a `TypeError` before the write.
An optional `environment.origin` must be an absolute HTTP(S) string or URL object without
credentials. Both web factories reject invalid configured origins at construction. Leave it
unset to use request/browser defaults; per-request URL inputs keep their existing handling.

### Links and excluded routes

Use `localizeHref` for a programmatic link in any mode. It localizes the URL
explicitly. For automatic handling, the link helpers also check `links.mode`,
anchor attributes and `routes.exclude`.

- `"manual"` leaves automatic links alone, as in the example above.
- `"runtime"` (default) supports DOM updates through `startRuntimeLinkLocalization`
  from `@antepodeum/linguini-web/runtime-links`.
- `"transform"` supports rewriting static Svelte anchors. Pass the application
  module exporting `localizeTransformedHref` as `linkModule` to the Vite adapter.
  Changing the runtime policy alone does not run a build transform.

No routes are excluded by default. String patterns match the pathname exactly,
including the application base. A terminal `/**` includes the parent and all
descendants, so `/api/**` matches `/api` and `/api/items` but leaves `/apix`
alone. Regular expressions test the pathname. A predicate receives a URL.
An excluded switch endpoint falls through to the application. When a switch
returns to an excluded path, the path stays unchanged. Browser controls also
skip navigation on excluded pages. Configured persistence still applies.

### Request hooks

The SvelteKit adapter reads and writes through `event.cookies`. Cookie changes from earlier
hooks are visible to locale resolution, and configured persistence happens before route loads.
SvelteKit owns serialization and response headers. `persistCookie: false` disables normal hook
writes; the default follows the application's shared switch policy. An optional `switchRoute`
uses the same route matching and safe return-target rules as the web adapter, with Kit redirects
and cookies. No persistence provider or switch-handler factory needs to be wired by the app.

```ts
// src/hooks.server.ts
import { createHandle, getPagePayload } from "@antepodeum/linguini-sveltekit/server";
import { createRequestWeb } from "$lib/linguini-web";

export const handle = createHandle(createRequestWeb(), {
  getPagePayload,
  switchRoute: { path: "/_linguini/locale/{locale}", returnQuery: "return", status: 303 },
});
```

```ts
// src/hooks.ts
import { createReroute } from "@antepodeum/linguini-sveltekit";
import { web } from "$lib/linguini-web";

export const reroute = createReroute(web);
```

```ts
// src/routes/+layout.server.ts
import { createLoad, getPagePayload } from "@antepodeum/linguini-sveltekit/server";
import type { Locale } from "$linguini/locale.js";

export const load = createLoad<Locale>({ getPagePayload });
```

The hook stores request-local metadata in `locals.linguini`, handles canonical redirects and
optional switch endpoints, and replaces Linguini HTML placeholders while streaming. Split
placeholders retain only their unfinished suffix. Hooks do not import message catalogs.
The root server load serializes locale metadata and its selected compiled payload URL for matching
SSR and hydration. Both hooks share one payload selection per request. The load tracks the original
request URL so SvelteKit refreshes shared metadata on URL changes. When composing another load,
forward the original event to `await linguiniLoad(event)`; forwarding only `locals` omits URL tracking.
Keep `createClientLoad` in the universal root layout so incoming page code does not read the
previous page’s messages. Metadata-only projects without the Vite adapter can omit `getPagePayload`.
This follows [SvelteKit's load dependency rules](https://svelte.dev/docs/kit/load#Rerunning-load-functions).
`getPagePayload` returns `undefined` when the route or locale has no compiled entry.

```ts
// src/app.d.ts
import type { LinguiniLocaleRequestContext } from "@antepodeum/linguini-web";
import type { SerializedLinguiniContext } from "@antepodeum/linguini-sveltekit";
import type { Locale } from "$linguini/locale.js";

declare global {
  namespace App {
    interface Error {}
    interface Locals { linguini?: LinguiniLocaleRequestContext<Locale> }
    interface PageData { linguini?: SerializedLinguiniContext<Locale> }
  }
}
export {};
```

```html
<!doctype html>
<html lang="%linguini.lang%" dir="%linguini.dir%">
  <head>%sveltekit.head%</head>
  <body data-sveltekit-preload-data="hover"><div style="display: contents">%sveltekit.body%</div></body>
</html>
```

The shared Svelte `createLocaleState` also accepts `getRequestIdentity`. Use a stable request
context object as its identity when a new authoritative request should invalidate a client
locale override. The callback is read only for active client overrides; SSR uses request-local
locale resolution. A later override can select the same locale again and still update reactive
consumers. Omitting the callback retains the existing override behavior.

Use `base` from `$app/paths` for the deployment path. The current origin comes
from `event.url.origin` on the server and `window.location.origin` in the browser.
The matched SvelteKit route owns its trailing-slash policy.
Pass the route's trailing slash to `localizeHref`. For example, with
`trailingSlash = "always"`, use `localizeHref("/shop/", "fr")` to link directly
to `/fr/shop/` without an extra redirect.

```ts
// src/routes/+layout.ts
import { createClientLoad } from "@antepodeum/linguini-sveltekit/load";
import type { Locale } from "$linguini/locale.js";

export const load = createClientLoad<Locale>();
export const trailingSlash = "never";
```

The server fills in `lang` and `dir` in `src/app.html` on a full page load.
SvelteKit keeps the document during client navigation. In the root layout,
apply the attributes from the active page after navigation completes.

```svelte
<!-- src/routes/+layout.svelte -->
<script lang="ts">
  import type { LayoutProps } from "./$types";

  let { children, data }: LayoutProps = $props();

  $effect(() => {
    const attrs = data.linguini?.htmlAttrs;
    if (!attrs) return;
    document.documentElement.lang = attrs.lang;
    document.documentElement.dir = attrs.dir;
  });
</script>

{@render children()}
```

## Controls and message calls

`createControls` preserves SvelteKit's `App.PageState` type for the optional
`setLocale(locale, { state })` navigation state. Declare application fields in `src/app.d.ts`
as for `goto`; omitting `state` remains valid. Framework-independent `createLocaleControl`
defaults to an object state and accepts a custom state type as its second generic parameter.
Adapters that own navigation can use `createLocaleControlWithNavigation` from
`@antepodeum/linguini-web/client` and supply their navigation callback. SvelteKit's
`createControls` supplies `goto` automatically.
Use `createControlsWithPersistence` when the browser needs a particular write transport.
Pass `browserCookiePersistence(web)` or `browserStoragePersistence(web)` from
`@antepodeum/linguini-web/client`. Omit the persistence argument for a control that only
prepares, publishes, and navigates. Server cookies use the request hooks above.

Within one request context, a newer `setLocale` choice supersedes an earlier pending change.
SvelteKit controls also bind preparation to the current request metadata, so a preload that
finishes after navigation cannot publish into the incoming page. Superseded changes resolve
to the current locale after preparation; destroying controls invalidates their pending changes.
The framework-neutral `createLocaleControl` accepts an optional `getRequestIdentity` callback
for other integrations. SvelteKit supplies it automatically, and SSR does not read it.
For an in-place language preview, import `{ l, setLocale }` from `"$linguini"`.
This setter prepares the current page’s messages and updates reactive text. The URL and
saved language stay unchanged. For a language picker that navigates or persists the choice,
create controls with your routing policy. `$lib/linguini` in the examples below is the
application module defined in `src/lib/linguini.ts`. Choose its path in your project.

Direct message providers and their generated `setLocale` binding also ignore superseded
choices. Standalone `createLinguiniRune` accepts request identity in its optional third
argument; the SvelteKit wrapper supplies the current page metadata automatically.

```ts
// src/lib/linguini.ts
import { createControls } from "@antepodeum/linguini-sveltekit/client";
import {
  alternateLinks as localeAlternates,
  shouldLocalizeHref as canLocalizeHref,
  shouldLocalizeLink as canLocalizeLink,
  localizeHrefAttribute as localizeAttribute,
  localizeLinkHref as localizeSafeLink,
  type LinkLocalizationAttributes,
} from "@antepodeum/linguini-web";
import * as state from "$linguini/svelte-locale.svelte.js";
import { web } from "./linguini-web";

export const linguini = createControls(web, state);
export const setLocale = linguini.setLocale;
export const localizeHref = linguini.localizeHref;
export const localizeUrl = linguini.localizeUrl;
export const shouldLocalizeHref = (href: string, input?: Record<string, unknown>) => canLocalizeHref(web, href, input);
export const shouldLocalizeLink = (href: string, attributes?: LinkLocalizationAttributes, input?: Record<string, unknown>) => canLocalizeLink(web, href, attributes, input);
export const localizeHrefAttribute = (href: string, locale = linguini.locale, input?: Record<string, unknown>) => localizeAttribute(web, href, locale, input);
export const localizeLinkHref = (href: string, locale = linguini.locale, attributes?: LinkLocalizationAttributes, input?: Record<string, unknown>) => localizeSafeLink(web, href, locale, attributes, input);
export const delocalizeUrl = linguini.delocalizeUrl;
export const alternateLinks = (url: string | URL, input: Record<string, unknown> = {}) => localeAlternates(web, url, input);
```

Link safety and alternate-language metadata use explicit imports, so routing-only metadata,
request contexts, and controls omit these optional implementations. The wrappers above read the
current locale when called; they keep request-local SSR and reactive client behavior. Select only
the exports the application uses. During SSR, forward request input such as `{ url: event.url }`
when the application uses request-local origins. Alternate links preserve locale order and add
`x-default`.

```svelte
<script lang="ts">
  import { l } from "$linguini";
</script>

<h1>{l.home.title}</h1>
```

```svelte
<script lang="ts">
  import { l } from "$linguini";
  import { localizeHref } from "$lib/linguini";
</script>

<a href={localizeHref("/pricing")}>{l.nav.pricing}</a>
<a href={localizeHref("/account/settings")}>{l.nav.settings}</a>
```

```svelte
<script lang="ts">
  import { base } from "$app/paths";
</script>

<a href={`${base}/_linguini/locale/en?return=/account`}>English</a>
<a href={`${base}/_linguini/locale/ru?return=/account`}>Русский</a>
```

The optional endpoint validates the locale and same-origin return path, then applies the selected
path/cookie transport. It rejects external, protocol-relative, backslash, and encoded external
return targets. Without a return path it uses a safe Referer or the application base.

```svelte
<script lang="ts">
  import { l } from "$linguini";
  import { setLocale } from "$lib/linguini";
  import { locales } from "$linguini/locale";
</script>

<nav>
  {#each locales as locale}
    <button type="button" onclick={() => setLocale(locale)}>{locale}</button>
  {/each}
</nav>
<p>{l.home.subtitle}</p>
```

Controls preload registered active consumers before publishing a locale. Denied browser storage
or cookie writes do not break rendering. Navigation and history options pass through the SvelteKit
adapter. Loader disposal remains owned by the Vite/Svelte integration.

Use `linkModule: "src/lib/link-transform.ts"` in the Vite options to transform static anchors
through an application module exporting `localizeTransformedHref`. For browser-created anchors,
explicitly initialize `startRuntimeLinkLocalization` from `@antepodeum/linguini-web/runtime-links`
and dispose it when its owner is destroyed. These choices do not change native message generation.
The observer ignores added text nodes and coalesces repeated mutation records for the same
pending subtree. Use the returned `refresh()` method when all links need the current locale.
After `destroy()`, both `refresh()` and repeated `destroy()` calls are inert, including when
the document is no longer accessible.

```ts
// src/lib/documented-client-helpers.ts
import {
  alternateLinks, delocalizeUrl, linguini, localizeHref, localizeHrefAttribute,
  localizeUrl, localizeLinkHref, shouldLocalizeHref, shouldLocalizeLink,
} from "$lib/linguini";
```

For a link with attributes, `localizeLinkHref(href, locale, attributes)` checks download, ignore,
external-rel, URL, and exclusion policy using one URL/environment snapshot. Runtime anchor
localization uses this combined operation. Exclusion predicates run in order against an isolated
URL, so their mutations do not rewrite the eventual target. Request metadata snapshots direction
once per context; its direction fields agree, while another request evaluates its own direction.

The root HTML `lang` marker also supplies the server-selected locale while SvelteKit loads
hydration modules, before `page.data` is available. Keep the marker synchronized with the server
hook; client startup uses this explicit value rather than resolving cookies or language preferences.

## Server messages and hook composition

Generated Svelte message calls read the server locale through SvelteKit's `getRequestEvent()`
and `locals.linguini`. They can run in server loads as well as components, including in lazily
imported functions. Browser preparation is not involved in SSR. Across `await`, request-event
access requires an environment supporting `AsyncLocalStorage`; otherwise read the request locale
synchronously and pass it to an explicit message provider, as below. See
[SvelteKit's request-event API](https://svelte.dev/docs/kit/$app-server#getRequestEvent).

Server load functions can explicitly prepare and select generated messages. Request locale is
passed as a value; it is never stored in shared mutable server state.

```ts
import type { PageServerLoad } from "./$types";
import { prepareLinguini, createLinguini } from "$linguini/index.js";

export const load: PageServerLoad = async ({ locals }) => {
  const context = locals.linguini;
  if (!context) throw new Error("The locale hook is missing");
  await prepareLinguini(context.locale);
  const messages = createLinguini(context.locale);
  return { title: messages.home.title, locale: context.locale, canonical: context.localizeHref("/pricing") };
};
```

Compose hooks through SvelteKit's standard interfaces:

```ts
// src/hooks.server.ts
import { sequence } from "@sveltejs/kit/hooks";
import { createHandle, getPagePayload } from "@antepodeum/linguini-sveltekit/server";
import { createRequestWeb } from "$lib/linguini-web";
import { appHandle } from "$lib/server/app-handle";

const linguiniHandle = createHandle(createRequestWeb(), {
  getPagePayload,
  switchRoute: { path: "/_linguini/locale/{locale}" },
});
export const handle = sequence(linguiniHandle, appHandle);
```

```ts
// src/hooks.ts
import type { Reroute } from "@sveltejs/kit";
import { createReroute } from "@antepodeum/linguini-sveltekit";
import { web } from "$lib/linguini-web";
import { appReroute } from "$lib/app-reroute";

const linguiniReroute = createReroute(web);
export const reroute: Reroute = async event =>
  (await appReroute(event)) ?? (await linguiniReroute(event));
```

```ts
// src/routes/+layout.server.ts
import type { LayoutServerLoad } from "./$types";
import type { Locale } from "$linguini/locale.js";
import { createLoad, getPagePayload } from "@antepodeum/linguini-sveltekit/server";
import { appLoad } from "$lib/server/app-load";

const linguiniLoad = createLoad<Locale>({ getPagePayload });
export const load: LayoutServerLoad = async event => ({
  ...(await appLoad(event)),
  ...(await linguiniLoad(event)),
});
```
