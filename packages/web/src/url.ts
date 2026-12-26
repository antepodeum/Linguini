import type { CookieWriteOptions, LinguiniLocaleRuntime, LinguiniWebRouting } from "./types.js";
const FALLBACK_URL = "http://localhost";
const INVALID_URL_MESSAGE = "Linguini: invalid URL";

export function matchLocaleValue<Locale extends string>(locales: readonly Locale[], value: unknown): Locale | undefined {
    if (!Array.isArray(value)) return matchExactLocale(locales, value);
    for (const candidate of value) {
        const locale = matchExactLocale(locales, candidate);
        if (locale) return locale;
    }
    return undefined;
}

export function matchExactLocale<Locale extends string>(locales: readonly Locale[], value: unknown): Locale | undefined {
    if (typeof value !== "string") return undefined;
    const folded = value.toLowerCase();
    return locales.find((locale) => locale.toLowerCase() === folded);
}

export function stripBasePath(pathname: string, basePath: string): string {
    const normalizedPath = ensureSlash(pathname);
    if (!basePath) return normalizedPath;
    if (normalizedPath === basePath) return "/";
    return normalizedPath.startsWith(`${basePath}/`) ? normalizedPath.slice(basePath.length) : normalizedPath;
}

/** Replace the locale segment without changing the route's trailing-slash policy. */
export function routePath(pathname: string, base: string, locales: readonly string[], prefix?: string): string {
    const parts = stripBasePath(pathname, base).split("/").filter(Boolean);
    if (matchExactLocale(locales, parts[0])) parts.shift();
    if (prefix) parts.unshift(prefix);
    const path = parts.length ? base + "/" + parts.join("/") : base;
    return pathname.endsWith("/") ? path + "/" : path || "/";
}

export function ensureSlash(pathname: string): string {
    const value = String(pathname || "/");
    return value.startsWith("/") ? value : `/${value}`;
}

export function shouldPrefixLocale(options: LinguiniWebRouting<string>["options"], locale: string): boolean {
    switch (options.routing.localePrefix) {
        case "always":
            return true;
        case "never":
            return false;
        case "except-default":
        default:
            return locale !== options.baseLocale;
    }
}

export function resolveBaseUrl(options: LinguiniWebRouting<string>["options"], input: Record<string, unknown> = {}): URL {
    const origin = parseUrl(input.origin ?? options.environment.origin ?? browserLocationHref() ?? FALLBACK_URL, FALLBACK_URL);
    const current = input.currentUrl ?? input.url;
    return current === undefined ? origin : parseUrl(current, origin);
}

export function normalizeBasePath(value: string): string {
    const base = value.replace(/^\/+|\/+$/g, "");
    return base ? `/${base}` : "";
}

export function resolveEnvironmentProtocol(origin: string | URL | undefined): string {
    try {
        return parseUrl(origin ?? browserLocationHref() ?? FALLBACK_URL, FALLBACK_URL).protocol;
    }
    catch {
        return "http:";
    }
}

export function resolveCookieSecure(options: LinguiniWebRouting<string>["options"], input: CookieWriteOptions): boolean {
    const override = input.secure;
    if (override !== undefined) {
        if (typeof override !== "boolean") throw new TypeError('Locale cookie secure override must be boolean');
        return override;
    }
    const policy = options.cookie.secure;
    if (policy !== "auto")
        return policy;
    return resolveEnvironmentProtocol(input.origin ?? options.environment.origin) === "https:";
}

export function parseRuntimeUrl(url: string | URL, options: LinguiniWebRouting<string>["options"], input: Record<string, unknown> = {}): URL {
    return parseUrl(url, resolveBaseUrl(options, input));
}

export function parseUrl(value: unknown, base: string | URL): URL {
    try {
        return new URL(String(value), String(base));
    }
    catch {
        throw new TypeError(INVALID_URL_MESSAGE);
    }
}

export function isInternalHttpUrl(url: URL, origin: string): boolean {
    return ["http:", "https:"].includes(url.protocol) && url.origin === origin;
}
export function browserLocationHref() {
    const href = ( globalThis as {
        location?: {
            href?: unknown;
        };
    }).location?.href;
    return typeof href === "string" ? href : undefined;
}

/** Mutate one already parsed internal URL without resolving the environment again. */
export function localizeParsedUrl<Locale extends string>(
    copy: URL,
    locale: Locale,
    options: LinguiniWebRouting<Locale>["options"],
    runtime: Pick<LinguiniLocaleRuntime<Locale>, "locales">,
): URL {
    // Locale-looking segments remain ordinary application paths in never mode.
    const locales = options.routing.localePrefix === "never" ? [] : runtime.locales;
    const prefix = shouldPrefixLocale(options, locale) ? locale : undefined;
    copy.pathname = routePath(copy.pathname, options.environment.base, locales, prefix);
    return copy;
}
