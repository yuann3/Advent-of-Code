use anyhow::Result;

pub fn solve(input: &str) -> Result<i32> {
    let input: Vec<char> = input.chars().collect();

    let mut floor: i32 = 0;

    for (_i, c) in input.iter().enumerate() {
        match c {
            '(' => floor += 1,
            ')' => floor -= 1,
            _ => continue,
        }
    }
    Ok(floor)
}
