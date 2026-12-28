//! Command-line runner for a year's solutions. Use it through [`crate::main!`].

use anyhow::{Context, Result, bail};
use std::path::Path;

/// Generates a year's `main`: declares each `dayNN` module and runs
/// `dayNN::part1` and `dayNN::part2` on `input/dayNN.in`.
///
/// A day listed as `dayNN = lisp` is `src/dayNN.lisp` instead of `src/dayNN.rs`;
/// see [`crate::lisp`].
///
/// `cargo run -p aoc-2026 -- 3` runs day 3; without an argument every day runs.
#[macro_export]
macro_rules! main {
    ($($day:ident $(= $lang:ident)?),+ $(,)?) => {
        $($crate::day_module!($day $($lang)?);)+

        fn main() -> $crate::anyhow::Result<()> {
            let wanted = $crate::runner::day_arg(::std::env::args().nth(1))?;
            let mut ran = false;
            $(
                let day: u32 = stringify!($day)["day".len()..].parse()?;
                if wanted.is_none_or(|w| w == day) {
                    $crate::runner::run_day(
                        env!("CARGO_MANIFEST_DIR"),
                        day,
                        |input| $day::part1(input).map(|answer| answer.to_string()),
                        |input| $day::part2(input).map(|answer| answer.to_string()),
                    )?;
                    ran = true;
                }
            )+
            $crate::runner::ensure_ran(wanted, ran)
        }
    };
}

/// Parses the optional day argument, accepting `3`, `03` or `day3`.
pub fn day_arg(arg: Option<String>) -> Result<Option<u32>> {
    let Some(arg) = arg else { return Ok(None) };
    let day = arg
        .trim_start_matches("day")
        .parse()
        .with_context(|| format!("expected a day such as 3 or day3, got {arg:?}"))?;
    Ok(Some(day))
}

/// Reads `input/dayNN.in` under `crate_dir` and prints both parts' answers.
/// The macro passes answers as strings because `-> Result<impl Display>` borrows the input.
pub fn run_day(
    crate_dir: &str,
    day: u32,
    part1: impl Fn(&str) -> Result<String>,
    part2: impl Fn(&str) -> Result<String>,
) -> Result<()> {
    let path = Path::new(crate_dir).join(format!("input/day{day:02}.in"));
    let input = std::fs::read_to_string(&path)
        .with_context(|| format!("could not read {}; run ./new-day {day}", path.display()))?;
    println!("Day {day}");
    print_answer(1, part1(&input)?);
    print_answer(2, part2(&input)?);
    Ok(())
}

/// Prints an answer, starting multi-line ones (such as a rendered screen) on their own line.
fn print_answer(part: u8, answer: String) {
    let sep = if answer.contains('\n') { "\n" } else { " " };
    println!("  Part {part}:{sep}{answer}");
}

/// Fails when a specific day was asked for but this year has no such day.
pub fn ensure_ran(wanted: Option<u32>, ran: bool) -> Result<()> {
    match wanted {
        Some(day) if !ran => bail!("day {day} does not exist yet; run ./new-day {day}"),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_arg_accepts_number_padded_and_prefixed_forms() {
        for arg in ["7", "07", "day7", "day07"] {
            assert_eq!(day_arg(Some(arg.into())).unwrap(), Some(7), "{arg}");
        }
        assert_eq!(day_arg(None).unwrap(), None);
        assert!(day_arg(Some("dayx".into())).is_err());
    }
}
