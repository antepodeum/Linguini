import { hydrate } from "svelte";
import { catalog, type Locale } from "./catalog";
import App from "./App.svelte";

const initial = document.documentElement.lang as Locale;
await catalog.prepareLinguini(initial);
hydrate(App, { target: document.querySelector("main")!, props: { initial } });
