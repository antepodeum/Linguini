declare const catalog: {
  readonly baseLocale: "ru";
  readonly sources: {
    readonly ru: () => Promise<typeof import("../locales/ru/email_input.js")>;
  };
};
export default catalog;
