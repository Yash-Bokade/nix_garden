//! Save and load scan results so we don't re-scan the store every run.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::model::{Generation, StorePath};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scan {
    /// Unix timestamp of when the scan was made.
    pub created: u64,
    pub generations: Vec<Generation>,
    pub paths: Vec<StorePath>,
}

pub fn cache_file() -> Result<PathBuf> {
    let base = match std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?).join(".cache"),
    };
    Ok(base.join("nix-garden").join("scan.json"))
}

pub fn save(scan: &Scan) -> Result<()> {
    let file = cache_file()?;
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&file, serde_json::to_vec(scan)?)
        .with_context(|| format!("writing {}", file.display()))
}

pub fn load() -> Result<Option<Scan>> {
    let file = cache_file()?;
    if !file.exists() {
        return Ok(None);
    }
    let bytes = std::fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
    let scan = serde_json::from_slice(&bytes).context("cache file is corrupt")?;
    Ok(Some(scan))
}