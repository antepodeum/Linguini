"use client";
import { createNextClient } from "@antepodeum/linguini-next/client";
import { catalog } from "../../catalog";

const { LinguiniProvider, useLinguini } = createNextClient(catalog);

function Button() {
  const { l, locale, setLocale } = useLinguini();
  return <button onClick={() => setLocale(locale === "fr" ? "en" : "fr")}>{l.hello({ name: "Ada" })}</button>;
}

export function Switch() {
  return <LinguiniProvider><Button /></LinguiniProvider>;
}
