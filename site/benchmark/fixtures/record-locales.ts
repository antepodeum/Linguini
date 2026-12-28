import { writeFileSync } from "node:fs";
import type { Plugin } from "vite";

// Record only module provenance, outside the served output and after Vite writes it.
export default {
  name: "record-locale-modules",
  writeBundle(_, bundle) {
    if (!bundle["index.html"]) return;
    const chunks: Record<string, string[]> = {};
    for (const chunk of Object.values(bundle)) {
      if (chunk.type !== "chunk") continue;
      const modules = Object.keys(chunk.modules)
        .map(id => id.replaceAll("\\", "/").split("/generated/").at(1))
        .filter((id): id is string => !!id);
      chunks["/" + chunk.fileName] = modules;
    }
    writeFileSync("locale-modules.json", JSON.stringify(chunks));
  },
} satisfies Plugin;
