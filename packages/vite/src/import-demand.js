import {preloadCalls} from './preload-analysis.js';

/** Infer statically consumed import exports without treating escaped namespaces as finite. */
export function emittedImports(context,code,includeProjections=false,isPreloadHelper) {
  const program = context.parse(code);
  const preloads = isPreloadHelper && code.includes('__VITE_PRELOAD__')
    ? new Set(preloadCalls(program,isPreloadHelper)) : undefined;
  const pending = [{node:program}];
  const imports = [];
  while (pending.length) {
    const {node,ancestors} = pending.pop();
    if (!node || typeof node !== 'object' || typeof node.type !== 'string') continue;
    if (node.type === 'ImportExpression') {
      const receivers = new Set();
      const names = consumedExports(node,ancestors,receivers,preloads);
      const item = {source:node.source,start:node.start,end:node.end,dynamic:true,exports:names,receivers:[...receivers].sort()};
      if (includeProjections) item.projectedExports = projectedExports(node,ancestors,preloads);
      imports.push(item);
    }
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
export function analyzeDeferredImports(context,code,isPreloadHelper) {
  return emittedImports(context,code,true,isPreloadHelper).filter(item=>item.dynamic&&typeof item.source.value==='string')
    .map(({source,start,end,exports,projectedExports})=>{
      if(typeof start!=='number'||typeof end!=='number') throw new TypeError('Linguini deferred import analysis requires positioned syntax nodes');
      const item = {source:source.value,start,end,exports};
      if (projectedExports) item.projectedExports = projectedExports;
      return item;
    })
    .sort((left,right)=>left.start-right.start);
}

// Rollup can put a module namespace behind a single generated chunk export.
// Keep the two selections separate so a normal user-authored .then still selects that export.
function projectedExports(expression,ancestors,preloads) {
  const member = ancestors?.node;
  const call = ancestors?.parent?.node;
  if (member?.type !== 'MemberExpression' || member.object !== expression || staticPropertyName(member) !== 'then'
    || call?.type !== 'CallExpression' || call.callee !== member || call.arguments.length !== 1) return;
  const [handler] = call.arguments;
  if (handler.type !== 'ArrowFunctionExpression' || handler.async || handler.params.length !== 1
    || handler.params[0].type !== 'Identifier' || handler.body.type !== 'MemberExpression'
    || handler.body.object.type !== 'Identifier' || handler.body.object.name !== handler.params[0].name
    || typeof staticPropertyName(handler.body) !== 'string') return;
  return consumedExports(call,ancestors.parent.parent,new Set(),preloads);
}

function consumedExports(expression,ancestors,receivers,preloads) {
  // Follow the returned promise without rewriting the host's code or shifting import spans.
  if (ancestors?.node.type === 'ArrowFunctionExpression' && ancestors.node.body === expression
    && preloads?.has(ancestors.parent?.node) && ancestors.parent.node.arguments[0] === ancestors.node) {
    expression = ancestors.parent.node;
    ancestors = ancestors.parent.parent;
  }
  // Follow handlers that forward the fulfilled value until a consumer observes the namespace.
  while (ancestors?.node.type === 'MemberExpression' && ancestors.node.object === expression) {
    const member = ancestors.node;
    const call = ancestors.parent?.node;
    if (call?.type !== 'CallExpression' || call.callee !== member) return;
    const method = staticPropertyName(member);
    if (method === 'then') {
      const handler = call.arguments[0];
      if (handler && !(handler.type === 'Literal' && handler.value === null)
        && !(handler.type === 'UnaryExpression' && handler.operator === 'void')) {
        if (!returnsNamespace(handler)) return callbackExports(handler,receivers);
      }
    } else if (method !== 'catch' && method !== 'finally') return;
    expression = call;
    ancestors = ancestors.parent.parent;
  }
  if (ancestors?.node.type === 'ExpressionStatement') return [];
  if (ancestors?.node.type !== 'AwaitExpression') return;
  const awaited = ancestors.node;
  const parent = ancestors.parent?.node;
  if (parent?.type === 'VariableDeclarator' && parent.init === awaited) {
    if (parent.id.type === 'ObjectPattern') {
      forwardedReceiver(ancestors.parent, receivers);
      return objectExports(parent.id);
    }
    const declaration = ancestors.parent.parent;
    const scope = declaration?.parent?.node;
    if (parent.id.type === 'Identifier') {
      const kind = declaration?.node.kind;
      // Some bundlers emit top-level const bindings as var. The full-program
      // scan also rejects subsequent assignments and exports of the binding.
      if ((scope?.type === 'Program' && (kind === 'const' || kind === 'var'))
        || (scope?.type === 'BlockStatement' && kind === 'const')) {
        return namespaceUses([{node:scope}], parent.id.name, [], receivers, parent.id);
      }
    }
  }
  if (parent?.type === 'MemberExpression' && parent.object === awaited) {
    const names = finitePropertyNames(parent);
    if (names && isReceiver(parent,ancestors.parent.parent?.node)) {
      for (const name of names) receivers.add(name);
    }
    return names;
  }
  if (parent?.type === 'ExpressionStatement') return [];
}

// Vite can wrap an awaited import in an async IIFE returning a projection
// of its namespace. Track a method call on that projection back to its export.
function forwardedReceiver(declarator, receivers) {
  const block = declarator.parent?.parent;
  const fn = block?.parent, call = fn?.parent, awaited = call?.parent;
  if (block?.node.type !== 'BlockStatement' || block.node.body.length !== 2
    || block.node.body[0] !== declarator.parent.node || declarator.parent.node.kind !== 'const'
    || fn?.node.type !== 'ArrowFunctionExpression' || !fn.node.async
    || call?.node.callee !== fn.node || awaited?.node.type !== 'AwaitExpression') return;
  const member = awaited.parent;
  if (member?.node.type !== 'MemberExpression' || member.node.object !== awaited.node
    || !isReceiver(member.node,member.parent?.node)) return;
  const names = finitePropertyNames(member.node);
  const returned = block.node.body.at(-1);
  if (returned?.type !== 'ReturnStatement' || returned.argument?.type !== 'ObjectExpression') return;
  for (const projected of returned.argument.properties) {
    if (projected.type !== 'Property' || projected.value.type !== 'Identifier'
      || (names && !names.includes(staticPropertyName(projected)))) continue;
    const original = declarator.node.id.properties.find(property => property.type === 'Property'
      && property.value.type === 'Identifier' && property.value.name === projected.value.name);
    if (original) {
      for (const key of finitePropertyNames(original) ?? []) receivers.add(key);
    }
  }
}

function returnsNamespace(handler) {
  if (!['ArrowFunctionExpression','FunctionExpression'].includes(handler.type)
    || handler.generator || handler.params.length !== 1 || handler.params[0].type !== 'Identifier') return false;
  let result = handler.body;
  if (result.type === 'BlockStatement') {
    const last = result.body.at(-1);
    if (last?.type !== 'ReturnStatement') return false;
    if (result.body.length > 1) {
      const bindings = namespaceBindings(result,handler.params[0].name,handler.params[0]);
      // Only copies may precede the return. A call or any other initializer
      // could consume the namespace before the next handler observes it.
      for (const statement of result.body.slice(0,-1)) {
        if (statement.type !== 'VariableDeclaration'
          || statement.declarations.some(({id}) => bindings.get(id.name) !== id)) return false;
      }
      return last.argument?.type === 'Identifier' && bindings.has(last.argument.name);
    }
    result = last.argument;
  }
  return result?.type === 'Identifier' && result.name === handler.params[0].name;
}

function callbackExports(callback,receivers) {
  if (!['ArrowFunctionExpression','FunctionExpression'].includes(callback?.type)
    || callback.params.length > 1) return;
  const parameter = callback.params[0];
  const namespace = parameter?.type === 'Identifier' ? parameter.name : undefined;
  const destructured = parameter?.type === 'ObjectPattern' ? objectExports(parameter) : undefined;
  if (parameter && !namespace && !destructured) return;
  const ownArguments = callback.type === 'FunctionExpression';
  const pending = [{node:callback.body,parent:undefined,ownArguments}];
  if (destructured) pending.push({node:parameter,parent:callback,ownArguments});
  return namespaceUses(pending, namespace, destructured, receivers);
}

function isReceiver(member, consumer) {
  return (consumer?.type === 'CallExpression' && consumer.callee === member)
    || (consumer?.type === 'TaggedTemplateExpression' && consumer.tag === member);
}

// Only follow direct declarations in the same scope. The use scan below
// rejects extra declarations, writes, unbounded keys and escaping aliases.
function namespaceBindings(scope, namespace, declaration) {
  const bindings = new Map();
  if (!namespace) return bindings;
  bindings.set(namespace, declaration);
  if (scope.type !== 'Program' && scope.type !== 'BlockStatement') return bindings;
  for (const statement of scope.body) {
    if (statement.type !== 'VariableDeclaration') continue;
    if (statement.kind !== 'const' && !(scope.type === 'Program' && statement.kind === 'var')) continue;
    for (const {id,init} of statement.declarations) {
      if (id.type === 'Identifier' && init?.type === 'Identifier' && bindings.has(init.name)
        && !bindings.has(id.name)) bindings.set(id.name,id);
    }
  }
  return bindings;
}

function namespaceUses(pending, namespace, selected, receivers, declaration) {
  const names = new Set(selected);
  const bindings = namespaceBindings(pending[0].node, namespace, declaration);
  while (pending.length) {
    const {node,parent,grandparent,ownArguments} = pending.pop();
    if (!node || typeof node !== 'object' || typeof node.type !== 'string') continue;
    if (node.type === 'Identifier' && (bindings.get(node.name) === node || propertyName(node,parent))) continue;
    if (node.type === 'Identifier' && node.name === 'arguments' && ownArguments) {
      throw new Error('Linguini cannot determine deferred import exports accessed through callback arguments; use a named namespace parameter');
    }
    // Direct eval can hide namespace reads. Declarations/shadowed parameters
    // also fail the member-reference check, retaining the source namespace.
    if (node.type === 'CallExpression' && node.callee.type === 'Identifier' && node.callee.name === 'eval') return;
    if (node.type === 'Identifier' && bindings.has(node.name)) {
      if (parent?.type === 'VariableDeclarator' && parent.init === node) {
        if (bindings.get(parent.id.name) === parent.id) continue;
        if (parent.id.type !== 'ObjectPattern') return;
        const keys = objectExports(parent.id);
        if (!keys) return;
        for (const key of keys) names.add(key);
      } else {
        if (parent?.type !== 'MemberExpression' || parent.object !== node) return;
        const keys = finitePropertyNames(parent);
        if (!keys) return;
        const called = isReceiver(parent,grandparent);
        for (const key of keys) {
          if (called) receivers.add(key);
          names.add(key);
        }
      }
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
    const keys = finitePropertyNames(property);
    if (!keys) return;
    for (const key of keys) names.push(key);
  }
  return names;
}

function staticPropertyName(node) {
  const key = node.type === 'MemberExpression' ? node.property : node.key;
  if (!node.computed && key.type === 'Identifier') return key.name;
  return literalKey(key);
}

function literalKey(key) {
  if (key.type === 'Literal' && typeof key.value === 'string') return key.value;
  if (key.type === 'TemplateLiteral' && key.expressions.length === 0) return key.quasis[0].value.cooked;
}

// The bundler has already folded constant conditions. Unknown leaves keep demand opaque.
function finitePropertyNames(node) {
  const name = staticPropertyName(node);
  if (typeof name === 'string') return [name];
  const key = node.type === 'MemberExpression' ? node.property : node.key;
  if (!node.computed || key.type !== 'ConditionalExpression') return;
  const keys = new Set();
  const pending = [key];
  while (pending.length) {
    const choice = pending.pop();
    if (choice.type === 'ConditionalExpression') {
      pending.push(choice.alternate,choice.consequent);
    } else {
      const value = literalKey(choice);
      if (typeof value !== 'string') return;
      keys.add(value);
    }
  }
  return [...keys].sort();
}
