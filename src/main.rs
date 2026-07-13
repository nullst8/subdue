mod resolver;
mod wildcard;

use resolver::resolve_all;
use std::fs;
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

    let wordlist = fs::read_to_string(WORDLIST_PATH)?;

    let candidates: Vec<String> = wordlist
        .lines()
        .map(|word| word.trim())
        .filter(|word| !word.is_empty())
        .map(|word| format!("{word}.{TARGET_DOMAIN}"))
        .collect();

    println!("loaded {} candidates for {TARGET_DOMAIN}", candidates.len());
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
