import type { LinguiniLocaleRuntime, LinguiniWebEnvironment, LinguiniWebLocale, LinguiniWebOptions } from "./types.js";
import { normalizeOptions } from "./options.js";
import { excludesBeforeLocalization } from "./routes.js";
import { routingFromOptions } from "./routing.js";
import { resolveBaseUrl, parseUrl, isInternalHttpUrl, localizeParsedUrl } from "./url.js";

export function createWebLocaleI18n<Locale extends string>(
    runtime: LinguiniLocaleRuntime<Locale>,
    options: LinguiniWebOptions = {},
    environment: LinguiniWebEnvironment = {},
): LinguiniWebLocale<Locale> {
    const sources = options.locale?.sources ?? [];
    const normalized = normalizeOptions(runtime.baseLocale, options, environment, sources);
    const routing = routingFromOptions(runtime, normalized);
    const { matchLocale } = routing;

    function resolveLocaleSync(input: Record<string, unknown> = {}): Locale {
        for (const source of sources) {
            const resolved = source.resolve(input, { locales: runtime.locales, baseLocale: runtime.baseLocale, matchLocale, options: normalized });
            if (resolved !== undefined)
                return resolved;
        }
        return runtime.baseLocale;
    }

    function getCanonicalRedirect(url: string | URL, locale: Locale, input: Record<string, unknown> = {}): string | undefined {
        if (normalized.routing.localePrefix === "never" || normalized.routing.canonical === "preserve")
            return undefined;
        const base = resolveBaseUrl(normalized, input);
        const parsed = parseUrl(url, base);
        if (excludesBeforeLocalization(normalized.routes.exclude, parsed))
            return undefined;
        const resolved = matchLocale(locale) ?? runtime.baseLocale;
        if (!isInternalHttpUrl(parsed, base.origin))
            return undefined;
        const originalPath = parsed.pathname;
        localizeParsedUrl(parsed, resolved, normalized, runtime);
        return parsed.pathname === originalPath ? undefined : `${parsed.pathname}${parsed.search}${parsed.hash}`;
    }

    return Object.assign(routing, {
        resolveLocale: async (input = {}) => resolveLocaleSync(input),
        resolveLocaleSync,
        getCanonicalRedirect,
    });
}
