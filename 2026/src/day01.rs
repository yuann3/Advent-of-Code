use aoc_lib::prelude::*;

//fn parse(input: &str) -> Vec<&str> {
//    input.lines().collect()
//}

pub fn part1(input: &str) -> Result<impl Display> {
    let answer: u64 = input
        .ints::<u64>()
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, n)| Reverse(n))
        .take(3)
        .map(|(id, _)| id)
        .product();
    Ok(answer)
}

pub fn part2(input: &str) -> Result<impl Display> {
    let answer: u64 = input
        .ints::<u64>()
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, n)| n)
        .take(3)
        .map(|(id, _)| id)
        .product();
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?.to_string(), "186276");
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?.to_string(), "");
        Ok(())
    }
}
