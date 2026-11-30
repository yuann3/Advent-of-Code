use anyhow::Result;

pub fn solve(input: &str) -> Result<usize> {
    let input = input.lines().filter(|l| !l.trim().is_empty());

    let mut original_length = 0;
    let mut encoded_length = 0;

    for line in input {
        original_length += line.len();
        encoded_length += encode_string(&line).len();
    }

    Ok(encoded_length - original_length)
}

fn encode_string(s: &str) -> String {
    let mut encoded = String::from("\"");
    
    for c in s.chars() {
        match c {
            '"' => encoded.push_str("\\\""),
            '\\' => encoded.push_str("\\\\"),
            _ => encoded.push(c),
        }
    }
    
    encoded.push('"');
    encoded
}
