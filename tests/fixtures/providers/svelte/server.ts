import { render as renderComponent } from "svelte/server";
import { catalog, type Locale } from "./catalog";
import App from "./App.svelte";

export async function render(initial: Locale) {
  await catalog.prepareLinguini(initial);
  return renderComponent(App, { props: { initial } }).body;
}
