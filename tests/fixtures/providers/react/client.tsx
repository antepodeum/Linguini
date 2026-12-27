import { hydrateRoot } from "react-dom/client";
import { App } from "./app";
import { catalog, type Locale } from "./catalog";

const locale = document.documentElement.lang as Locale;
await catalog.prepareLinguini(locale);
hydrateRoot(document.querySelector("main")!, <App locale={locale} />);
