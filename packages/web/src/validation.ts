import type { CookieOptions, StorageOptions, LinguiniWebOptions, LocaleResolver, LocaleSource } from './types.js';

export function validateOrigin(origin: string | URL | undefined): void {
    if (origin === undefined) return;
    try {
        const url = new URL(String(origin));
        if ((url.protocol === 'http:' || url.protocol === 'https:') && !url.username && !url.password) return;
    } catch {
        // A configured origin must be absolute; request URLs keep their own handling.
    }
    throw new TypeError('Invalid web environment origin');
}

export function validateSources(sources: readonly LocaleResolver[]): LocaleSource[] {
    const ids = new Set<LocaleSource>();
    for (const source of sources) {
        if (!source || typeof source.resolve !== 'function' || typeof source.server !== 'boolean'
            || !['path', 'cookie', 'local-storage', 'accept-language'].includes(source.id)) {
            throw new TypeError('Locale sources must be runtime resolver capabilities');
        }
        if (ids.has(source.id))
            throw new TypeError(`Duplicate locale source: ${source.id}`);
        ids.add(source.id);
    }
    return [...ids];
}

export function validateCookieAttributes(cookie: CookieOptions): void {
    if (cookie.maxAge !== undefined && (!Number.isSafeInteger(cookie.maxAge) || cookie.maxAge <= 0)) {
        throw new TypeError('Locale cookie maxAge must be a positive integer in seconds');
    }
    if (cookie.secure !== undefined && cookie.secure !== 'auto' && typeof cookie.secure !== 'boolean') {
        throw new TypeError('Locale cookie secure must be boolean or auto');
    }
    if (cookie.sameSite === 'none' && cookie.secure !== true) {
        throw new TypeError('SameSite=None requires a secure locale cookie');
    }
    if (cookie.httpOnly !== undefined && typeof cookie.httpOnly !== 'boolean') {
        throw new TypeError('Locale cookie httpOnly must be boolean');
    }
}

export function validateOptions(options: LinguiniWebOptions, cookie: CookieOptions, storage: StorageOptions): void {
    if (options.routing?.localePrefix !== undefined
        && !['always', 'except-default', 'never'].includes(options.routing.localePrefix)) {
        throw new TypeError('Invalid locale prefix policy');
    }
    if (options.routing?.canonical !== undefined && !['redirect', 'preserve'].includes(options.routing.canonical)) {
        throw new TypeError('Invalid canonical URL policy');
    }
    if (cookie) {
        if (cookie.name !== undefined && (typeof cookie.name !== 'string' || !/^[!#$%&'*+\-.^_`|~0-9A-Za-z]+$/.test(cookie.name))) {
            throw new TypeError('Invalid locale cookie name');
        }
        if (cookie.path !== undefined
            && (typeof cookie.path !== 'string' || !cookie.path.startsWith('/') || /[\x00-\x1f\x7f;]/.test(cookie.path))) {
            throw new TypeError('Locale cookie path must be absolute');
        }
        if (cookie.domain !== undefined && (typeof cookie.domain !== 'string' || cookie.domain.length > 253
            || cookie.domain.split('.').some(label => !/^[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?$/.test(label)))) {
            throw new TypeError('Invalid locale cookie domain');
        }
        if (cookie.sameSite !== undefined && !['lax', 'strict', 'none'].includes(cookie.sameSite)) {
            throw new TypeError('Invalid locale cookie SameSite policy');
        }
        validateCookieAttributes(cookie);
    }
    const plan = options.locale?.switch;
    if (plan !== undefined && (!plan || typeof plan.writesPath !== 'boolean'
        || typeof plan.writesCookie !== 'boolean' || typeof plan.writesLocalStorage !== 'boolean')) {
        throw new TypeError('Invalid locale switch plan');
    }
    if (storage.key !== undefined && (typeof storage.key !== 'string' || !storage.key || /[\x00-\x1f\x7f-\x9f]/.test(storage.key))) {
        throw new TypeError('Invalid locale storage key');
    }
    if (options.links?.mode !== undefined && !['manual', 'runtime', 'transform'].includes(options.links.mode)) {
        throw new TypeError('Invalid link localization mode');
    }
    const exclude = options.routes?.exclude;
    if (exclude === undefined) return;
    if (!Array.isArray(exclude)) throw new TypeError('Route exclusions must be an array');
    for (const pattern of exclude) {
        if (typeof pattern === 'function' || pattern instanceof RegExp) continue;
        if (typeof pattern !== 'string' || !pattern.startsWith('/') || pattern.startsWith('//') || /[?#]/.test(pattern)) {
            throw new TypeError('Route exclusions must be absolute paths, regular expressions or predicates');
        }
    }
}
