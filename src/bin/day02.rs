use aoc_2026::file_ops::read_file_to_string;
use std::cmp::Ordering;

fn parse(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected waypoint: {c:?}"),
    }
}

fn parse_to_vec(program: &str) -> Vec<i64> {
    program
        .trim()
        .chars()
        .map(parse)
        .collect()
}


fn part1(program: &str) -> i64 {
    let mut total_cost: i64 = 0;
    let mut cell: i64 = 0;
    for c in program.trim().chars() {
        let j: i64 = parse(c);
        total_cost += match j.cmp(&cell) {
            Ordering::Greater => j - cell,
            Ordering::Equal => 6,
            Ordering::Less => 6 - (cell - j),
        };
        cell = j;
    }
    total_cost
}

fn mult(x: &i64) -> i64 {
    match x <= &0{
        true => 0,
        false => x - 1 
    }
}

fn part2(program: &str) -> i64 {
    let vec = parse_to_vec(program);
    let mut counts: Vec<i64> = vec![0, 0, 0, 0, 0, 0];
    for v in vec {
        counts[usize::try_from(v).unwrap()] += 1;
    }
    let mut core: i64 = 6 * counts.iter().map(mult).sum::<i64>();
    let mut p1: i64 = 0;
    let mut p2: i64 = 0;
    for next in [0, 5, 4, 3, 2, 1] {
        if counts[usize::try_from(next).unwrap()] == 0 {continue;}
        core += p2 - p1;
        p1 = p2;
        p2 += 1;
    }
    core
}

fn main() {
    let program = read_file_to_string("data/input-day-2.txt").expect("error reading file.");

    println!("Part 1: {}", part1(&program));
    println!("Part 2: {}", part2(&program));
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
