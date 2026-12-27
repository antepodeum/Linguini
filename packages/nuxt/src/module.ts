import { addImports, addPlugin, createResolver, defineNuxtModule, resolvePath } from "@nuxt/kit";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

interface ModuleOptions {
  config?: string;
}

function generatedFiles(root: string) {
  try {
    const text = readFileSync(join(root, ".linguini-generated-manifest"), "utf8");
    const [header, ...paths] = text.split(/\r?\n/);
    if (header === "linguini-generated-v1") return new Set(paths);
  } catch (error) {
    if (!["ENOENT", "ENOTDIR"].includes((error as NodeJS.ErrnoException).code ?? "")) throw error;
  }
  return new Set<string>();
}

export default defineNuxtModule<ModuleOptions>({
  meta: { name: "@antepodeum/linguini-nuxt", configKey: "linguini", compatibility: { nuxt: "^4.0.0" } },
  async setup(options, nuxt) {
    const config = await resolvePath(options.config ?? "~/i18n");
    nuxt.options.alias["#linguini/config"] = config;
    nuxt.options.build.transpile.push("@antepodeum/linguini-nuxt");
    addImports({ name: "useLinguini", from: config });
    addPlugin(createResolver(import.meta.url).resolve("./plugin.js"));

    // Nuxt follows dynamic imports of the global plugin to prefetch their whole
    // dependency trees. Leave the chunks available for actual route loads.
    nuxt.hook("build:manifest", manifest => {
      const roots = new Map<string, Set<string>>();
      const isCatalog = (id: string) => {
        const src = manifest[id]?.src;
        if (!src) return false;
        const path = resolve(nuxt.options.srcDir, src).replaceAll("\\", "/");
        const index = path.lastIndexOf("/locales/");
        if (index < 0) return false;
        const root = path.slice(0, index);
        if (!roots.has(root)) roots.set(root, generatedFiles(root));
        return roots.get(root)?.has(path.slice(index + 1));
      };
      for (const chunk of Object.values(manifest)) {
        if (chunk.dynamicImports) chunk.dynamicImports = chunk.dynamicImports.filter(id => !isCatalog(id));
      }
    });
  },
});
