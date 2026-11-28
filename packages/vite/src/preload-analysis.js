import MagicString from 'magic-string';

/** Analyze the import itself through Vite's injected, message-free preload transport. */
export function analysisImports(context,code) {
  if (!code.includes('vite/preload-helper.js')) return code;
  const ast = context.parse(code);
  const bindings = new Map();
  for (const statement of ast.body) {
    if (statement.type !== 'ImportDeclaration' || statement.source.value !== '\0vite/preload-helper.js') continue;
    for (const specifier of statement.specifiers) {
      if (specifier.type === 'ImportSpecifier' && specifier.imported.name === '__vitePreload') {
        bindings.set(specifier.local.name,specifier.local);
      }
    }
  }
  if (!bindings.size) return code;
  const calls = [];
  const pending = [{node:ast,parent:undefined}];
  while (pending.length) {
    const {node,parent} = pending.pop();
    if (!node || typeof node !== 'object' || typeof node.type !== 'string') continue;
    if (node.type === 'Identifier' && bindings.has(node.name) && bindings.get(node.name) !== node
      && !(parent?.type === 'ImportSpecifier' || (parent?.type === 'CallExpression' && parent.callee === node))) {
      // A shadowed helper name cannot establish the transport's identity.
      bindings.delete(node.name);
    }
    if (node.type === 'CallExpression' && node.callee.type === 'Identifier') calls.push(node);
    for (const child of Object.values(node)) {
      if (Array.isArray(child)) pending.push(...child.map(value => ({node:value,parent:node})));
      else if (child && typeof child === 'object') pending.push({node:child,parent:node});
    }
  }
  const magic = new MagicString(code);
  for (const call of calls) {
    if (!bindings.has(call.callee.name)) continue;
    const [loader,dependencies,origin] = call.arguments;
    if (call.arguments.length < 2 || call.arguments.length > 3
      || loader.type !== 'ArrowFunctionExpression' || loader.params.length || !preloadDependencies(dependencies)
      || (origin && !importMetaUrl(origin))) continue;
    if (loader.body.type === 'ImportExpression') {
      magic.remove(call.start,loader.body.start);
      magic.remove(loader.body.end,call.end);
    } else {
      magic.overwrite(call.start,loader.start,'(');
      magic.overwrite(loader.end,call.end,')()');
    }
  }
  return magic.toString();
}

function preloadDependencies(node) {
  return node.type === 'ConditionalExpression'
    && node.test.type === 'Identifier' && node.test.name === '__VITE_IS_MODERN__'
    && node.consequent.type === 'Identifier' && node.consequent.name === '__VITE_PRELOAD__'
    && node.alternate.type === 'UnaryExpression' && node.alternate.operator === 'void'
    && node.alternate.argument.type === 'Literal' && node.alternate.argument.value === 0;
}

function importMetaUrl(node) {
  return node.type === 'MemberExpression' && !node.computed && node.property.name === 'url'
    && node.object.type === 'MetaProperty'
    && node.object.meta.name === 'import' && node.object.property.name === 'meta';
}
