import { createReactLinguini } from "@antepodeum/linguini-react";
import { catalog, type Locale } from "./catalog";

const { LinguiniProvider, useLinguini } = createReactLinguini(catalog);

function Greeting() {
  const { l, locale, setLocale } = useLinguini();
  return <button onClick={() => setLocale(locale === "fr" ? "en" : "fr")}>{l.hello("Ada")}</button>;
}

export function App({ locale }: { locale: Locale }) {
  return <LinguiniProvider locale={locale}><Greeting /></LinguiniProvider>;
}
