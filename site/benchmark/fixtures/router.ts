"use client";
import { createRouterAdapter } from "@antepodeum/linguini-ROUTER";
import { pageCatalog } from "./client";

const client = createRouterAdapter(pageCatalog());
export const LinguiniProvider = client.LinguiniProvider;
export const useLinguini = client.useLinguini;
