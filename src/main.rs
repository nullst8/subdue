mod cli;
mod output;
mod resolver;
mod sources;
mod wildcard;

use clap::Parser;
use cli::Cli;
use output::ScanReport;
use resolver::resolve_all;
use sources::Source;
use sources::bruteforce::BruteforceSource;
use sources::crtsh::CrtshSource;
use std::collections::HashSet;
use std::time::Instant;
use wildcard::detect_wildcard;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let wildcard_filter = detect_wildcard(&cli.domain).await?;

    let mut sources: Vec<Box<dyn Source>> = vec![Box::new(CrtshSource::new())];

    if !cli.passive_only {
        sources.push(Box::new(BruteforceSource::new(
            cli.wordlist.as_ref().expect("wordlist required"),
        )));
    }

    let mut all_candidates: HashSet<String> = HashSet::new();

    for source in &sources {
        match source.candidates(&cli.domain).await {
            Ok(candidates) => {
                all_candidates.extend(candidates);
            }
            Err(e) => {
                eprintln!("[{}] failed: {e}", source.name());
            }
        }
    }

    let candidates: Vec<String> = all_candidates.into_iter().collect();
    let cand_found = candidates.len();

    let start = Instant::now();
    let results = resolve_all(candidates, cli.concurrency).await?;
    let elapsed = start.elapsed();

    let total = results.len();

    let real_hits: Vec<_> = results
        .into_iter()
        .filter(|host| !wildcard_filter.is_wildcard(&host.ips))
        .collect();

    let wild_count = total - real_hits.len();

    let report = ScanReport {
        domain: cli.domain.clone(),
        wildcard_detected: wildcard_filter.detected(),
        candidates_found: cand_found,
        total_resolved: total,
        filtered_as_wildcard: wild_count,
        elapsed,
        hits: real_hits,
    };

    report.print(cli.json);

    Ok(())
}
