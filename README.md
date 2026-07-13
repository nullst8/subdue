# subdue
 
Yet another fast as fuck, concurrent subdomain enumerator written in Rust. Combines active bruteforcing with passive Certificate Transparency lookup, resolves candidates concurrently under a bounded worker pool, and filters out wildcard DNS noise automatically.
 
 ## Features
 
- **Active enumeration** — wordlist-driven bruteforce resolution against the target domain
- **Passive enumeration** — queries [crt.sh](https://crt.sh) Certificate Transparency logs for subdomains that have ever had a TLS certificate issued, with automatic retry/backoff for crt.sh's well-known flakiness
- **Bounded concurrency** — thousands of DNS lookups can be in flight, capped by a configurable semaphore so you don't exhaust file descriptors or get rate-limited
- **Wildcard DNS detection** — probes with random garbage names before scanning; automatically filters out false positives on domains where every subdomain "resolves"
- **Pluggable source architecture** — active and passive enumeration share one `Source` trait, so adding a new data source doesn't touch the rest of the pipeline
- **JSON or plaintext output** — pipe results into other tools with `--json`

## Usage
 
```bash
# Active + passive enumeration
subdue --domain example.com --wordlist wordlists/common.txt
 
# Passive only (no brute-force guessing)
subdue --domain example.com --passive-only
 
# Tune concurrency
subdue --domain example.com --wordlist wordlists/common.txt --concurrency 500
 
# Machine-readable output
subdue --domain example.com --wordlist wordlists/common.txt --json
```
 
```
$ subdue --domain example.com --wordlist wordlists/common.txt
[crtsh] found 4 candidates
[bruteforce] found 7 candidates
Combined: 9 unique candidates for example.com
Found 1 live subdomain(s) in 96.83ms (0 filtered as wildcard noise)
  www.example.com -> [2606:4700:10::ac42:93f3, 172.66.147.243, 104.20.23.154]
```

## Benchmarks
 
Benchmarked with `criterion` (`cargo bench`) against 100 distinct subdomains of a real DNS domains, so every lookup is a genuine, uncached network round-trip rather than a cache hit — this isolates concurrency behavior from DNS caching effects.
 
| Concurrency | Time (mean) |
|---|---|
| 10  | ~204 ms |
| 50  | ~220 ms |
| 200 | ~209 ms |
 
These numbers reflect real DNS infrastructure, not a synthetic benchmark — expect run-to-run variance (criterion reported a ~1% outlier rate, consistent with normal network jitter) and results will vary based on network conditions and resolver load. Full statistical detail and graphs are in `target/criterion/` after running `cargo bench`.

## Building
 
```bash
cargo build --release
cargo bench   # run benchmarks, generates target/criterion/ report
```

