//! Shared cycle detection for source and lowered reference graphs.

use std::collections::{BTreeMap, BTreeSet};

/// Return one sorted set per cyclic strongly connected component, including self-loops.
///
/// Edges to undeclared nodes are ignored. Both passes of Kosaraju's algorithm use
/// explicit stacks so a long chain of references cannot exhaust the call stack.
pub fn reference_cycles<T: Copy + Ord>(graph: &BTreeMap<T, Vec<T>>) -> Vec<BTreeSet<T>> {
    let mut incoming = BTreeMap::<T, Vec<T>>::new();
    let mut seen = BTreeSet::new();
    let mut order = Vec::with_capacity(graph.len());
    let mut stack = Vec::new();
    for (&root, edges) in graph {
        if !seen.insert(root) {
            continue;
        }
        stack.push((root, edges.iter()));
        while let Some((source, edges)) = stack.last_mut() {
            if let Some(&target) = edges.next() {
                let Some(next) = graph.get(&target) else {
                    continue;
                };
                incoming.entry(target).or_default().push(*source);
                if seen.insert(target) {
                    stack.push((target, next.iter()));
                }
            } else {
                order.push(*source);
                stack.pop();
            }
        }
    }

    let mut components = Vec::new();
    let mut pending = Vec::new();
    while let Some(root) = order.pop() {
        if !seen.remove(&root) {
            continue;
        }
        let mut component = BTreeSet::new();
        pending.push(root);
        while let Some(node) = pending.pop() {
            component.insert(node);
            if let Some(sources) = incoming.get(&node) {
                pending.extend(sources.iter().copied().filter(|source| seen.remove(source)));
            }
        }
        if component.len() > 1 || graph[&root].contains(&root) {
            components.push(component);
        }
    }
    components
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_cycles_from_long_chains_diamonds_and_unknown_targets() {
        let mut graph = (0..20_000)
            .map(|id| (id, vec![id + 1]))
            .collect::<BTreeMap<_, _>>();
        graph.insert(0, vec![1, 2, 20_001]);
        graph.insert(20_000, vec![19_998, 19_999]);
        graph.insert(20_001, vec![20_001, 20_002]);
        let mut cycles = reference_cycles(&graph);
        cycles.sort();
        assert_eq!(
            cycles,
            [
                BTreeSet::from([19_998, 19_999, 20_000]),
                BTreeSet::from([20_001])
            ]
        );
    }
}
