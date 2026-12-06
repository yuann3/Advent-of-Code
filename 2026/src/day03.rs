use aoc_lib::prelude::*;

pub fn part1(input: &str) -> Result<impl Display> {
    let grid = Grid::chars(input);
    let tree = |p: Point| grid.get(p) == Some(&'#');

    let count: usize = grid
        .points()
        .filter(|&p| tree(p))
        .map(|p| {
            (1..)
                .take_while(|&k| grid.contains(p + Point::new(k, k)))
                .filter(|&k| {
                    tree(p + Point::new(k, 0))
                        && tree(p + Point::new(0, k))
                        && tree(p + Point::new(k, k))
                })
                .count()
        })
        .sum();
    Ok(count)
}

pub fn part2(input: &str) -> Result<impl Display> {
    let grid = Grid::chars(input);
    let trees: FxHashSet<Point> = grid
        .iter()
        .filter(|&(_, &c)| c == '#')
        .map(|(p, _)| p)
        .collect();

    let count = trees
        .iter()
        .cartesian_product(trees.iter())
        .filter(|&(&a, &b)| {
            let v = b - a;
            let r = Point::new(-v.y, v.x);
            v.x > 0 && v.y >= 0 && trees.contains(&(a + r)) && trees.contains(&(b + r))
        })
        .count();
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"#...#
                             .....
                             .....
                             .....
                             #...#
                             "#;

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(EXAMPLE)?.to_string(), "1");
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<()> {
        assert_eq!(part2(EXAMPLE)?.to_string(), "");
        Ok(())
    }
}
