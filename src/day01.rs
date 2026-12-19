use std::collections::BinaryHeap;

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

pub fn part2(_input: &str) -> u64 {
    todo!("implement day 1 part 2")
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
}
