
use anyhow::Result;

pub fn solve(input: &str) -> Result<i32> {
    let containers: Vec<i32> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.parse())
        .collect::<Result<_, _>>()?;
    let target = 150;
    let n = containers.len();

    let mut min_containers = n + 1;
    let mut valid_combinations = Vec::new();

    for mask in 1..(1 << n) {
        let mut sum = 0;
        let mut container_count = 0;

        for i in 0..n {
            if mask & (1 << i) != 0 {
                sum += containers[i];
                container_count += 1;

                if sum > target {
                    break;
                }
                if container_count > min_containers {
                    break;
                }
            }
        }

        if sum == target {
            if container_count < min_containers {
                min_containers = container_count;
                valid_combinations.clear();
                valid_combinations.push(mask);
            } else if container_count ==  min_containers {
                valid_combinations.push(mask);
            }
        }
    }

    Ok(valid_combinations.len() as i32)
}
