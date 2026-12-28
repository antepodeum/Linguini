import { createHOSTLinguini } from "@antepodeum/linguini-ADAPTER";
import { pageCatalog } from "./client";

export const { PROVIDER, useLinguini } = createHOSTLinguini(pageCatalog());
