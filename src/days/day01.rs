use crate::{Solution, SolutionPair};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> Vec<u32> {
    read_to_string(path)
        .expect("Failed to read file")
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn part1(counts: &[(u32, u32)]) -> u32 {
    counts.iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}
fn part2(counts: &[(u32, u32)]) -> u32 {
    counts.iter()
        .filter(|&&(_, count)| count > 0)
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

pub fn solve() -> SolutionPair {
    let ids = read_and_parse("inputs/day01.txt");
    let mut counts: Vec<(u32, u32)> = (0..1000)
        .map(|id| (id, 0)).collect();    
    for id in &ids {
        counts[*id as usize].1 += 1;
    }
    counts.sort_by_key(|&(_, count)| count);
    let sol1 = part1(&counts);
    let sol2 = part2(&counts);

    (Solution::from(sol1), Solution::from(sol2))
}
