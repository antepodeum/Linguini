/** Messages prepared on every import path to a boundary, including cycles. */
export function withPreparedMessages(initial,boundaries,includeRemainders=false) {
  const all = new Set([...initial.messages,...boundaries.flatMap(boundary => boundary.messages)]);
  const root = {available:new Set(),boundary:initial};
  const states = new Map(boundaries.map(boundary => [boundary.id,{
    boundary,parents:[],available:new Set(all),
  }]));
  for (const id of initial.deferred) states.get(id)?.parents.push(root);
  for (const state of states.values()) {
    for (const id of state.boundary.deferred) {
      const child = states.get(id);
      if (!child) continue;
      child.parents.push(state);
    }
  }
  const reachable = new Set();
  const pending = [...initial.deferred];
  while (pending.length) {
    const id = pending.pop();
    if (reachable.has(id) || !states.has(id)) continue;
    reachable.add(id);
    pending.push(...states.get(id).boundary.deferred);
  }
  if (reachable.size !== states.size) throw new Error('Linguini cannot determine the parent paths of every deferred boundary');
  // Start from the complete set and remove facts until all incoming paths agree.
  // Root paths anchor cycles, so future messages cannot justify their own preparation.
  let changed;
  do {
    changed = false;
    for (const state of states.values()) {
      const [first,...rest] = state.parents;
      const available = new Set([...first.available,...first.boundary.messages]);
      for (const parent of rest) {
        for (const name of available) {
          if (!parent.available.has(name) && !parent.boundary.messages.includes(name)) available.delete(name);
        }
      }
      if (available.size !== state.available.size) {
        state.available = available;
        changed = true;
      }
    }
  } while (changed);
  return boundaries.map(boundary => {
    const state = states.get(boundary.id);
    const {available} = state;
    const additional = boundary.messages.filter(name => !available.has(name));
    const suppliers = partialSuppliers(state,additional,root);
    const partialParents = [...suppliers.values()];
    const result = {...boundary,available:[...available].sort(),additional,partialParents};
    if (includeRemainders && partialParents.length) {
      result.remainders = planRemainders(state,additional,root,suppliers);
    }
    return result;
  });
}

// Coverage is per payload. Follow transit modules back to the directory that
// actually supplies the records, stopping at a complete covering payload.
function partialSuppliers(selection,required,root) {
  const suppliers = new Map();
  if (required.length < 2) return suppliers;
  const visited = new Set([selection,root]);
  const pending = [...selection.parents];
  while (pending.length) {
    const parent = pending.pop();
    if (visited.has(parent)) continue;
    visited.add(parent);
    const supplies = name => !parent.available.has(name) && parent.boundary.messages.includes(name);
    if (required.some(supplies)) {
      if (required.every(supplies)) continue;
      if (canArriveFirst(parent,selection,root)) {
        suppliers.set(parent,parent.boundary.messages.filter(supplies));
      }
    }
    pending.push(...parent.parents);
  }
  return suppliers;
}

// A remainder can itself be narrowed by an earlier import on the same path.
// Walk only actual ancestors, merging transit paths with equal outstanding demand.
function planRemainders(selection,required,root,suppliers) {
  const edges = [...suppliers.values()].map(parent => ({
    full:required,parent,remaining:required.filter(name => !parent.includes(name)),
  }));
  if (required.length < 3 || suppliers.size < 2) return edges;

  const visited = new Map();
  const pending = selection.parents.map(parent => ({parent,full:required}));
  while (pending.length) {
    const {parent,full} = pending.pop();
    if (parent === root || parent === selection) continue;
    let seen = visited.get(parent);
    if (!seen) visited.set(parent,seen = new Set());
    const key = JSON.stringify(full);
    if (seen.has(key)) continue;
    seen.add(key);
    const names = suppliers.get(parent);
    const remaining = names ? full.filter(name => !names.includes(name)) : full;
    if (full !== required && remaining.length && remaining.length < full.length) {
      edges.push({full,parent:names,remaining});
    }
    if (remaining.length > 1) {
      for (const earlier of parent.parents) pending.push({parent:earlier,full:remaining});
    }
  }
  return edges;
}

// A back edge reached only through this selection cannot supply its first import.
function canArriveFirst(parent,selection,root) {
  const visited = new Set([selection]);
  const pending = [parent];
  while (pending.length) {
    const current = pending.pop();
    if (current === root) return true;
    if (visited.has(current)) continue;
    visited.add(current);
    pending.push(...current.parents);
  }
  return false;
}

