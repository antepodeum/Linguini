import path from "node:path";
import { fileURLToPath } from "node:url";
import MagicString from "magic-string";
import { toVitePath } from "./paths.js";

// Use the compiled module graph so type imports disappear and nested lazy
// components keep their own loading boundary.
async function registries(context, entry, prefix, isSource) {
  const found = new Set();
  const visited = new Set([entry]);
  for (const id of visited) {
    await context.load({ id, resolveDependencies: true });
    for (const dependency of context.getModuleInfo(id).importedIds) {
      if (dependency.startsWith(prefix)) {
        found.add(dependency.slice(1));
      } else if (!dependency.includes("\0") && !context.getModuleInfo(dependency)?.isExternal
        && isSource(dependency)) {
        visited.add(dependency);
      }
    }
  }
  return [...found].sort();
}

export function lazyComponents(prefix, isSource) {
  const targets = new Map();
  return {
    has: id => targets.has(id),
    async rewrite(context, code, id, imports, root) {
      let edits;
      for (const edge of imports) {
        const target = await context.resolve(edge.source, id, { skipSelf: true });
        if (!target || target.external || !isSource(target.id)) continue;
        const key = toVitePath(path.relative(root, target.id)).split("/").map(encodeURIComponent).join("/");
        const virtual = "virtual:linguini/lazy/" + key + ".js";
        targets.set(virtual, target.id);
        edits ??= new MagicString(code);
        edits.overwrite(edge.start, edge.end, `import(${JSON.stringify(virtual)}).then(m => m.ready())`);
      }
      return edits;
    },
    async load(context, id) {
      const target = targets.get(id);
      const scopes = await registries(context, target, prefix, isSource);
      const code = [`import * as component from ${JSON.stringify(toVitePath(target))};`];
      if (!scopes.length) return [...code, "export function ready() { return component; }"].join("\n");
      const runtime = toVitePath(fileURLToPath(new URL("./locale-registry.js", import.meta.url)));
      code.push(`import { prepareComponent } from ${JSON.stringify(runtime)};`);
      const loaders = scopes.map((scope, i) => {
        code.push(`import { ${i ? "" : "getCurrentLocale, "}load as load${i} } from ${JSON.stringify(scope)};`);
        return `load${i}`;
      });
      code.push(`export function ready() { return prepareComponent(component, getCurrentLocale, ${loaders.join(", ")}); }`);
      return code.join("\n");
    }
  };
}
