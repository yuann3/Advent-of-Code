use anyhow::Result;

pub fn solve(input: &str) -> Result<i32> {
    let lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let target: i32 = lines[0].trim().parse()?;

    let max_house = target / 10;

    let mut presents = vec![0; (max_house + 1) as usize];

    for elf in 1..=max_house {
        let mut house = elf;
        while house <= max_house {
            presents[house as usize] += 10 * elf;
            house += elf;
        }
    }

    for house in 1..max_house {
        if presents[house as usize] >= target {
            return Ok(house);
        }
    }

    Ok(-1)
}
