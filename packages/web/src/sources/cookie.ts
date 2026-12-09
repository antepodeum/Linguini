import type { CookieOptions, LocaleResolutionContext, LocaleResolver } from "../types.js";
export function resolveCookieLocale<Locale extends string>(input: Record<string, unknown>, options: {
    cookie: {
        name: string;
    };
}, matchLocale: (value: unknown) => Locale | undefined): Locale | undefined {
    const getCookie = input.getCookie;
    if (typeof getCookie === 'function') return matchLocale(getCookie(options.cookie.name));
    const header = String(input.cookie ?? "");
    const name = options.cookie.name;
    let start = 0;
    while (start < header.length) {
        const separator = header.indexOf(";", start);
        const pair = header.slice(start, separator < 0 ? undefined : separator).trim();
        const equals = pair.indexOf("=");
        if ((equals < 0 ? pair : pair.slice(0, equals)) === name) {
            try {
                return matchLocale(decodeURIComponent(equals < 0 ? "" : pair.slice(equals + 1)));
            } catch {
                return undefined;
            }
        }
        if (separator < 0) break;
        start = separator + 1;
    }
    return undefined;
}

export function cookieLocale(options: CookieOptions = {}): LocaleResolver {

    function resolve<Locale extends string>(input: Record<string, unknown>, context: LocaleResolutionContext<Locale>): Locale | undefined {
        return resolveCookieLocale(input, context.options, context.matchLocale);
    }
    return Object.freeze({ id: "cookie", server: true, resolve, cookie: Object.freeze({ ...options }) });
}
