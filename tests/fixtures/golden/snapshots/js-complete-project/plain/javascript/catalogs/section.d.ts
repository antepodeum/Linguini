declare const catalog: {
  readonly baseLocale: "en";
  readonly sources: {
    readonly en: () => Promise<typeof import("../locales/en/section.js")>;
    readonly fr: () => Promise<typeof import("../locales/fr/section.js")>;
  };
};
export default catalog;
//# sourceMappingURL=section.d.ts.map
