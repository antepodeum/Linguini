/** Infer statically consumed import exports without treating escaped namespaces as finite. */
export function emittedImports(context,code) {
  const pending = [{node:context.parse(code)}];
  const imports = [];
  while (pending.length) {
    const {node,ancestors} = pending.pop();
    if (!node || typeof node !== 'object' || typeof node.type !== 'string') continue;
    if (node.type === 'ImportExpression') imports.push({source:node.source,start:node.start,end:node.end,dynamic:true,exports:consumedExports(node,ancestors)});
    else if (['ImportDeclaration','ExportAllDeclaration','ExportNamedDeclaration'].includes(node.type) && node.source) {
      imports.push({source:node.source,dynamic:false});
    }
    const path = {node, parent:ancestors};
    for (const child of Object.values(node)) {
      if (Array.isArray(child)) pending.push(...child.map(value => ({node:value,ancestors:path})));
      else if (child && typeof child === 'object') pending.push({node:child,ancestors:path});
    }
  }
  return imports;
}

/** Build-only import positions and finite export demand; undefined exports remain opaque. */
export function analyzeDeferredImports(context,code) {
  return emittedImports(context,code).filter(item=>item.dynamic&&typeof item.source.value==='string')
    .map(({source,start,end,exports})=>{
      if(typeof start!=='number'||typeof end!=='number') throw new TypeError('Linguini deferred import analysis requires positioned syntax nodes');
      return {source:source.value,start,end,exports};
    })
    .sort((left,right)=>left.start-right.start);
}

function consumedExports(expression,ancestors) {
  // catch and finally forward the fulfilled value. Follow the promise until
  // a consumer observes the module namespace or passes it elsewhere.
  while (ancestors?.node.type === 'MemberExpression' && ancestors.node.object === expression) {
    const member = ancestors.node;
    const call = ancestors.parent?.node;
    if (call?.type !== 'CallExpression' || call.callee !== member) return;
    const method = staticPropertyName(member);
    if (method === 'then') return callbackExports(call.arguments[0]);
    if (method !== 'catch' && method !== 'finally') return;
    expression = call;
    ancestors = ancestors.parent.parent;
  }
  if (ancestors?.node.type === 'ExpressionStatement') return [];
  if (ancestors?.node.type !== 'AwaitExpression') return;
  const awaited = ancestors.node;
  const parent = ancestors.parent?.node;
  if (parent?.type === 'VariableDeclarator' && parent.init === awaited) {
    if (parent.id.type === 'ObjectPattern') return objectExports(parent.id);
    const declaration = ancestors.parent.parent;
    const block = declaration?.parent?.node;
    if (parent.id.type === 'Identifier' && declaration?.node.kind === 'const' && block?.type === 'BlockStatement') {
      return namespaceUses([{node:block}], parent.id.name, [], parent.id);
    }
  }
  if (parent?.type === 'MemberExpression' && parent.object === awaited) {
    const name = staticPropertyName(parent);
    if (typeof name === 'string') return [name];
  }
  if (parent?.type === 'ExpressionStatement') return [];
}

function callbackExports(callback) {
  if (!['ArrowFunctionExpression','FunctionExpression'].includes(callback?.type)
    || callback.params.length > 1) return;
  const parameter = callback.params[0];
  const namespace = parameter?.type === 'Identifier' ? parameter.name : undefined;
  const destructured = parameter?.type === 'ObjectPattern' ? objectExports(parameter) : undefined;
  if (parameter && !namespace && !destructured) return;
  const ownArguments = callback.type === 'FunctionExpression';
  const pending = [{node:callback.body,parent:undefined,ownArguments}];
  if (destructured) pending.push({node:parameter,parent:callback,ownArguments});
  return namespaceUses(pending, namespace, destructured);
}

function namespaceUses(pending, namespace, selected, declaration) {
  const names = new Set(selected);
  while (pending.length) {
    const {node,parent,grandparent,ownArguments} = pending.pop();
    if (!node || typeof node !== 'object' || typeof node.type !== 'string') continue;
    if (node === declaration || (node.type === 'Identifier' && propertyName(node,parent))) continue;
    if (node.type === 'Identifier' && node.name === 'arguments' && ownArguments) {
      throw new Error('Linguini cannot determine deferred import exports accessed through callback arguments; use a named namespace parameter');
    }
    // Direct eval can hide namespace reads. Declarations/shadowed parameters
    // also fail the member-reference check, retaining the source namespace.
    if (node.type === 'CallExpression' && node.callee.type === 'Identifier' && node.callee.name === 'eval') return;
    if (node.type === 'Identifier' && node.name === namespace) {
      if (parent?.type !== 'MemberExpression' || parent.object !== node) return;
      // A local namespace used as a receiver can reach sibling exports via 'this'.
      if (declaration && ((grandparent?.type === 'CallExpression' && grandparent.callee === parent)
        || (grandparent?.type === 'TaggedTemplateExpression' && grandparent.tag === parent))) return;
      const name = staticPropertyName(parent);
      if (typeof name !== 'string') return;
      names.add(name);
    }
    const childArguments = ['FunctionExpression','FunctionDeclaration'].includes(node.type) ? false : ownArguments;
    for (const child of Object.values(node)) {
      if (Array.isArray(child)) pending.push(...child.map(value => ({node:value,parent:node,grandparent:parent,ownArguments:childArguments})));
      else if (child && typeof child === 'object') pending.push({node:child,parent:node,grandparent:parent,ownArguments:childArguments});
    }
  }
  return [...names].sort();
}

function propertyName(node,parent) {
  return (parent?.type === 'MemberExpression' && parent.property === node && !parent.computed)
    || (['Property','MethodDefinition','PropertyDefinition'].includes(parent?.type)
      && parent.key === node && !parent.computed && !parent.shorthand);
}

function objectExports(pattern) {
  const names = [];
  for (const property of pattern.properties) {
    if (property.type !== 'Property') return;
    const name = staticPropertyName(property);
    if (typeof name !== 'string') return;
    names.push(name);
  }
  return names;
}

function staticPropertyName(node) {
  const key = node.type === 'MemberExpression' ? node.property : node.key;
  if (!node.computed && key.type === 'Identifier') return key.name;
  if (key.type === 'Literal' && typeof key.value === 'string') return key.value;
  if (key.type === 'TemplateLiteral' && key.expressions.length === 0) return key.quasis[0].value.cooked;
}
