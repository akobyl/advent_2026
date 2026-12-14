# Advent of Code 2026

<https://adventofcode.com/2026>

Solutions for 2026 Advent of Code in Rust.  See AGENTS.md for AI assistance rules!  Basically they are:

* No full AI answers
* AI can help with syntax questions
* AI can help work through discussing ideas

## How to Use

1. Install [just](https://github.com/casey/just)
1. Log into Advent of Code and grab the `session` value from your cookies.
1. `just new <n>` creates a template for day `n`.
1. `just fetch <n>` fetches the input for `n`, in case you made a day and still need to fetch the input.
1. `just test` will run all tests.  `just test <n>` will test only day `n`.
1. Similarly `just run` or `just run <n>` runs all days and benchmarks the time
1. Add `--bench` to show only per-part and per-day timings, without solutions: `just run --bench` or `just run --bench <n>`.

## Current benchmarks

```
Day 01  part1    82.20µs   part2   100.20µs   total   182.39µs
Day 02  part1    31.90µs   part2   125.70µs   total   157.59µs
Day 03  part1   207.19µs   part2     9.60ms   total     9.81ms
Day 04  part1   346.39µs   part2     1.85ms   total     2.20ms
total wall time: 10.75ms
```
