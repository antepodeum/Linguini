import { addRouteMiddleware, createError, useHead, useRoute, useRouter } from "nuxt/app";
import type { Plugin } from "nuxt/app";
import { computed } from "vue";
import { createVueLinguini } from "@antepodeum/linguini-vue";
import type { RoutedCatalog, Translation } from "@antepodeum/linguini-web/catalog";

interface Options<Locale extends string, Messages> {
  param?: string;
  source?: (path: string) => RoutedCatalog<Locale, Messages>;
  direction?: (locale: Locale) => "ltr" | "rtl";
}

export function createNuxtLinguini<Locale extends string, Messages>(
  catalog: RoutedCatalog<Locale, Messages>,
  options: Options<Locale, Messages> = {},
) {
  const { installLinguini, useLinguini } = createVueLinguini(catalog);
  const param = options.param ?? "locale";

  const plugin: Plugin = app => {
    const router = useRouter();
    const key = Symbol("Linguini route");
    const current = router.currentRoute;
    type Value = Translation<Locale, Messages>;

    async function setLocale(locale: Locale) {
      const { name, params, query, hash } = current.value;
      if (!catalog.locales.includes(locale)) throw new RangeError(`Unknown locale: ${locale}`);
      if (params[param] !== locale) {
        await router.push({ name, params: { ...params, [param]: locale }, query, hash });
      }
      return current.value.params[param] as Locale;
    }

    addRouteMiddleware("linguini", async to => {
      if (!(param in to.params)) return;
      const source = options.source?.(to.path) ?? catalog;
      const locale = source.locales.find(item => item === to.params[param]);
      if (!locale) throw createError({ statusCode: 404, statusMessage: "Unknown locale" });
      const l = source.prepareLinguini
        ? await source.prepareLinguini(locale)
        : source.createLinguini(locale);
      // The router publishes the prepared values only on successful navigation.
      to.meta[key] = { locale, l, setLocale } satisfies Value;
    }, { global: true });

    const active = useRoute();
    useHead(() => {
      const locale = (active.meta[key] as Value | undefined)?.locale;
      return locale ? { htmlAttrs: { lang: locale, dir: options.direction?.(locale) } } : {};
    });
    installLinguini(app.vueApp, () => {
      // Nuxt keeps the outgoing page mounted while the incoming page resolves.
      const route = useRoute();
      return computed(() => {
        const value = route.meta[key] as Value | undefined;
        if (!value) throw new Error(`useLinguini requires a [${param}] route`);
        return value;
      });
    });
  };

  return { plugin, useLinguini };
}
