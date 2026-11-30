# Advent of Code

Rust solutions, one crate per year (`aoc-2015` ... `aoc-2026`), sharing helpers from `aoc-lib`. 2023 is in Go.

## Daily workflow

```sh
./new-day 1             # this year's day 1; ./new-day 1 2027 for another year
cargo test -p aoc-2026 day01
cargo run -p aoc-2026 --release -- 1
```

`./new-day` downloads `input/day01.in` and `puzzles/day01.md` with [aoc-cli](https://github.com/scarvalhojr/aoc-cli) (`cargo install aoc-cli`, session cookie in `~/.adventofcode.session`), then writes a starter `2026/src/day01.rs` with the puzzle's first code block already in `EXAMPLE`, and adds `day01` to `2026/src/main.rs`. It creates the `2026` crate on first use. Rerun it after the puzzle unlocks if the download failed; it never overwrites a file.

In the starter file, `part1` and `part2` return `Result<impl Display>`, so any number or string works as an answer. Put the example's expected answers in the tests. `cargo run -p aoc-2026` with no day runs every day.

## aoc-lib

`use aoc_lib::prelude::*;` brings in everything below, plus `anyhow` (`Result`, `Context`, `bail!`, `ensure!`), `Itertools`, `FxHashMap`/`FxHashSet` and the common `std` collections.

```rust
let nums: Vec<i64> = line.ints();            // every integer in a line: "x=-3..5" gives [-3, 5]
for block in input.blocks() {}               // paragraphs split on blank lines

let grid = Grid::chars(input);               // Grid<char>; Grid::parse(input, f) to convert cells
let start = grid.find(&'S').context("no S")?;
for n in grid.neighbors4(start) {            // only points inside the grid
    if grid[n] != '#' {}
}
let p = start + Dir::Up.turn_right();        // Point { x, y } with y growing downward
println!("{grid}");                          // print the grid for debugging

bfs(start, |&p| grid.neighbors4(p).filter(|&n| grid[n] != '#').collect::<Vec<_>>(), |&p| grid[p] == 'E');
```

- `grid`: `Point`, `Dir`, `Grid<T>`
- `parse`: `ints`, `blocks` on any `&str`
- `pathfinding`: `bfs`, `bfs_all_reachable`, `dijkstra`, `astar`, `dfs_visit_all`
- `math`: `gcd`, `lcm`, `mod_pow`, `mod_inv`, primes, `binomial`
- `runner`: the `aoc_lib::main!` macro behind each year's `main.rs`

## Older years

Every year uses the same layout, so `./new-day 12 2016` continues an old year. Days written before 2026 are folders (`dayNN/part1.rs`, `dayNN/part2.rs`, each with `solve(input: &str)`) instead of single files; the runner treats both the same.
