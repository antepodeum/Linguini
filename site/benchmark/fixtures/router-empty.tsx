"use client";
import { createRouterAdapter } from "@antepodeum/linguini-ROUTER";
import { createCatalog } from "@antepodeum/linguini-web/catalog";

const catalog = createCatalog("en", { en: () => ({ home: "Home" }) });
const { LinguiniProvider, useLinguini } = createRouterAdapter(catalog);

function Example() {
  return <>{useLinguini().l.home}</>;
}

export default function EmptyComponent() {
  return <LinguiniProvider><Example /></LinguiniProvider>;
}
