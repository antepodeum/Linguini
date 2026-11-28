import { createLocaleSwitchResolver, type LocaleSwitchRouteOptions } from './switch-route.js';
export { createLocaleSwitchResolver } from './switch-route.js';
export type { LocaleSwitchRouteOptions, LocaleSwitchResolution } from './switch-route.js';
import { serializeLocaleCookie } from './cookie.js';
import { resolveCookieSecure } from './url.js';

export function persistLocaleCookie<Locale extends string>(web: import('./index.js').LinguiniWebLocale<Locale>, target: unknown, locale: NoInfer<Locale>, input: Record<string, unknown> = {}) {
    const cookie = serializeLocaleCookie(web, locale, input);
    const policy = web.options.cookie;
    const sink = target as {
        headers?: Pick<Headers, 'append'>;
        cookies?: {
            set(name: string, value: string, options?: Record<string, unknown>): void;
        };
    };
    if (sink.cookies?.set) {
        sink.cookies.set(policy.name, locale, {
            path: policy.path,
            domain: policy.domain,
            maxAge: input.maxAge ?? policy.maxAge,
            sameSite: policy.sameSite,
            secure: resolveCookieSecure(policy.secure, input, web.options.environment.origin),
            httpOnly: input.httpOnly ?? policy.httpOnly,
        });
    }
    else {
        sink.headers?.append?.('set-cookie', cookie);
    }
}

export function createLocaleSwitchHandler<Locale extends string>(web: import('./index.js').LinguiniWebLocale<Locale>, options: LocaleSwitchRouteOptions = {}): (event: { url: URL; request: Request }) => Response | undefined {
    const resolveSwitch = createLocaleSwitchResolver(web, options);
    return event => {
        const selected = resolveSwitch(event);
        if (!selected) return;
        const response = new Response(null, { status: selected.status, headers: { location: selected.location } });
        if (web.options.locale.switch.writesCookie) {
            persistLocaleCookie(web, response, selected.locale, { origin: event.url.origin });
        }
        return response;
    };
}
