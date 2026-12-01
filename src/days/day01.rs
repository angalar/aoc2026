use crate::{Solution, SolutionPair};
use std::fs::read_to_string;
use std::cmp::Reverse;

fn read_and_parse(path: &str) -> Vec<u32> {
    let mut ids: Vec<u32> = vec![0; 1000];
    read_to_string(path)
        .expect("Failed to read file")
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .for_each(|id| ids[id] += 1);
    ids
}

fn part1(counts: &[(u32, u32)]) -> u32 {
    let mut counts = counts.to_vec();
    let (top_three, _, _) = counts.select_nth_unstable_by_key(3, |pair| Reverse(pair.1));
    top_three.iter().map(|&(id, _)| id).product()
}
fn part2(mut counts: Vec<(u32, u32)>) -> u32 {
    let (bottom_three, _, _) = counts.select_nth_unstable_by_key(3, |pair| pair.1);
    bottom_three.iter().map(|&(id, _)| id).product()
}

pub fn solve() -> SolutionPair {
    let ids = read_and_parse("inputs/day01.txt");
    let counts: Vec<(u32, u32)> = ids
        .into_iter()
        .enumerate()
        .filter(|&(_, count)| count > 0)
        .map(|(id, count)| (id as u32, count))
        .collect();
    let sol1 = part1(&counts);
    let sol2 = part2(counts);

    (Solution::from(sol1), Solution::from(sol2))
}
