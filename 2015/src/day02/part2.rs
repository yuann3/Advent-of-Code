use super::part1::{parse_line, Prism};
use anyhow::{anyhow, Result};

fn ribbon_length(prism: &Prism) -> i32 {
    let mut dimensions = [prism.length, prism.width, prism.height];
    dimensions.sort_unstable();

    let perimeter = 2 * (dimensions[0] + dimensions[1]);
    let volume = prism.length * prism.width * prism.height;

    perimeter + volume
}

pub fn solve(input: &str) -> Result<i32> {
    let input: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();

    input
        .iter()
        .enumerate()
        .try_fold(0, |acc, (line_number, line)| {
            parse_line(line)
                .map(|prism| acc + ribbon_length(&prism))
                .ok_or_else(|| {
                    anyhow!(format!("Error in line {}: {}", line_number + 1, line))
                })
        })
}
