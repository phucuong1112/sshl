//! Benchmark config parser performance.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use sshl::ssh::config_parser;

fn generate_large_config(n: usize) -> String {
    let mut config = String::new();
    for i in 0..n {
        config.push_str(&format!(
            "# tag: group{}\nHost host-{:04}\n  HostName 10.{}.{}.{}\n  User user{}\n\n",
            i % 5,
            i,
            (i / 65536) % 256,
            (i / 256) % 256,
            i % 256,
            i % 3
        ));
    }
    config
}

fn bench_parse_small_config(c: &mut Criterion) {
    let config = generate_large_config(10);
    c.bench_function("parse 10 hosts", |b| {
        b.iter(|| config_parser::parse_ssh_config_str(black_box(&config), "bench"))
    });
}

fn bench_parse_medium_config(c: &mut Criterion) {
    let config = generate_large_config(100);
    c.bench_function("parse 100 hosts", |b| {
        b.iter(|| config_parser::parse_ssh_config_str(black_box(&config), "bench"))
    });
}

fn bench_parse_large_config(c: &mut Criterion) {
    let config = generate_large_config(1000);
    c.bench_function("parse 1000 hosts", |b| {
        b.iter(|| config_parser::parse_ssh_config_str(black_box(&config), "bench"))
    });
}

criterion_group!(
    benches,
    bench_parse_small_config,
    bench_parse_medium_config,
    bench_parse_large_config
);
criterion_main!(benches);
