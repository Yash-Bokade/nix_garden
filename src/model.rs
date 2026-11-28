//! Our own types. These are deliberately separate from Nix's JSON shape,
//! so a change in Nix's output format only touches `collect.rs`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const STORE_DIR: &str = "/nix/store";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorePath {
    /// Full path, e.g. /nix/store/abc...-hello-2.12
    pub path: String,
    /// The 32-character hash part.
    pub hash: String,
    /// The name part after the hash, e.g. "hello-2.12".
    pub name: String,
    /// Size of this path alone, in bytes.
    pub nar_size: u64,
    /// Full store paths this path refers to.
    pub references: Vec<String>,
    /// The closure size Nix reported (if asked for). Used to validate our own math.
    pub reported_closure_size: Option<u64>,
}

impl StorePath {
    pub fn new(
        path: &str,
        nar_size: u64,
        references: Vec<String>,
        reported_closure_size: Option<u64>,
    ) -> Self {
        let (hash, name) = split_store_path(path);
        Self {
            path: path.to_string(),
            hash,
            name,
            nar_size,
            references,
            reported_closure_size,
        }
    }
}

/// Split "/nix/store/<hash>-<name>" into (hash, name).
pub fn split_store_path(path: &str) -> (String, String) {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.split_once('-') {
        Some((hash, name)) => (hash.to_string(), name.to_string()),
        None => (base.to_string(), String::new()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Generation {
    /// "system", "home-manager", "profile", ...
    pub profile: String,
    pub number: u32,
    /// Unix timestamp (seconds) of when the generation link was created.
    pub date: u64,
    /// The store path the generation link points to.
    pub root: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closure {
    pub root: String,
    pub members: BTreeSet<String>,
    pub total_size: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_hash_and_name() {
        let (h, n) = split_store_path("/nix/store/abc123-hello-2.12");
        assert_eq!(h, "abc123");
        assert_eq!(n, "hello-2.12");
    }
}