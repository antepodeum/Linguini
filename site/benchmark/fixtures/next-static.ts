"use client";
import { useNextLocale } from "@antepodeum/linguini-next/client";
import { locales } from "../generated/locale.js";

export function useLinguini() {
  return useNextLocale(locales);
}
