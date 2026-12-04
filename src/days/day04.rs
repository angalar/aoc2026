use crate::{Solution, SolutionPair};
use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unidentified,
}
use Color::*;

impl Color {
    fn from_char(c: char) -> Color {
        match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            '?' => Unidentified,
            _ => panic!("Invalid color character: {}", c),
        }
    }
}

struct Code {
    colors: Vec<Color>,
}

impl FromStr for Code {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let colors = s.chars().map(Color::from_char).collect();
        Ok(Code { colors })
    }
}

impl Code {
    fn get_price(&self) -> usize {
        let length = self.colors.len();

        'outer: for period in 1..length {
            for offset in 0..period {
                let mut expected_color: Option<&Color> = None;
                let mut i = offset;
                while i < length {
                    let current_color = &self.colors[i];
                    if current_color != &Unidentified {
                        match expected_color {
                            Some(expected) => {
                                if current_color != expected {
                                    continue 'outer;
                                }
                            }
                            None => {
                                expected_color = Some(current_color);
                            }
                        }
                    }
                    i += period;
                }
            }
            return period;
        }

        length
    }
    fn extend(&mut self, other: &Code) {
        self.colors.extend(other.colors.iter().cloned());
    }
}

fn read_and_parse(path: &str) -> Vec<Code> {
    read_to_string(path)
        .expect("Failed to read file")
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn part1(codes: &[Code]) -> usize {
    codes.iter().map(|code| code.get_price()).sum()
}
fn part2(codes: &[Code]) -> usize {
    let mut combined = Code { colors: Vec::new() };
    for code in codes {
        combined.extend(code);
    }

    combined.get_price()
}

pub fn solve() -> SolutionPair {
    let codes = read_and_parse("inputs/day04.txt");
    let sol1 = part1(&codes);
    let sol2 = part2(&codes);

    (Solution::from(sol1), Solution::from(sol2))
}
