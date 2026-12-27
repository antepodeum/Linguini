import { createSvelteLinguini } from "@antepodeum/linguini-svelte";
import { catalog } from "./catalog";

export const { provideLinguini, useLinguini } = createSvelteLinguini(catalog);
