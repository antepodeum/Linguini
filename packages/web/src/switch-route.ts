export interface LocaleSwitchRouteOptions {
  path?: string;
  returnQuery?: string;
  status?: 301 | 302 | 303 | 307 | 308;
}

export interface LocaleSwitchResolution<Locale extends string> {
    locale: Locale;
    location: string;
    status: NonNullable<LocaleSwitchRouteOptions['status']>;
}

export function createLocaleSwitchResolver<Locale extends string>(web: import('./index.js').LinguiniWebLocale<Locale>, options: LocaleSwitchRouteOptions = {}): (event: {
    url: URL;
    request: Request;
}) => LocaleSwitchResolution<Locale> | undefined {
    const path = options.path ?? '/_linguini/locale/{locale}';
    const marker = '{locale}';
    const position = path.indexOf(marker);
    const returnQuery = options.returnQuery ?? 'return';
    const status = options.status ?? 303;
    if (!path.startsWith('/') || path.startsWith('//') || position < 0
        || path.indexOf(marker, position + marker.length) !== -1 || /[?#]/.test(path)
        || path.split('/').includes('..') || !/^[A-Za-z0-9_-]+$/.test(returnQuery)
        || ![301, 302, 303, 307, 308].includes(status)) {
        throw new TypeError('Invalid locale switch route');
    }
    const writesPath = web.options.locale.switch.writesPath && web.options.routing.localePrefix !== 'never';
    if (!writesPath && !web.options.locale.switch.writesCookie) {
        throw new TypeError('A locale switch endpoint requires path or cookie persistence');
    }
    const prefix = web.options.environment.base + path.slice(0, position);
    const suffix = path.slice(position + marker.length);
    return function resolveLocaleSwitch({ url, request }) {
        if (!url.pathname.startsWith(prefix) || (suffix && !url.pathname.endsWith(suffix)))
            return undefined;
        const encoded = url.pathname.slice(prefix.length, suffix ? -suffix.length : undefined);
        if (!encoded || encoded.includes('/'))
            return undefined;
        let locale;
        try {
            locale = web.matchLocale(decodeURIComponent(encoded));
        }
        catch {
            return undefined;
        }
        if (!locale)
            return undefined;
        const target = sameOriginPath(url.searchParams.get(returnQuery), url.origin)
            ?? sameOriginPath(request.headers.get('referer'), url.origin)
            ?? (web.options.environment.base || '/');
        const input = { url, currentUrl: url, origin: url.origin, headers: request.headers };
        const location = writesPath && !web.shouldExclude(target, input)
            ? web.localizeHref(target, locale, input)
            : target;
        return { locale, location, status };
    };
}

function sameOriginPath(value: string | null, origin: string): string | undefined {
    if (!value)
        return undefined;
    let decoded = value;
    for (let depth = 0; depth < 3; depth += 1) {
        if (decoded.includes('\\') || decoded.startsWith('//'))
            return undefined;
        try {
            const next = decodeURIComponent(decoded);
            if (next === decoded)
                break;
            decoded = next;
        }
        catch {
            return undefined;
        }
    }
    try {
        const parsed = new URL(value, origin);
        return parsed.origin === origin ? `${parsed.pathname}${parsed.search}${parsed.hash}` : undefined;
    }
    catch {
        return undefined;
    }
}
