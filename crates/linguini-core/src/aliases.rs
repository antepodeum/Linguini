use std::collections::{BTreeMap, BTreeSet};

/// Terminal type names and cycles for one schema's aliases. The first declaration wins.
#[derive(Default, Debug)]
pub struct TypeAliases<'a> {
    resolved: BTreeMap<&'a str, Target<'a>>,
    cycles: Vec<Vec<&'a str>>,
}

#[derive(Debug, Clone, Copy)]
enum Target<'a> {
    Terminal(&'a str),
    Cyclic { next: &'a str, cycle: usize },
}

impl<'a> FromIterator<(&'a str, &'a str)> for TypeAliases<'a> {
    fn from_iter<I: IntoIterator<Item = (&'a str, &'a str)>>(aliases: I) -> Self {
        let mut pending = BTreeMap::new();
        for (name, target) in aliases {
            pending.entry(name).or_insert(target);
        }
        let mut index = Self::default();
        let mut path = Vec::new();
        while let Some((name, mut target)) = pending.pop_first() {
            path.push((name, target));
            while let Some(next) = pending.remove(target) {
                path.push((target, next));
                target = next;
            }
            // Each traversed edge leaves the pending map once. A previously unseen
            // endpoint either closes this path or names a terminal type.
            let outcome = match index.resolved.get(target) {
                Some(Target::Terminal(name)) => Ok(*name),
                Some(Target::Cyclic { cycle, .. }) => Err(*cycle),
                None => match path.iter().position(|&(name, _)| name == target) {
                    None => Ok(target),
                    Some(start) => {
                        let cycle = index.cycles.len();
                        let mut members: Vec<_> =
                            path[start..].iter().map(|&(name, _)| name).collect();
                        members.push(target);
                        index.cycles.push(members);
                        Err(cycle)
                    }
                },
            };
            for (name, next) in path.drain(..) {
                let target = match outcome {
                    Ok(target) => Target::Terminal(target),
                    Err(cycle) => Target::Cyclic { next, cycle },
                };
                index.resolved.insert(name, target);
            }
        }
        index
    }
}

impl<'a> TypeAliases<'a> {
    /// Resolve an alias or return its closed cycle. Other names pass through unchanged.
    pub fn resolve<'b>(&'b self, name: &'b str) -> Result<&'b str, &'b [&'a str]> {
        match self.resolved.get(name) {
            Some(Target::Terminal(target)) => Ok(target),
            Some(Target::Cyclic { cycle, .. }) => Err(&self.cycles[*cycle]),
            None => Ok(name),
        }
    }

    /// Distinct closed cycles in deterministic traversal order.
    pub fn cycles(&self) -> impl Iterator<Item = &[&'a str]> {
        self.cycles.iter().map(Vec::as_slice)
    }

    /// Trace an invalid alias from the requested spelling through the first repeated name.
    pub fn cycle_path<'b>(&'b self, mut name: &'b str) -> Option<Vec<&'b str>> {
        let mut path = Vec::new();
        let mut seen = BTreeSet::new();
        while let Some(Target::Cyclic { next, .. }) = self.resolved.get(name) {
            path.push(name);
            if !seen.insert(name) {
                return Some(path);
            }
            name = next;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_share_terminals_and_trace_cycles_from_each_caller() {
        let aliases: TypeAliases = [
            ("B", "C"),
            ("C", "B"),
            ("A", "C"),
            ("D", "B"),
            ("E", "A"),
            ("F", "G"),
            ("G", "Fruit"),
            ("F", "B"),
            ("H", "G"),
            ("I", "I"),
        ]
        .into_iter()
        .collect();
        for name in ["F", "G", "H", "Fruit"] {
            assert_eq!(aliases.resolve(name), Ok("Fruit"));
            assert_eq!(aliases.cycle_path(name), None);
        }
        assert_eq!(
            aliases.cycles().collect::<Vec<_>>(),
            [["C", "B", "C"].as_slice(), &["I", "I"]]
        );
        assert_eq!(aliases.resolve("E"), aliases.resolve("D"));
        assert_eq!(aliases.cycle_path("E").unwrap(), ["E", "A", "C", "B", "C"]);
        assert_eq!(aliases.cycle_path("D").unwrap(), ["D", "B", "C", "B"]);
    }
}
