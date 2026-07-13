mod resolver;

use resolver::resolve_all;
use std::fs;
use std::time::Instant;

const TARGET_DOMAIN: &str = "example.com";
const WORDLIST_PATH: &str = "wordlists/common.txt";
const CONCURRENCY: usize = 200;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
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

    println!("found {} live subdomain(s) in {:.2?}", results.len(), elapsed);
    for host in &results {
        println!("{} -> {:?}", host.name, host.ips);
    }

    Ok(())
}
