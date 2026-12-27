"use client";
import { createNextClient } from "@antepodeum/linguini-next/client";
import { createCatalog } from "@antepodeum/linguini-web/catalog";

const catalog = createCatalog("en", { en: () => ({ home: "Home" }) });
const { LinguiniProvider, useLinguini } = createNextClient(catalog);

function Example() {
  return <>{useLinguini().l.home}</>;
}

export default function EmptyComponent() {
  return <LinguiniProvider><Example /></LinguiniProvider>;
}
