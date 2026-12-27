import { hydrate } from "solid-js/web";
import { App } from "./app";
import { catalog, type Locale } from "./catalog";

const locale = document.documentElement.lang as Locale;
await catalog.prepareLinguini(locale);
hydrate(() => <App locale={locale} />, document.querySelector("main")!);
