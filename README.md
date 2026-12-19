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
Day 01  part1 225441216               98.89µs   part2 62025920                86.89µs
Day 02  part1 3840                    47.23µs   part2 6493                   154.01µs
Day 03  part1 355                    255.16µs   part2 1573                    10.41ms
Day 04  part1 7893                   417.17µs   part2 1995                     2.05ms
Day 05  part1 25131                   73.27µs   part2 40235559                 3.39ms
Day 06  part1 1024                   657.96µs   part2 34,52                  590.41µs
total wall time: 12.09ms
```
