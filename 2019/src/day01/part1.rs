use anyhow::Result;

pub fn solve(input: &str) -> Result<i32> {
    let input = input.lines().filter(|l| !l.trim().is_empty());
    let mut result: i32 = 0;
    for line in input {
        if let Ok(mass) = line.parse::<i32>() {
            let fuel = mass / 3 - 2;
            result += fuel;
        }
    }
    Ok(result)
}
