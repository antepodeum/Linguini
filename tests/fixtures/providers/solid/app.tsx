import { createSolidLinguini } from "@antepodeum/linguini-solid";
import { catalog, type Locale } from "./catalog";

const { LinguiniProvider, useLinguini } = createSolidLinguini(catalog);

function Greeting() {
  const current = useLinguini();
  return <button onClick={() => current().setLocale(current().locale === "fr" ? "en" : "fr")}>
    {current().l.hello("Ada")}
  </button>;
}

export function App(props: { locale: Locale }) {
  return <LinguiniProvider locale={props.locale}><Greeting /></LinguiniProvider>;
}
