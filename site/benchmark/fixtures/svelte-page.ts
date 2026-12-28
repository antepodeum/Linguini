import { createRouteLinguini } from "@antepodeum/linguini-svelte";
import type { Readable } from "svelte/store";
import { pageCatalog } from "./client";
import type { Locale, Page } from "./messages";
import { isLocale } from "./lib/i18n/config";
import { parsePath } from "./lib/path";

export function bindRoute(pathname: Readable<string>, navigate: (url: string) => void) {
  return createRouteLinguini(pathname, {
    resolve(path) {
      // Bloom redirects the root to /en immediately after importing the router.
      const route = parsePath(path === "/" ? "/en" : path);
      const segment = route.kind === "ok" ? route.locale : path.split("/").filter(Boolean)[0];
      const locale = isLocale(segment) ? segment : "en";
      const page = route.kind === "ok" ? (route.page || "home") as Page : "not_found";
      return { route, locale, catalog: pageCatalog(page), layout: route.kind === "ok" };
    },
    navigate(path, locale: Locale) {
      navigate(path.replace(/^\/[^/]+/, "/" + locale) + location.search + location.hash);
    },
  });
}
