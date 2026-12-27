import { createNextLinguini } from "@antepodeum/linguini-next";
import { catalog } from "../../../catalog";

const { getLinguini } = createNextLinguini(catalog);

export default async function Account({ params, searchParams }: PageProps<"/[locale]/account">) {
  const { l } = await getLinguini(params);
  const { name } = await searchParams;
  return <p>{l.hello(typeof name === "string" ? name : "Ada")}</p>;
}
