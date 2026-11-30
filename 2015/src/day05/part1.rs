use anyhow::Result;

pub fn is_nice(s: &str) -> bool {
    has_three_vowels(s) && has_double_letter(s) && !has_forbidden_substrings(s)
}

fn has_three_vowels(s: &str) -> bool {
    s.chars()
        .filter(|&c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
        .take(3)
        .count()
        == 3
}

fn has_double_letter(s: &str) -> bool {
    s.chars().zip(s.chars().skip(1)).any(|(a, b)| a == b)
}

fn has_forbidden_substrings(s: &str) -> bool {
    ["ab", "cd", "pq", "xy"].iter().any(|&sub| s.contains(sub))
}

fn count_nice_strings(strings: &[String]) -> usize {
    strings.iter().filter(|s| is_nice(s)).count()
}

pub fn solve(input: &str) -> Result<usize> {
    let lines: Vec<String> = input.lines().map(String::from).collect();
    Ok(count_nice_strings(&lines))
}
