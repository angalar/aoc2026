use crate::etc::grid::Grid;
use crate::etc::point::Point;
use crate::{Solution, SolutionPair};
use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> Vec<Grid<u8>> {
    read_to_string(path)
        .expect("Failed to read file")
        .split("\n\n")
        .map(|s| Grid::map_from_str(s, |c| c as u8))
        .collect()
}

fn find_min_instructions(grid: &Grid<u8>, start: Point) -> usize {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back((start, 0));

    while let Some((pos, steps)) = queue.pop_front() {
        if grid[pos] == b'S' {
            return steps;
        }

        for neighbor in pos.neighbors() {
            if grid[neighbor] != b'#' && visited.insert(neighbor) {
                queue.push_back((neighbor, steps + 1));
            }
        }
    }

    0
}

fn grid_min_instructions(grid: &Grid<u8>) -> usize {
    let starts: Vec<_> = grid
        .enumerate()
        .filter(|&(_, &c)| c == b'@')
        .map(|(p, _)| p)
        .collect();
    starts
        .into_iter()
        .map(|start| find_min_instructions(grid, start))
        .sum()
}

fn part1(grids: &[Grid<u8>]) -> usize {
    grids.iter().map(grid_min_instructions).product()
}
fn part2(_data: &str) -> u64 {
    0
}

pub fn solve() -> SolutionPair {
    let grids = read_and_parse("inputs/day10.txt");
    let sol1 = part1(&grids);
    let sol2 = part2("");

    (Solution::from(sol1), Solution::from(sol2))
}
