// Analyze the surviving imports after page tree shaking. Any use as a value
// (including a re-export) makes the corresponding function callable with
// unknown arguments. Shadowing conservatively disables specialization too.
export function walk(root, visit) {
  const pending = [[root]];
  while (pending.length) {
    const [node, parent] = pending.pop();
    if (visit(node, parent) === false) continue;
    for (const value of Object.values(node)) {
      if (Array.isArray(value)) {
        for (const item of value) if (item?.type) pending.push([item, node]);
      } else if (value?.type) pending.push([value, node]);
    }
  }
}

function literalArguments(args) {
  const result = new Map();
  if (args.length === 1 && args[0].type === "ObjectExpression") {
    const seen = new Set();
    for (const prop of args[0].properties) {
      if (prop.type !== "Property" || prop.kind !== "init" || prop.computed) return;
      const name = prop.key.name ?? prop.key.value;
      if (typeof name !== "string" || seen.has(name)) return;
      seen.add(name);
      if (typeof prop.value.value === "string") result.set(name, prop.value.value);
    }
  } else {
    for (const [index, arg] of args.entries()) {
      if (arg.type === "SpreadElement") break;
      if (typeof arg.value === "string") result.set(index, arg.value);
    }
  }
  return result;
}

export function literalDemand(ast, prefix) {
  const imports = new Map();
  for (const item of ast.body) {
    if (item.type !== "ImportDeclaration" || !item.source.value.startsWith(prefix)) continue;
    const name = Buffer.from(item.source.value.slice(prefix.length), "hex").toString("utf8");
    for (const spec of item.specifiers) {
      if (spec.imported?.name === "message") imports.set(spec.local.name, name);
    }
  }
  const uses = new Map();
  if (imports.size) walk(ast, (node, parent) => {
    if (node.type === "ImportDeclaration") return false;
    if (node.type !== "Identifier" || !imports.has(node.name)) return;
    const name = imports.get(node.name);
    const args = parent.type === "CallExpression" && parent.callee === node
      ? literalArguments(parent.arguments) : undefined;
    if (!args?.size || uses.get(name) === null) {
      uses.set(name, null);
      return;
    }
    const calls = uses.get(name) ?? [];
    calls.push(args);
    uses.set(name, calls);
  });
  return new Map([...uses].filter(([, calls]) => calls));
}
