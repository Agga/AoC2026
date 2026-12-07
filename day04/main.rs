fn main() {
    let input = aoc::input(4);
    aoc::timed("Part 1", || part1(&input));
    aoc::timed("Part 2", || part2(&input));
}

// the instructions repeat, so position i is printed by instruction i % period: a period works
// when every known color within one such class agrees ('?' matches anything)
fn fits(code: &[u8], period: usize) -> bool {
    let mut slots = vec![b'?'; period];
    code.iter().enumerate().all(|(i, &c)| {
        let slot = &mut slots[i % period];
        if c == b'?' {
            true
        } else if *slot == b'?' {
            *slot = c;
            true
        } else {
            *slot == c
        }
    })
}

fn min_instructions(code: &str) -> usize {
    let code = code.as_bytes();
    // the full length always fits, so find only falls through for an empty line
    (1..=code.len())
        .find(|&period| fits(code, period))
        .unwrap_or(code.len())
}

fn part1(input: &str) -> u64 {
    input.lines().map(min_instructions).sum::<usize>() as u64
}

fn part2(input: &str) -> u64 {
    let line = input
        .lines()
        .flat_map(|line| line.trim().chars())
        .collect::<String>();

    part1(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn part1_example() {
        let costs: Vec<usize> = EXAMPLE.lines().map(min_instructions).collect();
        assert_eq!(costs, vec![3, 2, 5, 4, 1, 1]);
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
