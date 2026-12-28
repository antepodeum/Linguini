import { createLocaleContext } from "@antepodeum/linguini-react";
import { baseLocale, isLocale } from "../generated/locale.js";

export const { LocaleProvider, resolveLocale, useLocale } = createLocaleContext({ baseLocale, isLocale });
