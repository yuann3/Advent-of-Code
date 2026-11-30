# Advent of Code

Rust solutions, one crate per year (`aoc-2015` ... `aoc-2026`), sharing helpers from `aoc-lib`. 2023 is in Go.

## Daily workflow

```sh
./new-day 1             # this year's day 1; ./new-day 1 2027 for another year
cargo test -p aoc-2026 day01
cargo run -p aoc-2026 --release -- 1
```

`./new-day` creates `2026/src/day01.rs` (and the `2026` crate on first use), adds `day01` to `2026/src/main.rs`, and downloads `input/day01.in` and `puzzles/day01.md` with [aoc-cli](https://github.com/scarvalhojr/aoc-cli) (`cargo install aoc-cli`, session cookie in `~/.adventofcode.session`). Rerun it after the puzzle unlocks if the download failed.

Each day exposes `part1(input: &str)` and `part2(input: &str)`. Paste the puzzle's example into `EXAMPLE` and its answers into the tests. `cargo run -p aoc-2026` with no day runs every day.

## aoc-lib

- `grid`: `Grid<T>`, `Grid::parse_chars(input)`, 4/8-neighbour iteration, `Direction`
- `pathfinding`: `bfs`, `dijkstra`, `astar`, `dfs_visit_all`
- `math`: `gcd`, `lcm`, `mod_pow`, `mod_inv`, primes, `binomial`
- `parsing`: `extract_ints`, `split_groups`, `scan_pattern`
- `runner`: the `aoc_lib::main!` macro behind each year's `main.rs`

## Older years

Every year uses the same layout, so `./new-day 12 2016` continues an old year. Days written before 2026 are folders (`dayNN/part1.rs`, `dayNN/part2.rs`, each with `solve(input: &str)`) instead of single files; the runner treats both the same.
