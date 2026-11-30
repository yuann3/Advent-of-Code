use anyhow::Result;

pub fn solve(input: &str) -> Result<String> {
    let lines = input.lines().filter(|l| !l.trim().is_empty());
    let mut x: i32 = 1;
    let mut y: i32 = 1;
    let mut code = String::new();

    for line in lines {
        for instruction in line.chars() {
            match instruction {
                'U' => y = (y - 1).max(0),
                'D' => y = (y + 1).min(2),
                'L' => x = (x - 1).max(0),
                'R' => x = (x + 1).min(2),
                _ => (),
            }
        }

        let digit = 1 + x + y * 3;
        code.push_str(&digit.to_string());
    }

    Ok(code)
}
