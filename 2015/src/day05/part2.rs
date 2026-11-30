use anyhow::Result;

pub fn is_nice(s: &str) -> bool {
    has_pair_appearing_twice(s) && has_repeating_letter_with_one_between(s)
}

fn has_pair_appearing_twice(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    for i in 0..chars.len() - 1 {
        let pair = format!("{}{}", chars[i], chars[i + 1]);
        if s[i + 2..].contains(&pair) {
            return true;
        }
    }
    false
}

fn has_repeating_letter_with_one_between(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    for i in 0..chars.len() - 2 {
        if chars[i] == chars[i + 2] {
            return true;
        }
    }
    false
}

fn count_nice_strings(strings: &[String]) -> usize {
    strings.iter().filter(|s| is_nice(s)).count()
}

pub fn solve(input: &str) -> Result<usize> {
    let lines: Vec<String> = input.lines().map(String::from).collect();
    Ok(count_nice_strings(&lines))
}
