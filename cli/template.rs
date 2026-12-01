fn main() {
    let input = aoc::input({{DAY}});
    aoc::timed("Part 1", || part1(&input));
    aoc::timed("Part 2", || part2(&input));
}

fn part1(input: &str) -> u64 {
    input.lines().count() as u64
}

fn part2(input: &str) -> u64 {
    input.lines().count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
