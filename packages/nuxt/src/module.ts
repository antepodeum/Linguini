import { addImports, addPlugin, createResolver, defineNuxtModule, resolvePath } from "@nuxt/kit";

interface ModuleOptions {
  config?: string;
}

export default defineNuxtModule<ModuleOptions>({
  meta: { name: "@antepodeum/linguini-nuxt", configKey: "linguini", compatibility: { nuxt: "^4.0.0" } },
  async setup(options, nuxt) {
    const config = await resolvePath(options.config ?? "~/i18n");
    nuxt.options.alias["#linguini/config"] = config;
    nuxt.options.build.transpile.push("@antepodeum/linguini-nuxt");
    addImports({ name: "useLinguini", from: config });
    addPlugin(createResolver(import.meta.url).resolve("./plugin.js"));
  },
});
