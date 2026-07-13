use async_trait::async_trait;
use serde::Deserialize;
use std::{collections::HashSet, time::Duration};

use super::Source;

#[derive(Debug, Deserialize)]
struct CrtshEntry {
    name_value: String,
}

pub struct CrtshSource {
    max_retries: u32,
}

impl CrtshSource {
    pub fn new() -> Self {
        Self { max_retries: 3 }
    }

    async fn fetch_with_retry(&self, url: &str) -> anyhow::Result<Vec<CrtshEntry>> {
        let mut last_err = None;

        for attempt in 1..=self.max_retries {
            match reqwest::get(url).await {
                Ok(resp) if resp.status().is_success() => {
                    return Ok(resp.json().await?);
                }
                Ok(resp) => {
                    last_err = Some(anyhow::anyhow!("crt.sh returned status {}", resp.status()));
                }
                Err(e) => {
                    last_err = Some(anyhow::anyhow!(e));
                }
            }

            if attempt < self.max_retries {
                let backoff = Duration::from_secs(2u64.pow(attempt - 1));
                tokio::time::sleep(backoff).await;
            }
        }

        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("crt.sh request failed")))
    }
}

#[async_trait]
impl Source for CrtshSource {
    fn name(&self) -> &'static str {
        "crtsh"
    }

    async fn candidates(&self, domain: &str) -> anyhow::Result<Vec<String>> {
        let url = format!("https://crt.sh/?q={domain}&output=json");

        let entries = self.fetch_with_retry(&url).await?;
        let mut seen = HashSet::new();

        for entry in entries {
            for name in entry.name_value.split('\n') {
                let name = name.trim().to_lowercase();
                if !name.is_empty() && !name.starts_with('*') {
                    seen.insert(name);
                }
            }
        }

        Ok(seen.into_iter().collect())
    }
}
