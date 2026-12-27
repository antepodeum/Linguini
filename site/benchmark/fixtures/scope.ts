type Pages = typeof import("../generated/locales/en.js").default;
type WithBanner = Extract<Pages[keyof Pages], { mock_banner: string }>;
export type Scope = Pages & { banner: WithBanner };
