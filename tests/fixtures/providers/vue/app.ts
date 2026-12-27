import { createSSRApp, h } from "vue";
import { createVueLinguini } from "@antepodeum/linguini-vue";
import { catalog, type Locale } from "./catalog";

const { provideLinguini, useLinguini } = createVueLinguini(catalog);
const Greeting = {
  setup() {
    const current = useLinguini();
    return () => h("button", {
      onClick: () => current.value.setLocale(current.value.locale === "fr" ? "en" : "fr"),
    }, current.value.l.hello("Ada"));
  },
};

export async function app(locale: Locale) {
  await catalog.prepareLinguini(locale);
  return createSSRApp({
    setup() {
      provideLinguini(locale);
      return () => h(Greeting);
    },
  });
}
