import { createRouterLinguini } from "@antepodeum/linguini-react/router";
import type { ReactNode } from "react";
import { useLocation, useNavigate } from "react-router-dom";
import { pageCatalog } from "./client";
import { locales, pageKey, type Locale } from "./messages";

const { LinguiniProvider, prepare, useLinguini } = createRouterLinguini(pageCatalog("home"));
export { useLinguini };

function route(path: string) {
  const page = pageKey(path);
  if (page === "not_found") return;
  const code = path.split("/")[1] as Locale;
  const locale = locales.includes(code) ? code : "en";
  return { locale, source: pageCatalog(page) };
}

export function prepareRoute(path: string) {
  const selected = route(path);
  if (selected) return prepare(selected.locale, selected.source);
}

export function RouteProvider({ children }: { children: ReactNode }) {
  const { pathname, search, hash } = useLocation();
  const navigate = useNavigate();
  const selected = route(pathname);
  if (!selected) return children;
  const setLocale = (locale: Locale) => navigate({
    pathname: pathname.replace(/^\/[^/]+/, "/" + locale), search, hash,
  });
  return <LinguiniProvider {...selected} setLocale={setLocale}>{children}</LinguiniProvider>;
}
