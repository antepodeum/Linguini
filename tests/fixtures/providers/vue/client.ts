import { app } from "./app";
import type { Locale } from "./catalog";

const instance = await app(document.documentElement.lang as Locale);
instance.mount("main");
