/** Render grouped ESM modules relative to the generated root, retaining the catalog declarations. */
export declare function groupCatalogModules(
  groups: Readonly<Record<string, readonly string[]>>,
  locales: readonly string[],
  baseLocale: string,
): Map<string, string>;
