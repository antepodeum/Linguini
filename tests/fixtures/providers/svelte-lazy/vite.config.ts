import linguini from "@antepodeum/linguini-svelte/vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

export default defineConfig({ plugins: [linguini({ buildOnStart: false }), svelte()] });
