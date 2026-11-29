//! The garden model: turns the store graph into trees, shared roots and soil.
//! The rules this implements are written down in GARDEN.md.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::graph::Graph;
use crate::model::{Closure, Generation};

/// One tree = one generation.
#[derive(Debug, Clone)]
pub struct Tree {
    pub generation: Generation,
    /// Size of everything this generation keeps alive (its closure).
    pub total_size: u64,
    /// Height: bytes owned by this generation alone, i.e. what deleting
    /// only this generation would free (relative to the scanned roots).
    pub unique_size: u64,
    /// Bytes also held by at least one other tree.
    pub shared_size: u64,
    /// Size of this tree's profile soil (paths every generation of the
    /// profile holds). It is part of `shared_size`. 0 if the profile has one generation.
    pub soil_size: u64,
    /// Store paths only this tree keeps alive, biggest first.
    pub unique_paths: Vec<String>,
}

/// Paths held by every generation of one profile: that profile's forest floor.
#[derive(Debug, Clone, Default)]
pub struct Soil {
    pub generations: usize,
    pub size: u64,
    /// Biggest first.
    pub paths: Vec<String>,
}

/// Who holds a path.
#[derive(Debug, Clone)]
struct Holders {
    size: u64,
    /// Indices into `Garden::trees`.
    trees: Vec<usize>,
}

/// What a set of retired generations would free.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Freed {
    pub size: u64,
    pub paths: usize,
}

#[derive(Debug, Clone)]
pub struct Garden {
    pub trees: Vec<Tree>,
    /// One soil per profile (only profiles with 2 or more generations).
    pub soils: BTreeMap<String, Soil>,
    /// Every distinct path held by at least one tree, counted once.
    pub union_size: u64,
    pub union_paths: usize,
    holders: HashMap<String, Holders>,
}

impl Garden {
    /// Sum of all closures. This is the *misleading* number: shared paths
    /// are counted once per tree. Compare it with `union_size`.
    pub fn sum_of_closures(&self) -> u64 {
        self.trees.iter().map(|t| t.total_size).sum()
    }

    /// What retiring the trees at these indices would free: every path whose
    /// holders are *all* inside the selection. Only counts the roots we scanned.
    pub fn freed_by(&self, selected: &[usize]) -> Freed {
        let selected: HashSet<usize> = selected.iter().copied().collect();
        let mut freed = Freed::default();
        for h in self.holders.values() {
            if h.trees.iter().all(|t| selected.contains(t)) {
                freed.size += h.size;
                freed.paths += 1;
            }
        }
        freed
    }

    /// Indices of the trees in `profile` whose generation number is in `numbers`.
    pub fn find_trees(&self, profile: &str, numbers: &[u32]) -> Vec<usize> {
        self.trees
            .iter()
            .enumerate()
            .filter(|(_, t)| t.generation.profile == profile && numbers.contains(&t.generation.number))
            .map(|(i, _)| i)
            .collect()
    }
}

