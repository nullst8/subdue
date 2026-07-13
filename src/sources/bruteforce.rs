use async_trait::async_trait;
use std::fs;
use std::path::PathBuf;

use super::Source;

pub struct BruteforceSource {
    wordlist_path: PathBuf,
}

impl BruteforceSource {
    pub fn new(wordlist_path: impl Into<PathBuf>) -> Self {
        Self {
            wordlist_path: wordlist_path.into(),
        }
    }
}

#[async_trait]
impl Source for BruteforceSource {
    fn name(&self) -> &'static str {
        "bruteforce"
    }

    async fn candidates(&self, domain: &str) -> anyhow::Result<Vec<String>> {
        let wordlist = fs::read_to_string(&self.wordlist_path)?;

        let candidates = wordlist
            .lines()
            .map(|w| w.trim())
            .filter(|w| !w.is_empty())
            .map(|w| format!("{w}.{domain}"))
            .collect();

        Ok(candidates)
    }
}
