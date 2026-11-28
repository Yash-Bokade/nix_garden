//! Talks to the Nix CLI and the filesystem. Everything that touches the
//! outside world lives here.

use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

use crate::model::{Generation, StorePath, STORE_DIR};

// ---------- store paths ----------

/// Parse the JSON from `nix path-info --json`.
/// Handles both shapes Nix has used: an array of objects with a `path`
/// field, and an object keyed by store path.
pub fn parse_path_info(json: &str) -> Result<Vec<StorePath>> {
    let value: Value = serde_json::from_str(json).context("nix output is not valid JSON")?;
    let mut out = Vec::new();

    match value {
        Value::Array(items) => {
            for item in &items {
                let path = item
                    .get("path")
                    .and_then(Value::as_str)
                    .context("array entry has no `path` field")?;
                out.push(from_entry(path, item));
            }
        }
        Value::Object(map) => {
            for (path, item) in &map {
                if item.is_null() {
                    continue; // Nix uses null for invalid paths
                }
                out.push(from_entry(path, item));
            }
        }
        _ => bail!("unexpected JSON shape from `nix path-info`"),
    }
    Ok(out)
}

fn from_entry(path: &str, item: &Value) -> StorePath {
    let nar_size = item.get("narSize").and_then(Value::as_u64).unwrap_or(0);
    let closure_size = item.get("closureSize").and_then(Value::as_u64);
    let references = item
        .get("references")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(full_path)
                .collect()
        })
        .unwrap_or_default();

    StorePath::new(&full_path(path), nar_size, references, closure_size)
}

/// Some Nix versions print bare "hash-name", others the full path.
fn full_path(s: &str) -> String {
    if s.starts_with('/') {
        s.to_string()
    } else {
        format!("{STORE_DIR}/{s}")
    }
}

/// Ask Nix for the full closure (recursive) of all the given roots, in one call.
pub fn fetch_closures(roots: &[String]) -> Result<Vec<StorePath>> {
    if roots.is_empty() {
        return Ok(Vec::new());
    }
    let output = Command::new("nix")
        .args([
            "--extra-experimental-features",
            "nix-command flakes",
            "path-info",
            "--json",
            "--recursive",
            "--size",
            "--closure-size",
        ])
        .args(roots)
        .output()
        .context("failed to run `nix`; is it on your PATH?")?;

    if !output.status.success() {
        bail!(
            "`nix path-info` failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let stdout = std::str::from_utf8(&output.stdout).context("nix output is not UTF-8")?;
    parse_path_info(stdout)
}

// ---------- generations ----------

/// "system-142-link" -> ("system", 142). "home-manager-7-link" -> ("home-manager", 7).
pub fn parse_link_name(name: &str) -> Option<(String, u32)> {
    let stem = name.strip_suffix("-link")?;
    let (profile, number) = stem.rsplit_once('-')?;
    Some((profile.to_string(), number.parse().ok()?))
}

/// Read all `<profile>-<N>-link` symlinks in one directory.
pub fn scan_profile_dir(dir: &Path) -> Result<Vec<Generation>> {
    let mut generations = Vec::new();

    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let Some((profile, number)) = parse_link_name(name) else {
            continue;
        };

        let link = entry.path();
        // Follow the whole symlink chain down to the real store path.
        let Ok(root) = std::fs::canonicalize(&link) else {
            continue;
        };
        let date = std::fs::symlink_metadata(&link)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        generations.push(Generation {
            profile,
            number,
            date,
            root: root.to_string_lossy().into_owned(),
        });
    }
    Ok(generations)
}

/// Directories where profile generation links usually live.
pub fn default_profile_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/nix/var/nix/profiles")];
    if let Ok(user) = std::env::var("USER") {
        dirs.push(PathBuf::from(format!(
            "/nix/var/nix/profiles/per-user/{user}"
        )));
    }
    if let Ok(home) = std::env::var("HOME") {
        // user profile and home-manager on newer Nix
        dirs.push(PathBuf::from(home).join(".local/state/nix/profiles"));
    }
    dirs.into_iter().filter(|d| d.is_dir()).collect()
}

pub fn list_generations() -> Result<Vec<Generation>> {
    let mut all = Vec::new();
    for dir in default_profile_dirs() {
        all.extend(scan_profile_dir(&dir)?);
    }
    all.sort_by(|a, b| {
        a.profile
            .cmp(&b.profile)
            .then(a.number.cmp(&b.number))
    });
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_link_names() {
        assert_eq!(parse_link_name("system-142-link"), Some(("system".into(), 142)));
        assert_eq!(
            parse_link_name("home-manager-7-link"),
            Some(("home-manager".into(), 7))
        );
        assert_eq!(parse_link_name("system"), None);
        assert_eq!(parse_link_name("default-link"), None);
    }

    #[test]
    fn parses_object_shape() {
        let json = r#"{
            "/nix/store/aaa-glibc-2.40": {"narSize": 100, "closureSize": 100, "references": ["/nix/store/aaa-glibc-2.40"]},
            "/nix/store/bbb-hello-2.12": {"narSize": 10, "closureSize": 110, "references": ["/nix/store/aaa-glibc-2.40"]},
            "/nix/store/ccc-gone": null
        }"#;
        let mut paths = parse_path_info(json).unwrap();
        paths.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[1].name, "hello-2.12");
        assert_eq!(paths[1].references, vec!["/nix/store/aaa-glibc-2.40"]);
    }

    #[test]
    fn parses_array_shape_with_bare_names() {
        let json = r#"[
            {"path": "/nix/store/bbb-hello-2.12", "narSize": 10, "references": ["aaa-glibc-2.40"]}
        ]"#;
        let paths = parse_path_info(json).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].references, vec!["/nix/store/aaa-glibc-2.40"]);
        assert_eq!(paths[0].reported_closure_size, None);
    }
}