/** Verify namespace method calls against the linked export in the analysis facade. */
export function assertIndependentReceivers(program, exports, receivers, messagePrefix) {
  const declarations = new Map();
  const bindings = new Map();
  const reexports = new Map();
  const written = assignedNames(program);
  const compiledMessages = new Set();
  const lookup = name => written.has(name) ? undefined : declarations.get(name);
  function define(name, value) {
    if (declarations.has(name)) written.add(name);
    declarations.set(name, value);
  }
  for (const statement of program.body) {
    if (statement.type === 'ImportDeclaration' && statement.source.value.startsWith(messagePrefix)) {
      for (const specifier of statement.specifiers) {
        if (specifier.imported?.name === 'message') compiledMessages.add(specifier.local.name);
      }
    }
    if (statement.type === 'ExportNamedDeclaration') {
      for (const item of statement.specifiers) {
        const exported = item.exported.name ?? item.exported.value;
        if (statement.source) {
          reexports.set(exported, statement.source.value.startsWith(messagePrefix) && item.local.name === 'message');
        } else {
          bindings.set(exported, item.local.name);
        }
      }
    }
    const declaration = statement.declaration ?? statement;
    if (declaration.type === 'FunctionDeclaration') define(declaration.id.name,declaration);
    if (declaration.type === 'VariableDeclaration') {
      for (const item of declaration.declarations) {
        if (item.id.type === 'Identifier') define(item.id.name,item.init);
      }
    }
  }
  for (const [index,[name]] of exports.entries()) {
    if (!receivers.has(name)) continue;
    const binding = `binding0_${index}`;
    if (reexports.get(binding) === true) continue;
    let local = reexports.has(binding) ? undefined : bindings.get(binding) ?? binding;
    const seen = new Set();
    while (!seen.has(local) && lookup(local)?.type === 'Identifier') {
      seen.add(local);
      local = lookup(local).name;
    }
    if (compiledMessages.has(local)) continue;
    const fn = lookup(local);
    if (fn?.type === 'ArrowFunctionExpression') continue;
    if (['FunctionDeclaration','FunctionExpression'].includes(fn?.type) && !usesReceiver(fn)) continue;
    throw new Error(`Linguini cannot prove the deferred export "${name}" is independent of its module namespace receiver; import sibling values directly inside the module`);
  }
}

function usesReceiver(fn) {
  const pending = [...fn.params,fn.body];
  while (pending.length) {
    const node = pending.pop();
    if (!node?.type) continue;
    if (node.type === 'FunctionDeclaration' || node.type === 'FunctionExpression') continue;
    if (node.type === 'StaticBlock') continue;
    if (node.type === 'PropertyDefinition' || node.type === 'AccessorProperty') {
      // Field initializers receive the instance or constructor. Computed keys
      // and decorators are evaluated in the enclosing lexical scope.
      if (node.computed) pending.push(node.key);
      if (node.decorators) pending.push(...node.decorators);
      continue;
    }
    if (node.type === 'ThisExpression'
      || (node.type === 'CallExpression' && node.callee.name === 'eval')) return true;
    pushChildren(node, pending);
  }
  return false;
}

// A bundler may lower const aliases to var. Follow their initializers only
// when the linked program never writes the binding again.
function assignedNames(program) {
  const written = new Set();
  const pending = [program];
  while (pending.length) {
    const node = pending.pop();
    if (!node?.type) continue;
    // Direct eval can reassign a live binding without an AST assignment target.
    if (node.type === 'CallExpression' && node.callee.name === 'eval') {
      throw new Error('Linguini cannot verify deferred namespace receivers in a module using direct eval');
    }
    if (['AssignmentExpression','UpdateExpression','ForInStatement','ForOfStatement'].includes(node.type)) {
      const targets = [node.left ?? node.argument];
      while (targets.length) {
        const target = targets.pop();
        if (!target) continue;
        if (target.type === 'Identifier') written.add(target.name);
        else if (target.type === 'ObjectPattern') targets.push(...target.properties.map(p => p.value ?? p.argument));
        else if (target.type === 'ArrayPattern') targets.push(...target.elements);
        else if (target.type === 'AssignmentPattern') targets.push(target.left);
        else if (target.type === 'RestElement') targets.push(target.argument);
      }
    }
    pushChildren(node, pending);
  }
  return written;
}

function pushChildren(node, pending) {
  for (const child of Object.values(node)) {
    if (Array.isArray(child)) {
      for (const item of child) if (item?.type) pending.push(item);
    } else if (child?.type) pending.push(child);
  }
}
