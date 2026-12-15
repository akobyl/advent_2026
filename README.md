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
Day 01  part1 225441216              110.05µs   part2 62025920                80.81µs
Day 02  part1 3840                    31.67µs   part2 6493                   112.99µs
Day 03  part1 355                    240.50µs   part2 1573                     9.75ms
Day 04  part1 7893                   349.32µs   part2 1995                     1.84ms
Day 05  part1 25131                   45.99µs   part2 40235559                 3.20ms
total wall time: 12.94ms
```
