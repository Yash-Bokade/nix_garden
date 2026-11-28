//! The reference graph, held in memory. Hand-rolled adjacency maps are plenty
//! at this scale; switch to petgraph later only if you need its algorithms.

use std::collections::{BTreeSet, HashMap};

use crate::model::{Closure, StorePath};

pub struct Graph {
    nodes: HashMap<String, StorePath>,
    /// Reverse edges: path -> everything that refers to it.
    referrers: HashMap<String, Vec<String>>,
}

impl Graph {
    pub fn from_paths(paths: Vec<StorePath>) -> Self {
        let mut referrers: HashMap<String, Vec<String>> = HashMap::new();
        for p in &paths {
            for r in &p.references {
                if r != &p.path {
                    referrers.entry(r.clone()).or_default().push(p.path.clone());
                }
            }
        }
        let nodes = paths.into_iter().map(|p| (p.path.clone(), p)).collect();
        Self { nodes, referrers }
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn get(&self, path: &str) -> Option<&StorePath> {
        self.nodes.get(path)
    }

    pub fn referrers_of(&self, path: &str) -> &[String] {
        self.referrers.get(path).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Everything reachable from `root`, including `root` itself.
    pub fn closure(&self, root: &str) -> Closure {
        let mut members = BTreeSet::new();
        let mut stack = vec![root.to_string()];

        while let Some(current) = stack.pop() {
            if !members.insert(current.clone()) {
                continue; // already visited
            }
            if let Some(node) = self.nodes.get(&current) {
                for r in &node.references {
                    if !members.contains(r) {
                        stack.push(r.clone());
                    }
                }
            }
        }

        let total_size = members
            .iter()
            .filter_map(|p| self.nodes.get(p))
            .map(|n| n.nar_size)
            .sum();

        Closure {
            root: root.to_string(),
            members,
            total_size,
        }
    }

    /// The `n` biggest paths by their own size, biggest first.
    pub fn largest(&self, n: usize) -> Vec<&StorePath> {
        let mut all: Vec<&StorePath> = self.nodes.values().collect();
        all.sort_by(|a, b| b.nar_size.cmp(&a.nar_size).then(a.path.cmp(&b.path)));
        all.truncate(n);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sp(name: &str, size: u64, refs: &[&str]) -> StorePath {
        StorePath::new(
            &format!("/nix/store/{name}"),
            size,
            refs.iter().map(|r| format!("/nix/store/{r}")).collect(),
            None,
        )
    }

    // a -> b, a -> c, b -> c (c is shared)
    fn sample() -> Graph {
        Graph::from_paths(vec![
            sp("h1-a", 1, &["h1-a", "h2-b", "h3-c"]),
            sp("h2-b", 10, &["h3-c"]),
            sp("h3-c", 100, &[]),
        ])
    }

    #[test]
    fn closure_counts_shared_paths_once() {
        let g = sample();
        let c = g.closure("/nix/store/h1-a");
        assert_eq!(c.members.len(), 3);
        assert_eq!(c.total_size, 111);
    }

    #[test]
    fn referrers_work() {
        let g = sample();
        assert_eq!(g.referrers_of("/nix/store/h3-c").len(), 2);
    }

    #[test]
    fn largest_is_sorted() {
        let g = sample();
        let top = g.largest(2);
        assert_eq!(top[0].name, "c");
        assert_eq!(top[1].name, "b");
    }
}