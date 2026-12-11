import type { LinguiniWebEnvironment, LinguiniWebRouting, LinguiniWebOptions, LocaleResolver, LocaleSwitchPlan } from "./types.js";
import { normalizeBasePath } from "./url.js";
import { validateOptions, validateSources, validateOrigin } from "./validation.js";

const DEFAULT_COOKIE_MAX_AGE = 60 * 60 * 24 * 365;

export function normalizeOptions(
    baseLocale: string, options: LinguiniWebOptions, environment: LinguiniWebEnvironment,
    resolvers: readonly LocaleResolver[],
): LinguiniWebRouting["options"] {
    const sources = validateSources(resolvers);
    const cookie = {...options.cookie, ...resolvers.find(source => source.id === "cookie")?.cookie};
    const storage = {...options.localStorage, ...resolvers.find(source => source.id === "local-storage")?.localStorage};
    const locale = { sources, switch: options.locale?.switch ?? localeSwitchFromSources(sources) };
    return normalizeRoutingOptions(baseLocale, options, environment, locale, cookie, storage);
}

export function normalizeRoutingOptions(
    baseLocale: string, options: LinguiniWebOptions, environment: LinguiniWebEnvironment,
    locale: LinguiniWebRouting["options"]["locale"] = {
        sources: [],
        switch: options.locale?.switch ?? { writesPath: false, writesCookie: false, writesLocalStorage: false },
    },
    cookie = {...options.cookie}, storage = {...options.localStorage},
): LinguiniWebRouting["options"] {
    validateOptions(options, cookie, storage);
    const base = normalizeBasePath(environment.base ?? "");
    const origin = environment.origin;
    validateOrigin(origin);
    const cookiePath = cookie.path === "auto" || cookie.path === undefined
        ? base || "/"
        : cookie.path;
    const secure = cookie.secure ?? "auto";
    return {
        routing: {
            localePrefix: options.routing?.localePrefix ?? "except-default",
            canonical: options.routing?.canonical ?? "redirect",
        },
        locale,
        cookie: {
            name: cookie.name ?? "LINGUINI_LOCALE",
            path: cookiePath,
            domain: cookie.domain,
            maxAge: cookie.maxAge ?? DEFAULT_COOKIE_MAX_AGE,
            sameSite: cookie.sameSite ?? "lax",
            secure,
            httpOnly: Boolean(cookie.httpOnly ?? false),
        },
        localStorage: { key: storage.key ?? "LINGUINI_LOCALE" },
        links: { mode: options.links?.mode ?? "runtime" },
        routes: { exclude: options.routes?.exclude ?? [] },
        environment: { base, origin },
        baseLocale,
    };
}

function localeSwitchFromSources(sources: readonly string[]): LocaleSwitchPlan {
    return {
        writesPath: sources.includes("path"),
        writesCookie: sources.includes("cookie"),
        writesLocalStorage: sources.includes("local-storage"),
    };
}
