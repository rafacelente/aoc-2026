use aoc_2026::file_ops::read_file_to_string;
use std::cmp::Ordering;

fn part1(program: &str) -> i64 {
    let mut total_cost: i64 = 0;
    let mut cell: i64 = 0;
    for c in program.trim().chars() {
        let j: i64 = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unexpected waypoint: {c:?}"),
        };
        total_cost += match j.cmp(&cell) {
            Ordering::Greater => j - cell,
            Ordering::Equal => 6,
            Ordering::Less => 6 - (cell - j),
        };
        cell = j;
    }
    total_cost
}

fn part2(program: &str) -> i64 {
    0
}

fn main() {
    let program = read_file_to_string("data/input-day-2.txt").expect("error reading file.");

    println!("Part 1: {}", part1(&program));
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = "vbgyor";
    const PROGRAM_WITH_TRAILING: &str = "vbgyor\n";
    const PROGRAM_PART_2: &str = "vrvbvg";

    #[test]
    fn test_part1() {
        assert_eq!(part1(PROGRAM), 30);
    }
    #[test]
    fn test_part1_with_trailing() {
        assert_eq!(part1(PROGRAM_WITH_TRAILING), 30);
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(PROGRAM_PART_2), 33);
    }
}
