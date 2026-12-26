import { readFile } from "node:fs/promises";
import { realpathSync } from "node:fs";
import path from "node:path";
import MagicString from "magic-string";
import { walk } from "./literal-demand.js";
import { toVitePath, stripQueryAndHash } from "./paths.js";

// Only follow named formatter imports from the same compiler-owned runtime.
// In particular, a fallback leaf cannot borrow a different locale's rules.
async function roots(context, manifest, locale, names, runtime) {
  const imports = new Set();
  for (const name of names) {
    const file = manifest.messages.get(name)?.locales.get(locale)?.module;
    if (!file) continue;
    const ast = context.parse(await readFile(file, "utf8"));
    for (const node of ast.body) {
      if (node.type !== "ImportDeclaration" ||
          path.resolve(path.dirname(file), node.source.value) !== runtime) continue;
      for (const spec of node.specifiers) {
        if (spec.imported?.name.startsWith("format")) imports.add(spec.imported.name);
      }
    }
  }
  return imports;
}

// Stop at the first shared function on each path. Its private dependencies
// remain in the page and need no public binding of their own.
function reachable(functions, seeds, available) {
  const pending = [...seeds];
  const shared = new Set();
  const seen = new Set();
  while (pending.length) {
    const name = pending.pop();
    if (seen.has(name) || !functions.has(name)) continue;
    seen.add(name);
    if (available?.has(name)) {
      shared.add(name);
      continue;
    }
    walk(functions.get(name).body, node => {
      if (node.type === "CallExpression" && node.callee.type === "Identifier") pending.push(node.callee.name);
    });
  }
  return available ? shared : seen;
}

export async function planFormatterSharing(context, manifest, initial, lazy) {
  const plans = new Map();
  if (!initial.length || !lazy.length) return plans;
  for (const [locale, {module}] of manifest.messageRuntimes ?? []) {
    const later = await roots(context, manifest, locale, lazy, module);
    if (!later.size) continue;
    const first = await roots(context, manifest, locale, initial, module);
    if (!first.size) continue;
    const functions = new Map();
    for (const item of context.parse(await readFile(module, "utf8")).body) {
      const fn = item.declaration ?? item;
      if (fn.type === "FunctionDeclaration") functions.set(fn.id.name, fn);
    }
    const shared = reachable(functions, later, reachable(functions, first));
    // Don't add a module edge for a tiny guard or error constructor.
    const names = [...shared].filter(name => {
      const fn = functions.get(name);
      return fn.end - fn.start >= 256;
    }).sort();
    if (names.length) plans.set(locale, {module, names});
  }
  return plans;
}

export function formatterBindings(plan, page) {
  if (!plan) return {};
  const {module, names} = plan;
  const source = page && "../" + path.posix.basename(path.posix.dirname(page.file)) + "/" + path.posix.basename(page.file);
  const files = new Set([toVitePath(module), toVitePath(realpathSync(module))]);
  const exports = names.map((name, i) => name + " as f" + i).join(",");
  return {
    entry: page ? "" : `export { ${exports} } from ${JSON.stringify(toVitePath(module))};\n`,
    source,
    plugin: {
      name: "linguini-formatter-sharing",
      enforce: "pre",
      resolveId(id) {
        if (source && id === source) return {id, external: true};
      },
      transform(code, id) {
        if (!files.has(stripQueryAndHash(toVitePath(id)))) return;
        const magic = new MagicString(code);
        for (const item of this.parse(code).body) {
          const fn = item.declaration ?? item;
          if (fn.type !== "FunctionDeclaration") continue;
          const name = fn.id.name;
          const index = names.indexOf(name);
          if (index < 0) continue;
          if (page) {
            const binding = `f${index} as ${name}`;
            magic.overwrite(item.start, item.end,
              `import { ${binding} } from ${JSON.stringify(source)};` +
              (item.declaration ? `export { ${name} };` : ""));
          } else if (!item.declaration) magic.prependLeft(fn.start, "export ");
        }
        if (magic.hasChanged()) return {code: magic.toString(), map: magic.generateMap({hires: true, source:id})};
      }
    }
  };
}
