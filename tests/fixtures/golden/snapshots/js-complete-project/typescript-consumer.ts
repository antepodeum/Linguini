import { createLinguini } from "./plain/javascript/index.js";
import type { Linguini, Locale } from "./plain/javascript/index.js";
import section from "./plain/javascript/catalogs/section.js";
import staticSection from "./plain/javascript/catalogs/section.static.js";

const locale: Locale = "fr";
const messages: Linguini = createLinguini(locale);
const greeting: string = messages.hello({ name: "Name" });
const title: string = messages.section.title;
messages.hello("Name");
// @ts-expect-error Required parameter.
messages.hello();
// @ts-expect-error Exact named parameter type.
messages.hello({ name: 42 });
// @ts-expect-error Unknown named properties.
messages.hello({ name: "Name", extra: true });
// @ts-expect-error Locale names remain finite.
createLinguini("de");
void [greeting, title];

async function loadSection(language: Locale) {
  const base: "en" = section.baseLocale;
  const { default: selected } = await section.sources[language]();
  const text: string = selected.section.title;
  // @ts-expect-error The selected namespace cannot read root messages.
  selected.hello("Ada");
  // @ts-expect-error Only generated locales have loaders.
  section.sources.de();
  void [base, text];
}
void loadSection;

const staticTitle: string = staticSection[locale].title;
// @ts-expect-error A static catalog exposes only messages from its namespace.
staticSection.en.hello("Ada");
// @ts-expect-error The locale must be in the project.
staticSection.de.title;
void staticTitle;
