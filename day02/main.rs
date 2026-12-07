use std::cmp::Ordering;
use std::collections::HashMap;

fn main() {
    let input = aoc::input(2);
    aoc::timed("Part 1", || part1(&input));
    aoc::timed("Part 2", || part2(&input));
}

fn map_something(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

fn distance(curr: usize, next: usize) -> usize {
    (next + 6 - curr - 1) % 6 + 1
}

fn part1(input: &str) -> u64 {
    let mut steps = 0;
    let mut position = 0;
    for c in input.trim().chars() {
        let next = map_something(c);
        let d = distance(position, next);
        steps += d;
        position = next;
    }

    steps as u64
}

fn part2(input: &str) -> u64 {
    let mut seen = [false; 6];
    let mut n = 0u64;

    for x in input.trim().chars().map(map_something) {
        seen[x] = true;
        n += 1;
    }

    // L = the lowest color index other than red that is in the program.
    let loss = (1..6).find(|&c| seen[c]).map_or(0, |l| 6 - l as u64);
    6 * n - loss
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
