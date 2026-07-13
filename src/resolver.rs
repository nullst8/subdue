use hickory_resolver::Resolver;
use hickory_resolver::config::{CLOUDFLARE, ResolverConfig};
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use std::net::IpAddr;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Debug, Clone)]
pub struct ResolvedHost {
    pub name: String,
    pub ips: Vec<IpAddr>,
}

pub type DnsResolver = Resolver<TokioRuntimeProvider>;

pub fn build_resolver() -> anyhow::Result<Arc<DnsResolver>> {
    let resolver = Resolver::builder_with_config(
        ResolverConfig::udp_and_tcp(&CLOUDFLARE),
        TokioRuntimeProvider::default(),
    )
    .build()?;

    Ok(Arc::new(resolver))
}

pub async fn resolve_all(
    candidates: Vec<String>,
    concurrency: usize,
) -> anyhow::Result<Vec<ResolvedHost>> {
    let resolver = build_resolver()?;

    let semaphore = Arc::new(Semaphore::new(concurrency));
    let mut tasks = JoinSet::new();

    for name in candidates {
        let resolver = Arc::clone(&resolver);
        let semaphore = Arc::clone(&semaphore);

        tasks.spawn(async move {
            let _permit = semaphore.acquire().await.expect("semaphore closed");

            match resolver.lookup_ip(name.as_str()).await {
                Ok(lookup) => {
                    let ips: Vec<IpAddr> = lookup.iter().collect();
                    Some(ResolvedHost { name, ips })
                }
                Err(_) => None,
            }
        });
    }

    let mut results = Vec::new();
    while let Some(res) = tasks.join_next().await {
        if let Some(Some(host)) = res.ok() {
            results.push(host);
        }
    }

    Ok(results)
}
