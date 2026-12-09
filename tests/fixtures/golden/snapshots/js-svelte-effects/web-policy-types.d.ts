import type {
  LinguiniLocaleRuntime, LinguiniWebEnvironment, LinguiniWebLocale, LinguiniWebOptions, LocaleSource,
} from "../../../../../packages/web/src/types.js";

export type { LinguiniWebLocale };

type FixtureLocalePolicy = Omit<NonNullable<LinguiniWebOptions["locale"]>, "sources"> & {
  sources?: readonly LocaleSource[];
};
type FixtureWebOptions = Omit<LinguiniWebOptions, "locale"> & {
  locale?: FixtureLocalePolicy;
};

export declare function createWebLocaleI18n<Locale extends string>(
  runtime: LinguiniLocaleRuntime<Locale>,
  options?: FixtureWebOptions,
  environment?: LinguiniWebEnvironment,
): LinguiniWebLocale<Locale>;
