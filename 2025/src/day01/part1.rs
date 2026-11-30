use anyhow::Result;

pub fn solve(input: &str) -> Result<usize> {
    let lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();

    // start at 50, apply rotation, check if resulting position is 0
    let count = lines
        .iter()
        .scan(50i32, |pos, line| {
            let (dir, amount_str) = line.split_at(1);
            let amount = amount_str.parse::<i32>().ok()?;

            *pos = match dir {
                "L" => (*pos - amount).rem_euclid(100),
                "R" => (*pos + amount) % 100,
                _ => *pos,
            };

            Some(*pos)
        })
        .filter(|&pos| pos == 0)
        .count();

    Ok(count)
}
