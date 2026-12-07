use aoc::{Grid, Vec2};

fn main() {
    let input = aoc::input(3);
    aoc::timed("Part 1", || part1(&input));
    aoc::timed("Part 2", || part2(&input));
}

#[derive(Eq, PartialEq)]
enum Node {
    Tree,
    Ground,
}

fn map_node(c: char) -> Node {
    match c {
        '#' => Node::Tree,
        '.' => Node::Ground,
        _ => unreachable!(),
    }
}

fn is_artificial(grid: &Grid<Node>, pos: &Vec2, dist: i32) -> bool {
    let points: [Vec2; 3] = [
        Vec2 {
            x: pos.x + dist,
            y: pos.y,
        },
        Vec2 {
            x: pos.x,
            y: pos.y + dist,
        },
        Vec2 {
            x: pos.x + dist,
            y: pos.y + dist,
        },
    ];

    points
        .iter()
        .all(|p| grid.value_for(&p) == Some(&Node::Tree))
}

// we can assume safely that there is a tree at both p0 and p1 and that they are both inside of the grid
fn is_artificially_rotated(grid: &Grid<Node>, p0: &Vec2, p1: &Vec2) -> bool {
    let delta = *p1 - *p0;
    let p3 = Vec2 {
        x: p0.x - delta.y,
        y: p0.y + delta.x,
    };
    let p4 = p3 + delta;
    let points: [Vec2; 2] = [p3, p4];

    points
        .iter()
        .all(|p| grid.value_for(&p) == Some(&Node::Tree))
}

fn part1(input: &str) -> u64 {
    let grid = Grid::from_file(input.trim(), map_node);
    let w = grid.width as i32;
    grid.iter()
        .filter(|(_, node)| node == &Node::Tree)
        .map(|(pos, _)| {
            let remaining = w - pos.x;
            (1..=remaining)
                .filter(|distance| is_artificial(&grid, pos, *distance))
                .count() as u64
        })
        .sum()
}

fn part2(input: &str) -> u64 {
    let grid = Grid::from_file(input.trim(), map_node);

    let trees = grid
        .iter()
        .filter(|(_, node)| node == &Node::Tree)
        .map(|(pos, _)| *pos)
        .collect::<Vec<Vec2>>();

    // ordered pairs, but only the one side of each square whose direction lies in this
    // quadrant, so every square is counted exactly once (and p0 == p1 drops out)
    trees
        .iter()
        .flat_map(|p0| trees.iter().map(move |p1| (p0, p1)))
        .filter(|(p0, p1)| {
            let delta = **p1 - **p0;
            delta.x > 0 && delta.y >= 0
        })
        .filter(|(p0, p1)| is_artificially_rotated(&grid, p0, p1))
        .count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(
                "\
#...#
.....
.....
.....
#...#"
            ),
            1
        );

        assert_eq!(
            part1(
                "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );

        assert_eq!(
            part1(
                "\
#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );

        assert_eq!(
            part2(
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );

        // every s×s bounding box holds s squares: 16·1 + 9·2 + 4·3 + 1·4
        assert_eq!(
            part2(
                "\
#####
#####
#####
#####
#####"
            ),
            50
        );
    }
}
