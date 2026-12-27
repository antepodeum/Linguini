import { parse } from "svelte/compiler";

interface LazyImport {
  start: number;
  end: number;
  source: string;
}

/** Find lazy components in both Svelte expressions and script blocks. */
export function lazyImports(code: string, filename: string): LazyImport[] {
  if (!filename.endsWith(".svelte") || !code.includes(".svelte") || !/\bimport\s*[(\/]/.test(code)) return [];
  const imports: LazyImport[] = [];
  const root = parse(code, { modern: true, filename });
  const stack: unknown[] = [root.fragment, root.instance, root.module];
  while (stack.length) {
    const node = stack.pop();
    if (!node || typeof node !== "object") continue;
    if ("type" in node && node.type === "ImportExpression") {
      const expression = node as { type: "ImportExpression"; start: number; end: number; source: { value?: string }; options?: object };
      const source = expression.source.value;
      if (!expression.options && typeof source === "string" && source.endsWith(".svelte")) {
        imports.push({ start: expression.start, end: expression.end, source });
      }
    } else {
      stack.push(...Object.values(node));
    }
  }
  return imports;
}
