import { realpathSync } from "node:fs";
import MagicString from "magic-string";
import { toVitePath } from "./paths.js";

// Each physical leaf can run alone. In a linked page, let the bundler own one
// private array per ordered signature, even across namespaces and fallback leaves.
export function pageArgumentPlugin(leaves) {
  const counts = new Map();
  for (const {arity} of leaves) {
    if (arity) counts.set(arity, (counts.get(arity) ?? 0) + 1);
  }
  const candidates = new Map();
  for (const {file, arity} of leaves) {
    if (!arity || counts.get(arity) < 2) continue;
    candidates.set(toVitePath(file), arity);
    candidates.set(toVitePath(realpathSync(file)), arity);
  }
  if (!candidates.size) return;

  const modules = new Map();
  return {
    name: "linguini-page-arguments",
    enforce: "pre",
    transform(code, id) {
      const arity = candidates.get(toVitePath(id));
      if (!arity) return;
      for (const statement of this.parse(code).body) {
        if (statement.type !== "VariableDeclaration" || statement.kind !== "const" ||
            statement.declarations.length !== 1) continue;
        const {id: binding, init} = statement.declarations[0];
        if (!binding.name?.startsWith("__lgl_keys_") || init?.type !== "ArrayExpression" ||
            init.elements.length !== arity ||
            !init.elements.every(key => key?.type === "Literal" && typeof key.value === "string")) continue;
        const keys = JSON.stringify(init.elements.map(key => key.value));
        const module = "\0linguini-page-keys/" + Buffer.from(keys).toString("base64url");
        modules.set(module, "export default " + keys + ";");
        const magic = new MagicString(code);
        magic.overwrite(statement.start, statement.end, `import ${binding.name} from ${JSON.stringify(module)};`);
        return {code: magic.toString(), map: magic.generateMap({hires: true, source: id, includeContent: true})};
      }
    },
    resolveId(id) { if (modules.has(id)) return id; },
    load(id) { return modules.get(id); },
  };
}
