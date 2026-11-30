# Advent of Code

Rust solutions, one crate per year (`aoc-2015` ... `aoc-2026`), sharing helpers from `aoc-lib`. 2023 is in Go.

## Daily workflow

```sh
./new-day 1             # this year's day 1; ./new-day 1 2027 for another year
cargo test -p aoc-2026 day01
cargo run -p aoc-2026 --release -- 1
```

`./new-day` creates `2026/src/day01.rs`, adds `day01` to `2026/src/main.rs`, and downloads `input/day01.in` and `puzzles/day01.md` with [aoc-cli](https://github.com/scarvalhojr/aoc-cli) (`cargo install aoc-cli`, session cookie in `~/.adventofcode.session`). Rerun it after the puzzle unlocks if the download failed.

Each day exposes `part1(input: &str)` and `part2(input: &str)`. Paste the puzzle's example into `EXAMPLE` and its answers into the tests. `cargo run -p aoc-2026` with no day runs every day.

## aoc-lib

- `grid`: `Grid<T>`, `Grid::parse_chars(input)`, 4/8-neighbour iteration, `Direction`
- `pathfinding`: `bfs`, `dijkstra`, `astar`, `dfs_visit_all`
- `math`: `gcd`, `lcm`, `mod_pow`, `mod_inv`, primes, `binomial`
- `parsing`: `extract_ints`, `split_groups`, `scan_pattern`
- `runner`: the `aoc_lib::main!` macro behind each year's `main.rs`

## Older years

2015 to 2025 predate this layout: each day is `dayN/{part1,part2}.rs` with a `solve()` that reads its input from a path relative to the year folder, so run them from there, for example `cd 2025 && cargo run --release -- day4`.
