import { createFileRoute } from "@tanstack/react-router";
import { useLinguini } from "../../i18n";

export const Route = createFileRoute("/$locale/products/$id")({ component: Product });

function Product() {
  const { id } = Route.useParams();
  const { locale, l, setLocale } = useLinguini();
  return <main>
    <p>{l.hello(id)}</p>
    <button onClick={() => setLocale(locale === "fr" ? "en" : "fr")}>{l.hello(id)}</button>
  </main>;
}
