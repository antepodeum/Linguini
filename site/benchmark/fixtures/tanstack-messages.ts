import { createServerFn } from "@tanstack/react-start";
import { isLocale } from "../generated/locale.js";
import { layoutMessages, pageMessages } from "./messages.server";

export const loadMessages = createServerFn({ method: "GET" })
  .validator((path: string) => {
    if (typeof path !== "string") throw new TypeError("Expected a route path");
    return path;
  })
  .handler(({ data }): Record<string, string> => {
    const [, locale, slug, ...rest] = data.split("/");
    if (!isLocale(locale)) throw new RangeError("Invalid locale");
    const page = slug || "home";
    const key = !rest.some(Boolean) && Object.hasOwn(pageMessages, page)
      ? page as keyof typeof pageMessages
      : "not_found";
    return { ...layoutMessages(locale), ...pageMessages[key](locale) };
  });
