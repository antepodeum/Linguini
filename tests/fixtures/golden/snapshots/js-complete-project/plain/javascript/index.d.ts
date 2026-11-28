import type { Locale } from "./locale.js";
export {
  locales,
  baseLocale,
  localeDirections,
  isLocale,
  normalizeLocale,
  getTextDirection,
} from "./locale.js";
export type { Locale, TextDirection } from "./locale.js";
export type * from "./shared.js";
import type { LinguiniMessages } from "./messages.js";
export type { LinguiniMessages } from "./messages.js";

export declare const localeModules: Partial<Record<Locale, LinguiniMessages>>;

export declare const localeLoaders: Record<Locale, () => Promise<LinguiniMessages>>;

type LinguiniLanguage = Locale;
export type Linguini = LinguiniMessages;

type LinguiniLanguageInput = LinguiniLanguage;

export type LinguiniProviderOptions = {
  getLocale?: () => LinguiniLanguageInput;
  resolveLanguage?: () => LinguiniLanguageInput;
};

export declare function prepareLinguini(language: LinguiniLanguageInput): Promise<Linguini>;

export declare function createLinguini(language: LinguiniLanguageInput): Linguini;

export declare function createLinguiniProvider(options?: LinguiniProviderOptions): Linguini;

export declare function configureLinguini(options: {
  language: LinguiniLanguageInput | (() => LinguiniLanguageInput);
}): Linguini;

export declare const lgl: Linguini;
//# sourceMappingURL=index.d.ts.map
