mod resolver;
mod sources;
mod wildcard;

use resolver::resolve_all;
use sources::Source;
use sources::bruteforce::BruteforceSource;
use sources::crtsh::CrtshSource;
use std::collections::HashSet;
use std::time::Instant;
use wildcard::detect_wildcard;

const TARGET_DOMAIN: &str = "slack.com";
const WORDLIST_PATH: &str = "wordlists/common.txt";
const CONCURRENCY: usize = 200;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let wildcard_filter = detect_wildcard(TARGET_DOMAIN).await?;
    if wildcard_filter.detected() {
        println!("!! Wildcard DNS detected on {TARGET_DOMAIN}\nfiltering fake hits...");
    }

    let sources: Vec<Box<dyn Source>> = vec![
        Box::new(BruteforceSource::new(WORDLIST_PATH)),
        Box::new(CrtshSource::new()),
    ];

    let mut all_candidates: HashSet<String> = HashSet::new();

    for source in &sources {
        match source.candidates(TARGET_DOMAIN).await {
            Ok(candidates) => {
                println!(
                    "[{}] loaded {} candidates for {TARGET_DOMAIN}",
                    source.name(),
                    candidates.len()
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
        "combined: {} unique candidates for {TARGET_DOMAIN}",
        candidates.len()
    );

    let start = Instant::now();
    let results = resolve_all(candidates, CONCURRENCY).await?;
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
