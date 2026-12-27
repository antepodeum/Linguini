import { renderToString } from "vue/server-renderer";
import { app } from "./app";
import type { Locale } from "./catalog";

export async function render(locale: Locale) {
  return renderToString(await app(locale));
}
