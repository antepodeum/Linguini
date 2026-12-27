import { createSvelteLinguini } from "@antepodeum/linguini-svelte";
import { pageCatalog } from "../client";

const bindings = createSvelteLinguini(pageCatalog("home"));
export const { provideLinguini } = bindings;

type Pages = typeof import("../../generated/locales/en.js").default;
type State = ReturnType<typeof bindings.useLinguini>;
type Banner = Extract<Pages[keyof Pages], { mock_banner: string }>;
type Scope = Pages & { banner: Banner, layout: Pages[Exclude<keyof Pages, "not_found">] };
export const useLinguini = bindings.useLinguini as <P extends keyof Scope>() =>
  Omit<State, "l"> & { l: Scope[P] };
