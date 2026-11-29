//! Nix Garden. The data layer (model, collect, graph, garden, cache) knows
//! nothing about the UI; the TUI (app, ui, theme) sits on top of it.

pub mod app;
pub mod cache;
pub mod collect;
pub mod fmt;
pub mod garden;
pub mod graph;
pub mod model;
pub mod theme;
pub mod ui;

use anyhow::Result;
use std::time::{SystemTime, UNIX_EPOCH};

/// Do a full scan: find generations, then ask Nix for the closures of all their roots.
pub fn scan() -> Result<cache::Scan> {
    let generations = collect::list_generations()?;

    let mut roots: Vec<String> = generations.iter().map(|g| g.root.clone()).collect();
    roots.sort();
    roots.dedup();

    let paths = collect::fetch_closures(&roots)?;
    let created = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    Ok(cache::Scan {
        created,
        generations,
        paths,
    })
}

/// Use the cache if it exists (and `rescan` is false), otherwise scan and save.
pub fn load_or_scan(rescan: bool) -> Result<cache::Scan> {
    if !rescan {
        if let Some(scan) = cache::load().ok().flatten() {
            return Ok(scan);
        }
    }
    let scan = scan()?;
    if let Err(e) = cache::save(&scan) {
        eprintln!("warning: could not write cache: {e:#}");
    }
    Ok(scan)
}
