year := "2026"

# scaffold src/days/dayNN.rs (and try to fetch its input)
new day:
    #!/usr/bin/env bash
    set -euo pipefail
    n=$(printf '%02d' {{day}})
    f=src/days/day$n.rs
    [ -e "$f" ] && { echo "$f already exists"; exit 1; }
    sed "s/DAY/{{day}}/" templates/day.rs > "$f"
    echo "created $f"
    just fetch {{day}} || echo "(input not fetched; run 'just fetch {{day}}' once it's unlocked)"

# download input using the session cookie in $AOC_SESSION or ./.session
fetch day:
    #!/usr/bin/env bash
    set -euo pipefail
    n=$(printf '%02d' {{day}})
    s="${AOC_SESSION:-$(cat .session 2>/dev/null || true)}"
    [ -n "$s" ] || { echo "set AOC_SESSION or put your cookie value in ./.session"; exit 1; }
    out=inputs/day$n.txt
    [ -s "$out" ] && { echo "$out exists"; exit 0; }
    curl -fsS -H "Cookie: session=$s" "https://adventofcode.com/{{year}}/day/{{day}}/input" -o "$out.tmp"
    mv "$out.tmp" "$out" && echo "saved $out"

# run one or more days (default: all, in parallel)
run *days:
    cargo run --release -q -- {{days}}

# tests, optionally filtered by day: `just test 3`
test filter="":
    #!/usr/bin/env bash
    set -euo pipefail
    filter="{{filter}}"
    if [[ "$filter" =~ ^[0-9]+$ ]]; then
        filter=$(printf 'day%02d::' "$((10#$filter))")
    fi
    cargo nextest run "$filter"

# criterion benchmarks, optionally filtered to a day: `just bench day03`
bench filter="":
    cargo bench -- {{filter}}

# re-run tests on save for a day
watch day:
    cargo watch -x "test day{{day}}"

flamegraph day:
    cargo flamegraph --profile flamegraph --bin aoc -o flamegraph-{{day}}.svg -- {{day}}
