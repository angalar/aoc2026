use crate::etc::grid::Grid;
use crate::etc::point::Point;
use crate::{Solution, SolutionPair};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::fs::read_to_string;

fn read_and_parse(path: &str) -> Vec<(Grid<usize>, Vec<Point>)> {
    let grids: Vec<_> = read_to_string(path)
        .expect("Failed to read file")
        .split("\n\n")
        .map(|s| Grid::map_from_str(s, |c| c as u8))
        .collect();
    grids
        .into_par_iter()
        .map(|grid| {
            let starts: Vec<Point> = grid.find_all(&b'@').collect();
            let ends: Vec<Point> = grid.find_all(&b'S').collect();
            let mut distances = Grid::from_data(
                grid.width(),
                grid.height(),
                vec![usize::MAX; grid.width() * grid.height()],
            );

            let mut queue = VecDeque::new();

            for end in &ends {
                queue.push_back(*end);
                distances[*end] = 0;
            }

            while let Some(current) = queue.pop_front() {
                let current_value = *distances.get(current).unwrap();
                for neighbor in current.neighbors() {
                    if let Some(neighbor_value) = distances.get_mut(neighbor)
                        && *neighbor_value == usize::MAX
                        && grid[neighbor] != b'#'
                    {
                        *neighbor_value = current_value + 1;
                        queue.push_back(neighbor);
                    }
                }
            }

            (distances, starts)
        })
        .collect()
}

fn heuristic(robots: &[Point], distances: &Grid<usize>) -> usize {
    robots.iter().map(|robot| distances[*robot]).max().unwrap()
}

fn get_next_pos(pos: Point, dir: u8, distances: &Grid<usize>) -> Point {
    let next = match dir {
        0 => pos.up(),
        1 => pos.right(),
        2 => pos.down(),
        3 => pos.left(),
        _ => unreachable!(),
    };
    if distances[next] != usize::MAX {
        next
    } else {
        pos
    }
}

fn compress(robots: &[Point], width: isize) -> u128 {
    let shift = if robots.len() <= 7 { 16 } else { 10 };
    let mut state = robots.len() as u128;
    for (i, robot) in robots.iter().enumerate() {
        let idx = (robot.y * width + robot.x) as u128;
        state |= idx << (4 + i * shift);
    }

    state
}

fn decompress(state: u128, width: isize, out: &mut Vec<Point>) {
    let len = (state & 0xF) as usize;
    let shift = if len <= 7 { 16 } else { 10 };
    let mask = (1u128 << shift) - 1;
    out.clear();

    for i in 0..len {
        let idx = ((state >> (4 + i * shift)) & mask) as isize;
        out.push(Point::new(idx % width, idx / width));
    }
}

fn get_optional(grid: &Grid<usize>, starts: &[Point]) -> usize {
    let mut queue = BinaryHeap::new();
    let mut best: FxHashMap<u128, u16> =
        FxHashMap::with_capacity_and_hasher(1 << 17, Default::default());
    let h = heuristic(starts, grid);
    let starts = compress(starts, grid.width() as isize);
    best.insert(starts, 0);
    queue.push((Reverse(h), 0u16, starts));

    let mut new_robots: Vec<Point> = Vec::with_capacity(12);
    let mut robots: Vec<Point> = Vec::with_capacity(12);

    while let Some((Reverse(cost), steps, state)) = queue.pop() {
        if cost == steps as usize {
            return steps as usize;
        }

        if steps > best[&state] {
            continue;
        }

        decompress(state, grid.width() as isize, &mut robots);

        for dir in 0..4 {
            let mut changed = false;
            new_robots.clear();
            for robot in &robots {
                let new_pos = get_next_pos(*robot, dir, grid);
                if new_pos != *robot {
                    changed = true;
                }
                new_robots.push(new_pos);
            }
            if !changed {
                continue;
            }

            let new_steps = steps + 1;
            let new_state = compress(&new_robots, grid.width() as isize);
            let entry = best.entry(new_state).or_insert(u16::MAX);
            if new_steps < *entry {
                *entry = new_steps;
                let h = heuristic(&new_robots, grid);
                queue.push((Reverse(new_steps as usize + h), new_steps, new_state));
            }
        }
    }

    unreachable!();
}

fn part1(data: &[(Grid<usize>, Vec<Point>)]) -> usize {
    data.iter()
        .map(|(distances, starts)| starts.iter().map(|start| distances[*start]).sum::<usize>())
        .product()
}
fn part2(data: &[(Grid<usize>, Vec<Point>)]) -> usize {
    data.par_iter()
        .map(|(distances, starts)| get_optional(distances, starts))
        .product()
}

pub fn solve() -> SolutionPair {
    let data = read_and_parse("inputs/day10.txt");
    let sol1 = part1(&data);
    let sol2 = part2(&data);

    (Solution::from(sol1), Solution::from(sol2))
}
