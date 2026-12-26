import type { CookieWriteOptions, LinguiniWebRouting } from './types.js';
import { resolveCookieSecure } from './url.js';
import { validateCookieAttributes } from './validation.js';

export function cookieAttributes(options: LinguiniWebRouting["options"], input: CookieWriteOptions) {
    const { path, domain, maxAge, sameSite, httpOnly } = options.cookie;
    const attributes = {
        path, domain,
        maxAge: input.maxAge ?? maxAge,
        sameSite,
        secure: resolveCookieSecure(options, input),
        httpOnly: input.httpOnly ?? httpOnly,
    };
    validateCookieAttributes(attributes);
    return attributes;
}

/** Serialize normalized application policy without depending on request or message adapters. */
export function serializeLocaleCookie<Locale extends string>(web: LinguiniWebRouting<Locale>, locale: NoInfer<Locale>, input: CookieWriteOptions = {}): string {
    const cookie = cookieAttributes(web.options, input);
    const parts = [`${web.options.cookie.name}=${encodeURIComponent(locale)}`];
    parts.push(`Max-Age=${cookie.maxAge}`);
    parts.push(`Path=${cookie.path}`);
    if (cookie.domain)
        parts.push(`Domain=${cookie.domain}`);
    parts.push(`SameSite=${cookie.sameSite}`);
    if (cookie.secure)
        parts.push('Secure');
    if (cookie.httpOnly)
        parts.push('HttpOnly');
    return parts.join('; ');
}