/// Build the garden. Every generation of every profile is one tree, and
/// ownership is counted across all of them at once.
pub fn build(graph: &Graph, generations: &[Generation]) -> Garden {
    let closures: Vec<Closure> = generations.iter().map(|g| graph.closure(&g.root)).collect();
    let size_of = |path: &str| graph.get(path).map(|p| p.nar_size).unwrap_or(0);

    // path -> which trees hold it
    let mut holders: HashMap<String, Holders> = HashMap::new();
    for (index, closure) in closures.iter().enumerate() {
        for path in &closure.members {
            holders
                .entry(path.clone())
                .or_insert_with(|| Holders {
                    size: size_of(path),
                    trees: Vec::new(),
                })
                .trees
                .push(index);
        }
    }

    // Soil per profile: paths every generation of that profile holds.
    let mut by_profile: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (index, g) in generations.iter().enumerate() {
        by_profile.entry(g.profile.as_str()).or_default().push(index);
    }
    let mut soils: BTreeMap<String, Soil> = BTreeMap::new();
    for (profile, indices) in &by_profile {
        if indices.len() < 2 {
            continue;
        }
        let mut found: Vec<(&str, u64)> = holders
            .iter()
            .filter(|(_, h)| indices.iter().all(|i| h.trees.contains(i)))
            .map(|(path, h)| (path.as_str(), h.size))
            .collect();
        found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        soils.insert(
            profile.to_string(),
            Soil {
                generations: indices.len(),
                size: found.iter().map(|(_, s)| s).sum(),
                paths: found.into_iter().map(|(p, _)| p.to_string()).collect(),
            },
        );
    }

    let trees = generations
        .iter()
        .zip(&closures)
        .map(|(generation, closure)| {
            let mut unique: Vec<(&str, u64)> = Vec::new();
            let mut shared_size = 0;

            for path in &closure.members {
                let h = &holders[path.as_str()];
                if h.trees.len() == 1 {
                    unique.push((path.as_str(), h.size));
                } else {
                    shared_size += h.size;
                }
            }
            unique.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

            let soil_size = soils
                .get(&generation.profile)
                .map(|s| s.size)
                .unwrap_or(0);

            Tree {
                generation: generation.clone(),
                total_size: closure.total_size,
                unique_size: unique.iter().map(|(_, s)| s).sum(),
                shared_size,
                soil_size,
                unique_paths: unique.into_iter().map(|(p, _)| p.to_string()).collect(),
            }
        })
        .collect::<Vec<_>>();

    Garden {
        trees,
        soils,
        union_size: holders.values().map(|h| h.size).sum(),
        union_paths: holders.len(),
        holders,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::StorePath;

    fn sp(name: &str, size: u64, refs: &[&str]) -> StorePath {
        StorePath::new(
            &format!("/nix/store/{name}"),
            size,
            refs.iter().map(|r| format!("/nix/store/{r}")).collect(),
            None,
        )
    }

    fn generation(profile: &str, number: u32, root: &str) -> Generation {
        Generation {
            profile: profile.into(),
            number,
            date: 0,
            root: format!("/nix/store/{root}"),
        }
    }

    // c(100) is shared. a(1)->c, d(2)->c, e(5) stands alone.
    fn sample_graph() -> Graph {
        Graph::from_paths(vec![
            sp("h1-a", 1, &["h3-c"]),
            sp("h3-c", 100, &[]),
            sp("h4-d", 2, &["h3-c"]),
            sp("h5-e", 5, &[]),
        ])
    }

    fn sample_generations() -> Vec<Generation> {
        vec![
            generation("system", 1, "h1-a"),
            generation("system", 2, "h4-d"),
            generation("home-manager", 1, "h5-e"),
        ]
    }

    #[test]
    fn unique_and_shared() {
        let g = build(&sample_graph(), &sample_generations());
        assert_eq!(g.trees[0].unique_size, 1);
        assert_eq!(g.trees[1].unique_size, 2);
        assert_eq!(g.trees[2].unique_size, 5);
        assert_eq!(g.trees[0].shared_size, 100);
        assert_eq!(g.union_size, 108);
        assert_eq!(g.sum_of_closures(), 101 + 102 + 5);
    }

    #[test]
    fn unique_plus_shared_equals_total() {
        let g = build(&sample_graph(), &sample_generations());
        for tree in &g.trees {
            assert_eq!(tree.unique_size + tree.shared_size, tree.total_size);
        }
    }

    #[test]
    fn soil_is_per_profile() {
        let g = build(&sample_graph(), &sample_generations());
        // the system profile's two generations share c
        assert_eq!(g.soils["system"].size, 100);
        assert_eq!(g.soils["system"].paths.len(), 1);
        // a profile with one generation has no soil
        assert!(!g.soils.contains_key("home-manager"));
        assert_eq!(g.trees[0].soil_size, 100);
        assert_eq!(g.trees[2].soil_size, 0);
    }

    #[test]
    fn freed_by_needs_all_holders_selected() {
        let g = build(&sample_graph(), &sample_generations());
        assert_eq!(g.freed_by(&[0]).size, 1); // c is still held by tree 1
        assert_eq!(g.freed_by(&[0, 1]).size, 103); // a + d + c
        assert_eq!(g.freed_by(&[0, 1]).paths, 3);
        assert_eq!(g.freed_by(&[0, 1, 2]).size, 108);
        assert_eq!(g.freed_by(&[]).size, 0);
    }

    #[test]
    fn finds_trees_by_profile_and_number() {
        let g = build(&sample_graph(), &sample_generations());
        assert_eq!(g.find_trees("system", &[2]), vec![1]);
        assert_eq!(g.find_trees("system", &[1, 2]), vec![0, 1]);
        assert!(g.find_trees("system", &[9]).is_empty());
    }

    #[test]
    fn identical_roots_free_nothing_alone() {
        let gens = vec![generation("system", 1, "h4-d"), generation("system", 2, "h4-d")];
        let g = build(&sample_graph(), &gens);
        assert_eq!(g.trees[0].unique_size, 0);
        assert_eq!(g.freed_by(&[0]).size, 0);
        assert_eq!(g.freed_by(&[0, 1]).size, 102);
    }
}