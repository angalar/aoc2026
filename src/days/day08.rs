use crate::{Solution, SolutionPair};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> (Vec<u8>, usize, usize) {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut lines = input.lines();
    let seed = lines
        .next()
        .unwrap()
        .strip_prefix("Seed: ")
        .unwrap()
        .bytes()
        .collect();
    let start = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();

    (seed, start, length)
}

fn find_iteration(length: usize, pos: usize) -> usize {
    if pos <= length {
        0
    } else {
        let x = pos - length;
        let root = (8 * x - 7).isqrt();
        (root - 1) / 2 + 1
    }
}

fn get_parent(length: usize, pos: usize) -> usize {
    let n = find_iteration(length, pos);
    n * (n + 3) / 2 + length - pos
}

fn get_password(seed: &[u8], start: usize, length: usize) -> String {
    let mut password = vec![0u8; length];
    for (i, c) in password.iter_mut().enumerate() {
        let mut pos = start + i;
        while pos > seed.len() {
            pos = get_parent(seed.len(), pos);
        }
        *c = seed[pos - 1];
    }

    String::from_utf8(password).unwrap()
}

fn part1(seed: &[u8], start: usize, length: usize) -> String {
    get_password(seed, start, length)
}
fn part2(seed: &[u8], start: usize, length: usize) -> String {
    get_password(seed, start + 100_000_000_000_000, length)
}

pub fn solve() -> SolutionPair {
    let (seed, start, length) = read_and_parse("inputs/day08.txt");
    let sol1 = part1(&seed, start, length);
    let sol2 = part2(&seed, start, length);

    (Solution::from(sol1), Solution::from(sol2))
}
