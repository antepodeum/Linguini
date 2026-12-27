import { createNextLinguini } from "@antepodeum/linguini-next";
import { catalog } from "../../catalog";
import { Switch } from "./switch";

const { getLinguini } = createNextLinguini(catalog);

export default async function Page({ params }: PageProps<"/[locale]">) {
  const { l } = await getLinguini(params);
  return <main><p>{l.hello("Ada")}</p><Switch /></main>;
}
