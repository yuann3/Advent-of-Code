use anyhow::Result;

pub fn solve(input: &str) -> Result<i32> {
    let lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let target: i32 = lines[0].trim().parse()?;

    let max_house = target / 11;

    let mut presents = vec![0; (max_house + 1) as usize];

    for elf in 1..=max_house {
        let mut visits = 0;
        let mut house = elf;
        while visits <= 50 && house <= max_house {
            presents[house as usize] += 11 * elf;
            house += elf;
            visits += 1;
        }
    }

    for house in 1..max_house {
        if presents[house as usize] >= target {
            return Ok(house);
        }
    }

    Ok(-1)
}
