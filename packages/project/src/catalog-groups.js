// Render alongside the compiler's catalogs/ and locales/ directories. Each
// consumer selects one named export so isolated builds can drop its siblings.
export function groupCatalogModules(groups, locales, baseLocale) {
  const files = new Map();
  const seen = new Set();
  const languages = new Set(locales);
  if (!languages.has(baseLocale)) throw new RangeError("Missing base locale");
  for (const locale of languages) {
    if (typeof locale !== "string" || !/^[a-zA-Z0-9]+(?:-[a-zA-Z0-9]+)*$/.test(locale)) {
      throw new RangeError("Invalid locale");
    }
  }
  for (const [group, names] of Object.entries(groups)) {
    if (!/^[a-zA-Z0-9_-]+$/.test(group) || !Array.isArray(names) || !names.length) {
      throw new RangeError("Invalid catalog group");
    }
    for (const name of names) {
      if (typeof name !== "string" || !/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(name) || seen.has(name)) {
        throw new RangeError(`Invalid or repeated catalog namespace: ${name}`);
      }
      seen.add(name);
      files.set(`grouped/${name}.d.ts`, `export { default } from "../catalogs/${name}.js";\n`);
    }
    if (names.length === 1) {
      files.set(`grouped/${names[0]}.js`, `export { default } from "../catalogs/${names[0]}.js";\n`);
      continue;
    }
    for (const locale of languages) {
      const exports = names.map(name =>
        `export * as _${name} from "../../locales/${locale}/${name}.js";\n`
      );
      files.set(`groups/${group}/${locale}.js`, exports.join(""));
    }
    for (const name of names) {
      const loaders = Array.from(languages, locale =>
        `    "${locale}": () => import("../groups/${group}/${locale}.js").then(m => m._${name}),\n`
      );
      files.set(`grouped/${name}.js`,
        `export default /** @type {const} */ ({\n  baseLocale: "${baseLocale}",\n  sources: {\n${loaders.join("")}  },\n});\n`);
    }
  }
  return files;
}
