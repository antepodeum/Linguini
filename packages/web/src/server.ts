import { createLocaleSwitchResolver, type LocaleSwitchRouteOptions } from './switch-route.js';
export { createLocaleSwitchResolver } from './switch-route.js';
export type { LocaleSwitchRouteOptions, LocaleSwitchResolution } from './switch-route.js';
import { cookieAttributes, serializeLocaleCookie } from './cookie.js';
import type { CookieWriteOptions, LinguiniWebLocale } from './types.js';

export function persistLocaleCookie<Locale extends string>(web: LinguiniWebLocale<Locale>, target: unknown, locale: NoInfer<Locale>, input: CookieWriteOptions = {}) {
    const sink = target as {
        headers?: Pick<Headers, 'append'>;
        cookies?: {
            set(name: string, value: string, options?: Record<string, unknown>): void;
        };
    };
    const cookies = sink.cookies;
    const set = cookies?.set;
    if (set) {
        set.call(cookies, web.options.cookie.name, locale, cookieAttributes(web.options, input));
    }
    else {
        sink.headers?.append?.('set-cookie', serializeLocaleCookie(web, locale, input));
    }
}

export function createLocaleSwitchHandler<Locale extends string>(web: LinguiniWebLocale<Locale>, options: LocaleSwitchRouteOptions = {}): (event: { url: URL; request: Request }) => Response | undefined {
    const resolveSwitch = createLocaleSwitchResolver(web, options);
    return event => {
        if (web.shouldExclude(event.url)) return;
        const selected = resolveSwitch(event);
        if (!selected) return;
        const response = new Response(null, { status: selected.status, headers: { location: selected.location } });
        if (web.options.locale.switch.writesCookie) {
            persistLocaleCookie(web, response, selected.locale, { origin: event.url.origin });
        }
        return response;
    };
}
