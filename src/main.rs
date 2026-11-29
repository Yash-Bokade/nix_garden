use anyhow::Result;
use clap::Parser;
use nix_garden::fmt::{format_date, human_size};
use nix_garden::{app, garden, graph::Graph, load_or_scan};

#[derive(Parser)]
#[command(version, about = "Your /nix/store as a living garden")]
struct Cli {
    /// Print the plain text report instead of opening the garden.
    #[arg(long)]
    report: bool,

    /// Ignore the cache and scan the store again.
    #[arg(long)]
    rescan: bool,

    /// Report: show what retiring generations would free, e.g. --retire system:12,13,14
    #[arg(long)]
    retire: Option<String>,

    /// Report: how many of the biggest paths to list.
    #[arg(long, default_value_t = 20)]
    top: usize,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if !cli.report && cli.retire.is_none() {
        eprintln!("Loading garden...");
        let scan = load_or_scan(cli.rescan)?;
        return app::run(scan);
    }

    print_report(&cli)
}

fn print_report(cli: &Cli) -> Result<()> {
    let scan = load_or_scan(cli.rescan)?;
    let graph = Graph::from_paths(scan.paths.clone());
    let garden = garden::build(&graph, &scan.generations);

    println!(
        "Garden: {} trees, {} distinct store paths",
        garden.trees.len(),
        garden.union_paths
    );
    println!(
        "{:<16} {:>5}  {:<10}  {:>10}  {:>10}  {:>10}",
        "profile", "gen", "date", "closure", "unique", "shared"
    );
    for t in &garden.trees {
        println!(
            "{:<16} {:>5}  {:<10}  {:>10}  {:>10}  {:>10}",
            t.generation.profile,
            t.generation.number,
            format_date(t.generation.date),
            human_size(t.total_size),
            human_size(t.unique_size),
            human_size(t.shared_size)
        );
    }

    println!("\nSoil (paths every generation of a profile holds)");
    for (profile, soil) in &garden.soils {
        println!(
            "  {:<14} {:>10} in {} paths ({} generations)",
            profile,
            human_size(soil.size),
            soil.paths.len(),
            soil.generations
        );
    }
    println!(
        "Sum of closures: {}  |  Real footprint (each path once): {}",
        human_size(garden.sum_of_closures()),
        human_size(garden.union_size)
    );

    if let Some(tallest) = garden.trees.iter().max_by_key(|t| t.unique_size) {
        println!(
            "\nTallest tree: {} generation {} keeps {} alive, {} of it only this generation.",
            tallest.generation.profile,
            tallest.generation.number,
            human_size(tallest.total_size),
            human_size(tallest.unique_size)
        );
    }

    if let Some(spec) = &cli.retire {
        let (profile, numbers) = parse_retire(spec)?;
        let picked = garden.find_trees(&profile, &numbers);
        let freed = garden.freed_by(&picked);
        println!(
            "\nRetiring {} of {} requested {} generations would free {} ({} paths)",
            picked.len(),
            numbers.len(),
            profile,
            human_size(freed.size),
            freed.paths
        );
        println!("(only counts the generation links we scanned; other GC roots may keep some of it)");
    }

    println!("\nTop {} biggest paths", cli.top);
    for p in graph.largest(cli.top) {
        let short: String = p.hash.chars().take(8).collect();
        println!("{:>10}  {}-{}", human_size(p.nar_size), short, p.name);
    }
    Ok(())
}

/// "system:12,13,14" -> ("system", [12, 13, 14])
fn parse_retire(spec: &str) -> Result<(String, Vec<u32>)> {
    let (profile, list) = spec
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("expected PROFILE:N,N,N, e.g. system:12,13,14"))?;
    let numbers = list
        .split(',')
        .map(|n| n.trim().parse::<u32>())
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok((profile.to_string(), numbers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_retire_spec() {
        assert_eq!(
            parse_retire("system:12,13").unwrap(),
            ("system".to_string(), vec![12, 13])
        );
        assert!(parse_retire("system").is_err());
        assert!(parse_retire("system:x").is_err());
    }
}
