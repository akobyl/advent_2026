//! `cargo bench` (or `just bench [day]`). Days without an input file are skipped.
use aoc2026::{load_input, DAYS};
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    for d in DAYS {
        let Ok(input) = load_input(d.day) else { continue };
        let mut g = c.benchmark_group(format!("day{:02}", d.day));
        g.bench_function("part1", |b| b.iter(|| (d.part1)(black_box(&input))));
        g.bench_function("part2", |b| b.iter(|| (d.part2)(black_box(&input))));
        g.finish();
    }
}

criterion_group!(benches, bench);
criterion_main!(benches);
