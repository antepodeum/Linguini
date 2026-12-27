import { renderToString, generateHydrationScript } from "solid-js/web";
import { App } from "./app";
import { catalog, type Locale } from "./catalog";

export async function render(locale: Locale) {
  await catalog.prepareLinguini(locale);
  return renderToString(() => <App locale={locale} />) + generateHydrationScript();
}
