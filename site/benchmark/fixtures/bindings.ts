import { createHOSTLinguini } from "@antepodeum/linguini-ADAPTER";
import { pageCatalog } from "./client";
import { pageKey } from "./messages";

export const { PROVIDER, useLinguini } = createHOSTLinguini(pageCatalog(pageKey("/en")));
