export const locales = /** @type {const} */ (["ru"]);
export const baseLocale = "ru";

export const localeDirections = /** @type {const} */ ({
  ru: "ltr",
});

/** @typedef {(typeof locales)[number]} Locale */
/** @typedef {"ltr" | "rtl"} TextDirection */

const localeResolution = /** @type {Readonly<Record<string, Locale>>} */ (/** @type {unknown} */ ({
  __proto__: null,
  "ru": "ru",
  "ru-by": "ru",
  "ru-cyrl": "ru",
  "ru-kg": "ru",
  "ru-kz": "ru",
  "ru-md": "ru",
  "ru-ru": "ru",
  "ru-ua": "ru",
  "rus": "ru",
}));

/**
 * @param {unknown} locale
 * @returns {locale is Locale}
 */
export function isLocale(locale) {
  return typeof locale === "string" && normalizeLocale(locale) === locale;
}

/**
 * @param {unknown} locale
 * @returns {Locale | undefined}
 */
export function normalizeLocale(locale) {
  if (typeof locale !== "string") return undefined;
  return localeResolution[locale.toLowerCase()];
}

/**
 * @param {Locale} locale
 * @returns {TextDirection}
 */
export function getTextDirection(locale) {
  return localeDirections[normalizeLocale(locale) ?? baseLocale];
}
