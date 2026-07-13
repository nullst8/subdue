pub mod bruteforce;
pub mod crtsh;

use async_trait::async_trait;

#[async_trait]
pub trait Source {
    fn name(&self) -> &'static str;

    async fn candidates(&self, domain: &str) -> anyhow::Result<Vec<String>>;
}
