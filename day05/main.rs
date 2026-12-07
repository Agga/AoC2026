fn main() {
    let input = aoc::input(5);
    aoc::timed("Part 1", || part1(&input));
    aoc::timed("Part 2", || part2(&input));
}

#[derive(Debug)]
enum Instruction {
    Digit(u64),
    Div(u64),
    Mul(u64),
    Replacement(String, String),
    Octal,
    Backspace,
}

fn parse_instruction(str: &str) -> Instruction {
    let bytes = str.as_bytes();
    let bytes = &bytes[1..bytes.len() - 1]; // remove []
    let to_digit = |num: u8| (num - b'0') as u64;
    match bytes[0] as char {
        'o' => Instruction::Octal,
        'b' => Instruction::Backspace,
        '*' => Instruction::Mul(to_digit(bytes[1])),
        '/' => Instruction::Div(to_digit(bytes[1])),
        _ => match bytes.len() {
            4 => Instruction::Replacement(
                (bytes[0] as char).to_string(),
                (bytes[3] as char).to_string(),
            ),
            _ => Instruction::Digit(to_digit(bytes[0])),
        },
    }
}

fn apply(num: u64, op: &Instruction) -> u64 {
    match op {
        Instruction::Digit(d) => num * 10 + *d,
        Instruction::Div(d) => num / *d,
        Instruction::Mul(d) => num * *d,
        Instruction::Replacement(from, to) => num.to_string().replace(from, to).parse().unwrap(),
        Instruction::Octal => format!("{num:o}").parse::<u64>().unwrap(),
        Instruction::Backspace => num / 10,
    }
}

fn part1(input: &str) -> u64 {
    let instructions: Vec<Instruction> = input
        .split_ascii_whitespace()
        .map(parse_instruction)
        .collect();

    dbg!(&instructions);

    input.lines().count() as u64
}

fn part2(input: &str) -> u64 {
    input.lines().count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
