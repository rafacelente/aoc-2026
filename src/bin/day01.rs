use aoc_2026::file_ops::read_file_to_string;
use std::collections::HashMap;

fn part1(input: &str) -> u64 {
    let mut unique_ids: HashMap<u64, u32> = HashMap::new();

    for id in input.lines() {
        *unique_ids.entry(id.parse::<u64>().unwrap()).or_insert(0) += 1;
    }

    let mut unique_ids_vec: Vec<(u64, u32)> = unique_ids.into_iter().collect();
    unique_ids_vec.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    let mult: u64 = unique_ids_vec
        .iter()
        .take(3)
        .map(|(id, _count)| *id)
        .product();
    return mult;
}

fn part2(_input: &str) -> u64 {
    0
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
55";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 57 * 55);
    }
}
