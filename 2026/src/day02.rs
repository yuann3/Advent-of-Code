use aoc_lib::prelude::*;

pub fn part1(input: &str) -> Result<impl Display> {
    let mut pos = 0;
    let mut total = 0;
    for c in input.trim().chars() {
        let target = "roygbv".find(c).context("what")?; 
        total += (target + 5 - pos) % 6 + 1;
        pos = target;
    }
    Ok(total)
}

pub fn part2(input: &str) -> Result<impl Display> {
    let program = input.trim();
    let mut left = [0; 6];

    for c in program.chars() {
        left["roygbv".find(c).context("what")?] += 1;
    }

    let mut pos = 0;
    let mut total = 0;
    for _ in 0..program.len() {
        let target = (0..6)
            .map(|back| (pos + 6 - back) % 6)
            .find(|&t| left[t] > 0)
            .context("done")?;
        left[target] -= 1;
        total += (target + 5 - pos) % 6 + 1;
        pos = target;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"roygbv"#;
    const P2EXAMPLE: &str = r#"vrvbvg"#;

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?.to_string(), "11");
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(P2EXAMPLE)?.to_string(), "33");
        Ok(())
    }
}
