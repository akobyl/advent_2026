//! `cargo run --release -- [DAY ...]`  (no args = every day)
use aoc2026::{load_input, Day, DAYS};
use rayon::prelude::*;
use std::time::{Duration, Instant};

fn timed(f: fn(&str) -> String, input: &str) -> (String, Duration) {
    let t = Instant::now();
    let r = f(input);
    (r, t.elapsed())
}

fn run(d: &Day) -> String {
    let input = match load_input(d.day) {
        Ok(i) => i,
        Err(e) => return format!("Day {:02}: skipped ({e})", d.day),
    };
    let (a, ta) = timed(d.part1, &input);
    let (b, tb) = timed(d.part2, &input);
    format!(
        "Day {:02}  part1 {a:<20} {ta:>10.2?}   part2 {b:<20} {tb:>10.2?}",
        d.day
    )
}

fn main() {
    let wanted: Vec<u8> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let days: Vec<&Day> = DAYS
        .iter()
        .filter(|d| wanted.is_empty() || wanted.contains(&d.day))
        .collect();

    let start = Instant::now();
    if days.len() > 1 {
        // `collect` on an indexed parallel iterator keeps day order.
        let lines: Vec<String> = days.par_iter().map(|d| run(d)).collect();
        lines.iter().for_each(|l| println!("{l}"));
        println!("total wall time: {:.2?}", start.elapsed());
    } else {
        days.iter().for_each(|d| println!("{}", run(d)));
    }
}
