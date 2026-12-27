import { createFileRoute } from "@tanstack/react-router";
import { useLinguini } from "../../i18n";

export const Route = createFileRoute("/$locale/")({ component: Page });

function Page() {
  const { l, locale, setLocale } = useLinguini();
  return <main>
    <p>{l.hello("Ada")}</p>
    <button onClick={() => setLocale(locale === "fr" ? "en" : "fr")}>{l.hello({ name: "Ada" })}</button>
  </main>;
}
