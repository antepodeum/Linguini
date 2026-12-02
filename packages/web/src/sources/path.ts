import type { LocaleResolver } from "../types.js";
import { matchExactLocale, stripBasePath } from "../url.js";

export function pathLocale(): LocaleResolver {
    return Object.freeze<LocaleResolver>({
        id: "path",
        server: true,
        resolve(input, { options, locales }) {
            const value = input.url;
            if (!value) return undefined;
            let parsed: URL;
            try {
                parsed = new URL(String(value), "http://localhost");
            } catch {
                return undefined;
            }
            const path = stripBasePath(parsed.pathname, options.environment.base);
            const firstSegment = /^\/*([^/]+)/.exec(path)?.[1];
            return matchExactLocale(locales, firstSegment);
        },
    });
}
