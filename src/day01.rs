use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Day 1, Part 1: Find the three most frequent IDs and return their product.
pub fn part1(input: &str) -> u64 {
    let mut nums: Vec<u64> = input
        .lines()
        .map(|line| line.trim().parse::<u64>().unwrap())
        .collect();
    nums.sort_unstable();

    let mut heap = nums
        .chunk_by(|a, b| a == b)
        .map(|c| (c.len(), c[0]))
        .collect::<BinaryHeap<_>>();

    (0..3).map(|_| heap.pop().unwrap().1).product()
}

pub fn part2(input: &str) -> u64 {
    let mut counts: HashMap<u64, u64> = HashMap::new();

    input.lines().for_each(|line| {
        let mut v = line.trim().parse::<u64>().unwrap();
        *counts.entry(v).or_insert(0) += 1;
    });

    let mut freq_vec: Vec<(u64, u64)> = counts.into_iter().collect();
    freq_vec.sort_by(|(_, a), (_, b)| a.cmp(b));

    println!("{:?}", freq_vec);

    freq_vec.iter().take(3).map(|(x, _)| x).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186_276);
    }

    #[test]
    fn part1_task() {
        let input = crate::read_input(1);
        let answer = part1(&input);
        println!("Day 1 Part 1: {answer}");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193_050);
    }

    #[test]
    fn part2_task() {
        let input = crate::read_input(1);
        let answer = part2(&input);
        println!("Day 1 Part 2: {answer}");
    }
}
