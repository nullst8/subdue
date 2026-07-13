use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use subdue::resolver::resolve_all;

fn sample_candidates(n: usize) -> Vec<String> {
    let pool = [
        "www.google.com",
        "www.cloudflare.com",
        "www.github.com",
        "www.x.com",
        "www.mozilla.org",
    ];

    (0..n).map(|i| pool[i % pool.len()].to_string()).collect()
}

fn bench_resolve_concurrency(c: &mut Criterion) {
    let mut grp = c.benchmark_group("resolve_all_concurrency");
    grp.measurement_time(std::time::Duration::from_secs(30))

    let rt = tokio::runtime::Runtime::new().unwrap();

    for conc in [10, 50, 200].iter() {
        grp.bench_with_input(BenchmarkId::from_parameter(conc), conc, |b, &conc| {
            b.to_async(&rt).iter(|| async move {
                let candidates = sample_candidates(100);
                resolve_all(candidates, conc).await.unwrap();
            });
        });
    }

    grp.finish();
}

criterion_group!(benches, bench_resolve_concurrency);
criterion_main!(benches);