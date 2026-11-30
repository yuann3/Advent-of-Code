use anyhow::Result;

pub fn solve(input: &str) -> Result<usize> {
    let input: Vec<char> = input.chars().collect();

    let mut floor: i32 = 0;

    for (i, c) in input.iter().enumerate() {
        match c {
            '(' => floor += 1,
            ')' => floor -= 1,
            _ => continue,
        }

        if floor == -1 {
            return Ok(i + 1);
        }
    }
    Ok(0)
}
