//! Benchmark fuzzy search performance.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use sshl::search::fuzzy;
use sshl::ssh::host::SshHost;

fn generate_hosts(n: usize) -> Vec<SshHost> {
    (0..n)
        .map(|i| {
            let mut h = SshHost::new(format!("host-{:04}", i));
            h.hostname = format!("10.{}.{}.{}", (i / 65536) % 256, (i / 256) % 256, i % 256);
            h.user = format!("user{}", i % 5);
            h.tags = vec![format!("group{}", i % 10)];
            h
        })
        .collect()
}

fn bench_fuzzy_search_small(c: &mut Criterion) {
    let hosts = generate_hosts(50);
    c.bench_function("fuzzy search 50 hosts", |b| {
        b.iter(|| fuzzy::fuzzy_search(black_box(&hosts), black_box("host-00")))
    });
}

fn bench_fuzzy_search_large(c: &mut Criterion) {
    let hosts = generate_hosts(1000);
    c.bench_function("fuzzy search 1000 hosts", |b| {
        b.iter(|| fuzzy::fuzzy_search(black_box(&hosts), black_box("host-05")))
    });
}

fn bench_fuzzy_search_empty_query(c: &mut Criterion) {
    let hosts = generate_hosts(500);
    c.bench_function("fuzzy search empty query 500 hosts", |b| {
        b.iter(|| fuzzy::fuzzy_search(black_box(&hosts), black_box("")))
    });
}

criterion_group!(
    benches,
    bench_fuzzy_search_small,
    bench_fuzzy_search_large,
    bench_fuzzy_search_empty_query
);
criterion_main!(benches);
