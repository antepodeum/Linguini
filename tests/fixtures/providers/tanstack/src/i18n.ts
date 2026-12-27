import { createTanStackLinguini } from "@antepodeum/linguini-tanstack-start";
import { catalog } from "../catalog";

export const { loader, LinguiniProvider, useLinguini } = createTanStackLinguini(catalog);
