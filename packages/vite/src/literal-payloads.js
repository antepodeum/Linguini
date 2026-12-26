import MagicString from "magic-string";
import { walk } from "./literal-demand.js";

const key = node => node?.name ?? node?.value;

function parameter(node, calls) {
  const expr = node.init;
  if (expr?.type !== "ConditionalExpression" ||
      expr.test.name !== "__lgl_named_args" ||
      expr.consequent.object?.name !== expr.test.name ||
      expr.alternate.object?.name !== "arguments") return;
  const name = key(expr.consequent.property);
  const position = expr.alternate.property.value;
  const values = calls.map(args => args.get(name) ?? args.get(position));
  if (values[0] !== undefined && values.every(value => value === values[0])) return values[0];
}

function selectBranch(fn, index, value, magic) {
  // Only fold a terminal switch with independent, returning arms.
  const statements = fn.body.body;
  const match = statements.at(-1);
  if (match?.type !== "SwitchStatement") return;
  let selector = match.discriminant;
  const previous = statements.at(-2);
  if (selector.type === "Identifier" && previous?.declarations?.[0]?.id.name === selector.name) {
    selector = previous.declarations[0].init;
  }
  if (selector?.callee?.name !== "String" || selector.arguments[0]?.type !== "Identifier" ||
      selector.arguments[0].name !== fn.params[index]?.name) return;
  const arm = match.cases.find(item => item.test?.value === value) ?? match.cases.find(item => !item.test);
  if (arm?.consequent.length !== 1 || arm.consequent[0].type !== "ReturnStatement") return;
  const body = arm.consequent[0];
  magic.remove(match.start, body.start);
  magic.remove(body.end, match.end);
}

// Work on compiler-owned payloads after form-table sharing, before minification.
// Never narrow a table when a different message, alias or callback can read it.
export function specializeForms(ast, code, callsBySlot) {
  const declarations = ast.body.filter(node => node.type === "VariableDeclaration")
    .flatMap(node => node.declarations);
  const functions = new Map(ast.body.filter(node => node.type === "FunctionDeclaration")
    .map(node => [node.id.name, node]));
  const tables = new Map();
  for (const {id, init} of declarations) {
    if (id.name?.startsWith("__lgl_attr_") && init?.type === "ObjectExpression") {
      tables.set(id.name, {id, rows: init.properties, reads: []});
    }
  }
  const record = declarations.find(item => item.id.name === "messages")?.init;
  if (!tables.size || record?.type !== "ObjectExpression") return;
  const known = new Map();
  for (const prop of record.properties) {
    const calls = callsBySlot.get(Number(key(prop.key)));
    const fn = functions.get(prop.value?.name);
    if (!calls || !fn) continue;
    const params = new Map();
    for (const statement of fn.body.body) {
      for (const decl of statement.declarations ?? []) {
        const value = parameter(decl, calls);
        if (value !== undefined) params.set(decl.id.name, value);
      }
      if (statement.type !== "ReturnStatement") continue;
      walk(statement, node => {
        if (node.type === "ArrowFunctionExpression" || node.type === "FunctionExpression") return false;
        if (node.type === "MemberExpression" && node.computed && params.has(node.property.name)) {
          known.set(node, params.get(node.property.name));
        }
      });
    }
  }
  if (!known.size) return;
  const magic = new MagicString(code);
  const parents = new Map();
  const users = new Map();
  walk(ast, (node, parent) => {
    parents.set(node, parent);
    if (node.type !== "Identifier") return;
    const table = tables.get(node.name);
    if (table && table.id !== node) table.reads.push(parent.object === node ? parent : null);
    const fn = functions.get(node.name);
    if (fn && fn.id !== node) users.set(node.name, (users.get(node.name) ?? 0) + 1);
  });
  for (const {rows, reads} of tables.values()) {
    const value = known.get(reads[0]);
    if (value === undefined || !reads.every(read => known.get(read) === value)) continue;
    const row = rows.find(item => key(item.key) === value);
    if (row?.value.type !== "ObjectExpression") continue;
    // A computed initializer can throw even if its row is never selected.
    if (!rows.every(item => item.value?.type === "ObjectExpression" &&
        item.value.properties.every(field => !field.computed &&
          ["Literal", "ArrowFunctionExpression"].includes(field.value?.type)))) continue;
    // Keep method bodies in their original lexical scope.
    if (row !== rows[0]) magic.remove(rows[0].start, row.start);
    if (row !== rows.at(-1)) magic.remove(row.end, rows.at(-1).end);
    for (const read of reads) {
      const field = parents.get(read);
      const member = !field.computed && field.object === read
        ? row.value.properties.find(item => key(item.key) === field.property.name) : undefined;
      if (typeof member?.value?.value !== "string") continue;
      const literal = member.value.value;
      magic.overwrite(field.start, field.end, JSON.stringify(literal));
      const call = parents.get(field);
      const fn = functions.get(call.callee?.name);
      if (fn && users.get(fn.id.name) === 1 && call.arguments.includes(field)) {
        selectBranch(fn, call.arguments.indexOf(field), literal, magic);
      }
    }
  }
  if (magic.hasChanged()) return magic;
}

export function pageLiteralPlugin(callsBySlot) {
  if (!callsBySlot.size) return;
  return {
    name: "linguini-page-literals",
    enforce: "pre",
    renderChunk(code, chunk) {
      const magic = specializeForms(this.parse(code), code, callsBySlot);
      if (magic) return {code: magic.toString(), map: magic.generateMap({hires: true, source: chunk.fileName})};
    }
  };
}
