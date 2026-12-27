import { derived, get, writable, type Readable } from "svelte/store";
import { pageCatalog } from "./client";
import type { Locale, Page } from "./messages";
import { isLocale } from "./lib/i18n/config";
import { parsePath } from "./lib/path";

async function prepare(path: string) {
  // Bloom's entry redirects the root to /en immediately after importing the router.
  const route = parsePath(path === "/" ? "/en" : path);
  const segment = route.kind === "ok" ? route.locale : path.split("/").filter(Boolean)[0];
  const locale = isLocale(segment) ? segment : "en";
  const page = route.kind === "ok" ? (route.page || "home") as Page : "not_found";
  return { route, page, locale, l: await pageCatalog(page).prepareLinguini(locale) };
}

// Publish route and messages together, keeping the mounted layout and its state.
export async function bindRoute(pathname: Readable<string>, navigate: (url: string) => void) {
  let path = get(pathname);
  const ready = writable(await prepare(path));
  let pending = Promise.resolve();
  let generation = 0;
  pathname.subscribe(next => {
    if (path === next) return;
    path = next;
    const change = ++generation;
    pending = prepare(path).then(value => {
      if (change === generation) ready.set(value);
    });
  });
  async function setLocale(locale: Locale) {
    navigate(path.replace(/^\/[^/]+/, "/" + locale) + location.search + location.hash);
    await pending;
    return get(ready).locale;
  }
  return {
    route: derived(ready, value => value.route),
    store(scope: "layout" | "page") {
      // An outgoing page can remain mounted while Svelte awaits the next component.
      // Only the layout follows the user across page boundaries.
      const { page } = get(ready);
      return {
        subscribe(notify: () => void) {
          return ready.subscribe(next => {
            if (scope === "layout" ? next.route.kind === "ok" : next.page === page) notify();
          });
        },
        getSnapshot() {
          const { locale, l } = get(ready);
          return { locale, l, setLocale };
        },
        setLocale,
      };
    },
  };
}
