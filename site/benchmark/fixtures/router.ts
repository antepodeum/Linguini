"use client";
import { createRouterAdapter } from "@antepodeum/linguini-ROUTER";
import { pageCatalog } from "./client";
import { pageKey } from "./messages";

const client = createRouterAdapter(pageCatalog(pageKey("/en")));
export const LinguiniProvider = client.LinguiniProvider;

// Each page is compiled from its own component references and the shared layout.
type State = ReturnType<typeof client.useLinguini>;
type Pages = typeof import("../generated/locales/en.js").default;
type WithBanner = Extract<Pages[keyof Pages], { mock_banner: string }>;
type Scope = Pages & { banner: WithBanner };
export const useLinguini = client.useLinguini as <P extends keyof Scope = keyof Pages>() =>
  State & { l: Scope[P] };
