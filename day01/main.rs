use std::collections::HashMap;

fn main() {
    let input = aoc::input(1);
    aoc::timed("Part 1", || part1(&input));
    aoc::timed("Part 2", || part2(&input));
}

fn part1(input: &str) -> u64 {
    let mut stats = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .fold(HashMap::<u64, u64>::new(), |mut map, id| {
            *map.entry(id).or_default() += 1;
            map
        })
        .into_iter()
        .collect::<Vec<(u64, u64)>>();

    stats.sort_by(|(_, k1), (_, k2)| k2.cmp(k1));
    stats.iter().take(3).fold(1, |a, b| a * b.0)
}

fn part2(input: &str) -> u64 {
    let mut stats = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .fold(HashMap::<u64, u64>::new(), |mut map, id| {
            *map.entry(id).or_default() += 1;
            map
        })
        .into_iter()
        .collect::<Vec<(u64, u64)>>();

    stats.sort_by_key(|(_, k1)| *k1);
    stats.iter().take(3).fold(1, |a, b| a * b.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("input0.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
