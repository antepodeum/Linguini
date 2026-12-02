/** Messages prepared on every import path to a boundary, including cycles. */
export function withPreparedMessages(initial,boundaries,demands) {
  const all = new Set([...initial.messages,...boundaries.flatMap(boundary => boundary.messages)]);
  const root = {parent:{available:new Set()},messages:initial.messages};
  const states = new Map(boundaries.map(boundary => [boundary.id,{
    boundary,parents:[],available:new Set(all),
  }]));
  for (const id of initial.deferred) states.get(id)?.parents.push(root);
  for (const state of states.values()) {
    for (const id of state.boundary.deferred) {
      const child = states.get(id);
      if (!child) continue;
      const variants = demands?.get(state.boundary.id);
      // An export that cannot import this child is not an incoming path.
      const reaching = variants?.filter(variant => variant.deferred.includes(id));
      const messages = reaching
        ? reaching[0].messages.filter(name => reaching.every(variant => variant.messages.includes(name)))
        : state.boundary.messages;
      child.parents.push({parent:state,messages});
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
      let available = new Set([...first.parent.available,...first.messages]);
      for (const edge of rest) {
        const supplied = new Set([...edge.parent.available,...edge.messages]);
        available = new Set([...available].filter(name => supplied.has(name)));
      }
      if (available.size !== state.available.size || [...available].some(name => !state.available.has(name))) {
        state.available = available;
        changed = true;
      }
    }
  } while (changed);
  return boundaries.map(boundary => ({...boundary,available:[...states.get(boundary.id).available].sort()}));
}
