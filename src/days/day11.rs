use crate::{Solution, SolutionPair};
use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Add(i64),
    Sub(i64),
    Addb(i64, i64),
    Subb(i64, i64),
    Addl(i64, i64),
    Subl(i64, i64),
}
use Instruction::*;

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<&str> = s.split_whitespace().collect();
        if tokens.len() == 5 {
            if tokens[3] == "+" {
                Ok(Add(tokens[4].parse().map_err(|_| ())?))
            } else {
                Ok(Sub(tokens[2].parse().map_err(|_| ())?))
            }
        } else {
            match (tokens[3], tokens[7]) {
                ("+", "<") => Ok(Addl(
                        tokens[4].parse().map_err(|_| ())?,
                        tokens[8].parse().map_err(|_| ())?,
                    )),
                ("-", "<") => Ok(Subl(
                        tokens[2].parse().map_err(|_| ())?,
                        tokens[8].parse().map_err(|_| ())?,
                    )),
                ("+", ">") => Ok(Addb(
                        tokens[4].parse().map_err(|_| ())?,
                        tokens[8].parse().map_err(|_| ())?,
                    )),
                ("-", ">") => Ok(Subb(
                        tokens[2].parse().map_err(|_| ())?,
                        tokens[8].parse().map_err(|_| ())?,
                    )),
                _ => Err(()),
            }
        }
    }
}

impl Instruction {
    fn apply(&self, acc: &mut i64) {
        match self {
            Add(x) => *acc += x,
            Sub(x) => *acc = x - *acc,
            Addb(x, y) => if *acc > *y { *acc += x },
            Subb(x, y) => if *acc > *y { *acc = x - *acc },
            Addl(x, y) => if *acc < *y { *acc += x },
            Subl(x, y) => if *acc < *y { *acc = x - *acc },
        }
    }
}

fn read_and_parse(path: &str) -> Vec<Instruction> {
    read_to_string(path)
        .expect("Failed to read file")
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn part1(instructions: &[Instruction]) -> i64 {
    let mut acc = 2026;
    for instr in instructions {
        instr.apply(&mut acc);
    }

    acc
}
fn part2(_data: &str) -> u64 {
    0
}

pub fn solve() -> SolutionPair {
    let instructions = read_and_parse("inputs/day11.txt");
    let sol1 = part1(&instructions);
    let sol2 = part2("");

    (Solution::from(sol1), Solution::from(sol2))
}
