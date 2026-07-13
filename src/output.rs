use crate::resolver::ResolvedHost;
use serde::Serialize;

pub struct ScanReport {
    pub domain: String,
    pub wildcard_detected: bool,
    pub candidates_found: usize,
    pub total_resolved: usize,
    pub filtered_as_wildcard: usize,
    pub elapsed: std::time::Duration,
    pub hits: Vec<ResolvedHost>,
}

#[derive(Serialize)]
pub struct JsonReport {
    pub domain: String,
    pub wildcard_detected: bool,
    pub candidates_found: usize,
    pub total_resolved: usize,
    pub filtered_as_wildcard: usize,
    pub elapsed_ms: u128,
    pub hits: Vec<JsonHost>,
}

#[derive(Serialize)]
struct JsonHost {
    name: String,
    ips: Vec<String>,
}

impl ScanReport {
    pub fn print(&self, as_json: bool) {
        if as_json {
            self.print_json();
        } else {
            self.print_plain();
        }
    }

    fn print_plain(&self) {
        if self.wildcard_detected {
            println!(
                "!! wildcard DNS detected on {}\nfiltering fake hits...",
                self.domain
            );
        }

        println!(
            "combined: {} unique candidates for {}",
            self.candidates_found, self.domain
        );

        println!(
            "found {} live subdomain(s) in {:.2?} ({} IPs filtered as wildcard",
            self.hits.len(),
            self.elapsed,
            self.filtered_as_wildcard
        );

        for host in &self.hits {
            println!("{} -> {:?}", host.name, host.ips);
        }
    }

    fn print_json(&self) {
        let json_report = JsonReport {
            domain: self.domain.clone(),
            wildcard_detected: self.wildcard_detected,
            candidates_found: self.candidates_found,
            total_resolved: self.total_resolved,
            filtered_as_wildcard: self.filtered_as_wildcard,
            elapsed_ms: self.elapsed.as_millis(),
            hits: self
                .hits
                .iter()
                .map(|host| JsonHost {
                    name: host.name.clone(),
                    ips: host.ips.iter().map(|ip| ip.to_string()).collect(),
                })
                .collect(),
        };

        match serde_json::to_string_pretty(&json_report) {
            Ok(s) => println!("{s}"),
            Err(e) => eprintln!("failed to serialize JSON ouput: {e}"),
        }
    }
}
