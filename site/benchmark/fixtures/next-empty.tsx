"use client";
import { useNextLocale } from "@antepodeum/linguini-next/client";
import { createMessageContext } from "@antepodeum/linguini-react/router";

const { MessagesProvider, useMessages } = createMessageContext<{ title: string }>();

function Example() {
  const { locale, setLocale } = useNextLocale(["en", "fr"]);
  return <button onClick={() => setLocale(locale === "en" ? "fr" : "en")}>{useMessages().title}</button>;
}

export default function EmptyComponent() {
  return <MessagesProvider value={{title: "Title"}}><Example /></MessagesProvider>;
}
