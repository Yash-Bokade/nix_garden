use anyhow::Result;
use clap::Parser;
use nix_garden::{graph::Graph, load_or_scan};

#[derive(Parser)]
#[command(version, about = "Your /nix/store as a living garden (data layer CLI)")]
struct Cli {
    /// Ignore the cache and scan the store again.
    #[arg(long)]
    rescan: bool,

    /// How many of the biggest paths to list.
    #[arg(long, default_value_t = 20)]
    top: usize,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let scan = load_or_scan(cli.rescan)?;
    let graph = Graph::from_paths(scan.paths.clone());

    println!("Generations ({} store paths scanned)", graph.len());
    println!("{:<16} {:>5}  {:<10}  {:>10}", "profile", "gen", "date", "closure");
    for g in &scan.generations {
        let closure = graph.closure(&g.root);
        println!(
            "{:<16} {:>5}  {:<10}  {:>10}",
            g.profile,
            g.number,
            format_date(g.date),
            human_size(closure.total_size)
        );
    }

    println!("\nTop {} biggest paths", cli.top);
    for p in graph.largest(cli.top) {
        let short: String = p.hash.chars().take(8).collect();
        println!("{:>10}  {}-{}", human_size(p.nar_size), short, p.name);
    }
    Ok(())
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Unix seconds -> "YYYY-MM-DD" (UTC), without pulling in a date crate.
fn format_date(secs: u64) -> String {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_dates() {
        assert_eq!(format_date(0), "1970-01-01");
        assert_eq!(format_date(1_700_000_000), "2023-11-14");
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1.5 KiB");
    }
}