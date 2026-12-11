import { realpathSync } from "node:fs";
import MagicString from "magic-string";
import { toVitePath } from "./paths.js";

const record = value => value !== null && typeof value === "object" && !Array.isArray(value);

/** Only compiler-owned, pure form tables can participate in page-level row sharing. */
export function validateFormTables(raw, { messages, semantics, resolvePath, context }) {
  const plans = new Map();
  if (raw === undefined) return plans;
  const field = context + ".form_tables";
  if (!record(raw)) throw new Error(field + " must be an object");
  const owners = new Map();
  for (const entry of semantics.values()) {
    if (entry.kind === "form") owners.set(entry.module, entry.locale);
  }
  for (const [file, tables] of Object.entries(raw)) {
    const module = resolvePath(file, field);
    const locale = owners.get(module);
    if (!locale || !record(tables) || Object.keys(tables).length < 2) {
      throw new Error(`${field} requires a unique form module with multiple tables: ${file}`);
    }
    owners.delete(module);
    for (const [binding, roots] of Object.entries(tables)) {
      if (!binding.startsWith("__lgl_attr_") || !Array.isArray(roots) || !roots.length ||
          roots.some(name => !messages.get(name)?.locales.has(locale)) || new Set(roots).size !== roots.length) {
        throw new Error(`${field} has invalid consumers for ${file} export ${binding}`);
      }
    }
    plans.set(module, { locale, tables });
  }
  return plans;
}

export function pageFormPlugin(manifest, names, locale) {
  if (!manifest.formTables?.size) return;
  const origins = new Map(names.map(name => [
    name, manifest.messages.get(name).locales.has(locale) ? locale : manifest.baseLocale
  ]));
  const selected = new Map();
  for (const [module, plan] of manifest.formTables) {
    if (plan.locale !== locale && plan.locale !== manifest.baseLocale) continue;
    const bindings = new Set();
    for (const [binding, roots] of Object.entries(plan.tables)) {
      if (roots.some(name => origins.get(name) === plan.locale)) {
        bindings.add(binding);
      }
    }
    if (bindings.size < 2) continue;
    selected.set(toVitePath(module), bindings);
    selected.set(toVitePath(realpathSync(module)), bindings);
  }
  if (!selected.size) return;
  return {
    name: "linguini-form-tables",
    enforce: "pre",
    transform(code, id) {
      const bindings = selected.get(toVitePath(id));
      if (!bindings) return;
      const tables = [];
      const ast = this.parse(code);
      for (const statement of ast.body) {
        if (statement.type !== "ExportNamedDeclaration" || statement.declaration?.kind !== "const") continue;
        const [item] = statement.declaration.declarations;
        if (bindings.has(item.id.name) && item.init?.type === "ObjectExpression" &&
            statement.declaration.declarations.length === 1) {
          tables.push({ name: item.id.name, rows: item.init.properties, start: statement.start, end: statement.end });
        }
      }
      if (tables.length !== bindings.size) throw new Error(`Missing Linguini form exports in ${id}`);
      return shareRows(code, id, ast, tables);
    }
  };
}

// Export aliases introduce no local binding. Redirect generated indexed reads and
// existing export aliases, leaving identically named properties and literals alone.
function redirectReferences(magic, ast, bindings, owner) {
  const pending = [ast];
  while (pending.length) {
    const node = pending.pop();
    if (!node?.type) continue;
    const ref = node.type === "ExportSpecifier" ? node.local
      : node.type === "MemberExpression" && node.computed ? node.object : undefined;
    if (ref?.type === "Identifier" && bindings.has(ref.name)) {
      magic.overwrite(ref.start, ref.end, owner);
    }
    for (const child of Object.values(node)) {
      if (Array.isArray(child)) pending.push(...child);
      else if (child?.type) pending.push(child);
    }
  }
}

// Move the original field expressions so source locations survive composition.
function shareRows(code, id, ast, [first, ...others]) {
  const magic = new MagicString(code);
  redirectReferences(magic, ast, new Set(others.map(table => table.name)), first.name);
  for (const table of others) {
    let cursor = table.start;
    if (table.rows.length !== first.rows.length) throw new Error(`Inconsistent form variants in ${id}`);
    for (const [index, row] of table.rows.entries()) {
      const target = first.rows[index];
      if (code.slice(row.key.start, row.key.end) !== code.slice(target.key.start, target.key.end) ||
          row.value.type !== "ObjectExpression" || target.value.type !== "ObjectExpression") {
        throw new Error(`Inconsistent form row in ${id}`);
      }
      const fields = row.value.properties;
      if (!fields.length) continue;
      const start = fields[0].start;
      const end = fields.at(-1).end;
      magic.remove(cursor, start);
      magic.move(start, end, target.value.start + 1);
      magic.appendLeft(end, ",");
      cursor = end;
    }
    magic.remove(cursor, table.end);
    magic.prependRight(table.start, `export { ${first.name} as ${table.name} };`);
  }
  return { code: magic.toString(), map: magic.generateMap({ hires: true, source: id, includeContent: true }) };
}
