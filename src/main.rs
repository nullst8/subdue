mod cli;
mod resolver;
mod sources;
mod wildcard;

use clap::Parser;
use cli::Cli;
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
    if wildcard_filter.detected() {
        println!(
            "!! Wildcard DNS detected on {}\nfiltering fake hits...",
            cli.domain
        );
    }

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
                println!(
                    "[{}] loaded {} candidates for {}",
                    source.name(),
                    candidates.len(),
                    cli.domain
                );

                all_candidates.extend(candidates);
            }
            Err(e) => {
                eprintln!("[{}] failed: {e}", source.name());
            }
        }
    }

    let candidates: Vec<String> = all_candidates.into_iter().collect();
    println!(
        "combined: {} unique candidates for {}",
        candidates.len(),
        cli.domain
    );

    let start = Instant::now();
    let results = resolve_all(candidates, cli.concurrency).await?;
    let elapsed = start.elapsed();

    let total = results.len();

    let real_hits: Vec<_> = results
        .into_iter()
        .filter(|host| !wildcard_filter.is_wildcard(&host.ips))
        .collect();

    let wild_count = total - real_hits.len();

    println!(
        "found {} live subdomain(s) in {:.2?} ({wild_count} IP addresses filtered as wildcards)",
        real_hits.len(),
        elapsed
    );
    for host in &real_hits {
        println!("{} -> {:?}", host.name, host.ips);
    }

    Ok(())
}
