import { createContext, useContext } from "react";

/** Share a router-owned locale without creating a second navigation store. */
export function createLocaleContext<Locale extends string>(
  { baseLocale, isLocale }: { baseLocale: NoInfer<Locale>; isLocale(value: unknown): value is Locale },
) {
  const Context = createContext<Locale | undefined>(undefined);

  function resolveLocale(value: unknown): Locale {
    return isLocale(value) ? value : baseLocale;
  }

  function useLocale(): Locale {
    const locale = useContext(Context);
    if (locale === undefined) throw new Error("useLocale requires a LocaleProvider");
    return locale;
  }

  return { LocaleProvider: Context.Provider, resolveLocale, useLocale };
}
