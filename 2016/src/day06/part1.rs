use anyhow::Result;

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
            if ch > 'a' && ch <= 'z' {
                let idx = (ch as u8 - b'a') as usize;
                freq[idx] += 1;
            }
        }

        let max_idx = (0..26).max_by_key(|&i| freq[i]).unwrap_or(0);
        let max_char = (b'a' + max_idx as u8) as char;
        message.push(max_char);
    }

    Ok(message)
}
