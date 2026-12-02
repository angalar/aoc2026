use crate::{Solution, SolutionPair};
use std::fs::read_to_string;

fn color_to_i8(color: u8) -> i8 {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Invalid color"),
    }
}

fn distance(a: i8, b: i8) -> u32 {
    let diff = (b - a).rem_euclid(6) as u32;
    if diff == 0 { 6 } else { diff }
}

fn find_last_color(path: &[i8]) -> usize {
    let mut last_color = 6;
    for &color in path.iter() {
        if color != 0 && color < last_color {
            last_color = color;
        }
        if color == 1 {
            break;
        }
    }
    last_color as usize
}

fn read_and_parse(path: &str) -> Vec<i8> {
    read_to_string(path)
        .expect("Failed to read file")
        .trim()
        .bytes()
        .map(color_to_i8)
        .collect()
}

fn part1(path: &[i8]) -> u32 {
    let path_dist: u32 = path.windows(2)
        .map(|w| distance(w[0], w[1]))
        .sum();
    distance(0, path[0]) + path_dist
}
fn part2(path: &[i8]) -> usize {
    6 * (path.len() - 1) + find_last_color(path)
}

pub fn solve() -> SolutionPair {
    let path = read_and_parse("inputs/day02.txt");
    let sol1 = part1(&path);
    let sol2 = part2(&path);

    (Solution::from(sol1), Solution::from(sol2))
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUTS: [&str; 5] = [
        "rybryb",
        "vrvbvg",
        "groovyyoyo",
        "roygbvroygbvroygbv",
        "rrrrrr"
    ];
    static EXPECTED: [usize; 5] = [32, 33, 55, 103, 36];

    #[test]
    fn test_part2() {
        INPUTS.iter()
            .zip(EXPECTED.iter())
            .for_each(|(input, &expected)| {
                let path: Vec<i8> = input.bytes().map(color_to_i8).collect();
                let result = part2(&path);
                assert_eq!(result, expected, "Failed for input: {}", input);
            });
    }

}
