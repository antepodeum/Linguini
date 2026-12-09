import type { LinguiniWebLocale } from "./plain-all/web.js";

export declare function startRuntimeLinkLocalization<Locale extends string>(
  web: LinguiniWebLocale<Locale>,
  getLocale: () => Locale,
): { refresh(): void; destroy(): void } | undefined;
