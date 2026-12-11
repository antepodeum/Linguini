import type { LinguiniLocaleRuntime, LinguiniWebRouting } from "./types.js";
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

export function stripLeadingLocale<Locale extends string>(pathname: string, locales: readonly Locale[]): string {
    const parts = pathname.split("/").filter(Boolean);
    return matchExactLocale(locales, parts[0]) ? ensureSlash(parts.slice(1).join("/")) : ensureSlash(parts.join("/"));
}

export function stripBasePath(pathname: string, basePath: string): string {
    const normalizedPath = ensureSlash(pathname);
    if (!basePath) return normalizedPath;
    if (normalizedPath === basePath) return "/";
    return normalizedPath.startsWith(`${basePath}/`) ? normalizedPath.slice(basePath.length) : normalizedPath;
}

export function joinPath(...parts: (string | undefined)[]): string {
    const joined = parts
        .filter((part) => part !== undefined && part !== "")
        .map((part) => String(part).replace(/^\/+|\/+$/g, ""))
        .filter(Boolean)
        .join("/");
    return `/${joined}`.replace(/\/+/g, "/");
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

export function resolveCookieSecure(options: LinguiniWebRouting<string>["options"], input: Record<string, unknown>): boolean {
    const override = input.secure;
    if (typeof override === "boolean")
        return override;
    const policy = options.cookie.secure;
    if (policy !== "auto")
        return policy;
    return resolveEnvironmentProtocol((input.origin as string | URL | undefined) ?? options.environment.origin) === "https:";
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
    const path = stripBasePath(copy.pathname, options.environment.base);
    // Locale-looking segments remain ordinary application paths in never mode.
    const withoutLocale = options.routing.localePrefix === "never"
        ? path
        : stripLeadingLocale(path, runtime.locales);
    copy.pathname = joinPath(options.environment.base, shouldPrefixLocale(options, locale) ? joinPath("/", locale, withoutLocale) : withoutLocale);
    return copy;
}
