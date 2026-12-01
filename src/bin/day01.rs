use aoc_2026::file_ops::read_file_to_string;
use std::collections::HashMap;

fn process(input: &str) -> Vec<(u64, u32)> {
    let mut unique_ids: HashMap<u64, u32> = HashMap::new();

    for id in input.lines() {
        *unique_ids.entry(id.parse::<u64>().unwrap()).or_insert(0) += 1;
    }

    let mut unique_ids_vec: Vec<(u64, u32)> = unique_ids.into_iter().collect();
    unique_ids_vec.sort_by_key(|&(_, count)| count);
    unique_ids_vec
}

fn part1(input: &str) -> u64 {
    let unique_ids_vec = process(input);

    unique_ids_vec
        .iter()
        .rev()
        .take(3)
        .map(|(id, _count)| *id)
        .product()
}

fn part2(input: &str) -> u64 {
    let unique_ids_vec = process(input);

    unique_ids_vec
        .iter()
        .take(3)
        .map(|(id, _count)| *id)
        .product()
}

fn main() {
    let input = read_file_to_string("data/input-day-1.txt").expect("failed to read day 1 input");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "\
57
57
57
55
55
55
56
56
1
2
3";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 57 * 55 * 56);
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 1 * 2 * 3);
    }
}
