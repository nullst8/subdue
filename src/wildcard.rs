use rand::RngExt;
use rand::distr::Alphanumeric;
use std::collections::HashSet;
use std::net::IpAddr;

use crate::resolver::build_resolver;

const WILDCARD_PROBES: usize = 3;
const RANDOM_LABEL_LEN: usize = 16;

pub struct WildcardFilter {
    ips: HashSet<IpAddr>,
}

impl WildcardFilter {
    pub fn is_wildcard(&self, ips: &[IpAddr]) -> bool {
        ips.iter().any(|ip| self.ips.contains(ip))
    }

    pub fn detected(&self) -> bool {
        !self.ips.is_empty()
    }
}

fn random_label() -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(RANDOM_LABEL_LEN)
        .map(char::from)
        .collect::<String>()
        .to_lowercase()
}

pub async fn detect_wildcard(domain: &str) -> anyhow::Result<WildcardFilter> {
    let resolver = build_resolver()?;
    let mut wildcard_ips = HashSet::new();

    for _ in 0..WILDCARD_PROBES {
        let probe_name = format!("{}.{domain}", random_label());

        if let Ok(lookup) = resolver.lookup_ip(probe_name.as_str()).await {
            wildcard_ips.extend(lookup.iter());
        }
    }
    Ok(WildcardFilter { ips: wildcard_ips })
}
