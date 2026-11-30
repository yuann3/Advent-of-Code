use anyhow::{anyhow, Result};

pub fn solve(input: &str) -> Result<String> {
    let lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return Ok(String::new());
    }

    let col_count = lines[0].len();
    let mut message = String::with_capacity(col_count);

    for pos in 0..col_count {
        let mut freq = [0u32; 26];

        for line in &lines {
            let ch = line.as_bytes()[pos] as char;
            if ch >= 'a' && ch <= 'z' {
                let idx = (ch as u8 - b'a') as usize;
                freq[idx] += 1;
            }
        }

        let min_idx = (0..26)
            .filter(|&i| freq[i] > 0)
            .min_by_key(|&i| freq[i])
            .ok_or(anyhow!("No characters in column"))?;

        let min_char = (b'a' + min_idx as u8) as char;
        message.push(min_char);
    }

    Ok(message)
}