/** Each export selection has its own incoming calls, even when they share a module. */
export function planDeferredVariants(initial,boundaries,demands,{deferredVariants,deferredRemainders}) {
  const selections = new Map();
  for (const [id,variants] of demands) {
    selections.set(id,new Map(variants.map(variant => [JSON.stringify(variant.exports),variant])));
  }
  function targets(calls) {
    const children = new Set();
    for (const call of calls) {
      const choices = selections.get(call.id);
      if (!choices) continue;
      const key = call.exports && JSON.stringify([...new Set(call.exports)].sort());
      const selected = key && choices.get(key);
      // A projection lost during bundling cannot establish a stronger guarantee.
      if (selected) children.add(selected);
      else for (const variant of choices.values()) children.add(variant);
    }
    return [...children];
  }
  const graph = [...demands.values()].flat().map(variant => ({
    id:variant,messages:variant.messages,deferred:targets(variant.calls),
  }));
  const root = {messages:initial.messages,deferred:targets(initial.calls)};
  const states = withPreparedMessages(root,graph,deferredRemainders);
  const byVariant = new Map(states.map(state => [state.id,state]));
  if (deferredRemainders) {
    const seen = new Set(states.flatMap(state => (state.remainders ?? [])
      .map(({full,remaining}) => JSON.stringify([full,remaining]))));
    for (const choices of [...demands.values(),root.deferred,...graph.map(item => item.deferred)]) {
      if (choices.length > 1) addSiblingRemainders(choices.map(id => byVariant.get(id)),seen);
    }
  }

  return boundaries.map(boundary => {
    const variants = demands.get(boundary.id).map(variant => byVariant.get(variant));
    const available = variants[0].available.filter(name => variants.every(item => item.available.includes(name)));
    const additional = variants[0].additional;
    const remainders = variants.flatMap(item => item.remainders ?? []);
    const planned = remainders.length ? {...boundary,remainders} : boundary;
    if (variants.every(item => item.additional.length === additional.length
      && item.additional.every((name,index) => name === additional[index]))) {
      return {...planned,available,additional};
    }
    if (!deferredVariants) {
      throw new Error(`Linguini deferred imports of ${boundary.id} require different message sets; adapter must enable call-site preparation`);
    }
    if (!deferredRemainders && !canSplit(variants,byVariant)) {
      throw new Error(`Linguini deferred imports of ${boundary.id} require different message sets; parent paths supply different messages needed by a deferred call`);
    }
    const messageVariants = variants.map(item => ({exports:item.id.exports,additional:item.additional}));
    return {...planned,available,messageVariants};
  });
}

// Actions can share an initializer or import separate modules from the same
// caller. Keep the cold selections intact and plan only nonempty differences.
// Index by record so disjoint actions need no pairwise comparisons.
function addSiblingRemainders(variants,seen) {
  const suppliers = new Map();
  for (const {additional} of variants) {
    if (additional.length < 2) continue;
    const records = new Set(additional);
    for (const name of additional) {
      if (!suppliers.has(name)) suppliers.set(name,[]);
      suppliers.get(name).push(records);
    }
  }
  for (const variant of variants) {
    const full = variant.additional;
    if (full.length < 2) continue;
    const candidates = new Set(full.flatMap(name => suppliers.get(name)));
    for (const supplied of candidates) {
      const remaining = full.filter(name => !supplied.has(name));
      if (!remaining.length || full.length - remaining.length === supplied.size) continue;
      const key = JSON.stringify([full,remaining]);
      if (seen.has(key)) continue;
      seen.add(key);
      (variant.remainders ??= []).push({full,parent:[...supplied],remaining});
    }
  }
}

function canSplit(variants,byVariant) {
  for (const variant of variants) {
    if (variant.partialParents.length) return false;
    // The adapter can skip a whole covered payload, but cannot remove
    // individual records from it at runtime.
    const pending = [...variant.deferred];
    const visited = new Set([variant.id]);
    while (pending.length) {
      const id = pending.pop();
      if (visited.has(id)) continue;
      visited.add(id);
      const child = byVariant.get(id);
      const supplied = name => variant.additional.includes(name);
      if (child.additional.some(supplied) && !child.additional.every(supplied)) return false;
      pending.push(...child.deferred);
    }
  }
  return true;
}
