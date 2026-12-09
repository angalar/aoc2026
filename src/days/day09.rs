use crate::{Solution, SolutionPair};
use std::fs::read_to_string;
use std::sync::TryLockError::Poisoned;
use crate::etc::grid::Grid;
use crate::etc::point::Point;
use std::collections::VecDeque;

static DIR: [u8; 4] = [0b1000, 0b0100, 0b0010, 0b0001];
static OPP: [u8; 4] = [0b0100, 0b1000, 0b0001, 0b0010];

fn from_char(c: char) -> u8 {
    match c {
        '#' => 0b0000,
        '.' => 0b1111, 
        '|' => 0b1100,
        '-' => 0b0011,
        'F' => 0b0101,
        '7' => 0b0110,
        'L' => 0b1001,
        'J' => 0b1010,
        _ => panic!("Invalid character: {}", c),
    }
}
fn get_coeff(tile: u8) -> u64 {
    match tile {
        0b1100 => 2,
        0b0011 => 3,
        0b0101 => 5,
        0b0110 => 7,
        0b1001 => 11,
        0b1010 => 13,
        _ => 0,
    }
}
fn get_time(tile: u8, pos: Point) -> u64 {
    let coeff = get_coeff(tile);
    coeff * (pos.y as u64 + 1000 * (pos.x as u64 - 1))
}

fn read_and_parse(path: &str) -> Grid<u8> {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut table: Vec<Vec<u8>> = input
        .lines()
        .map(|line| line.chars().map(from_char).collect())
        .collect();
    let width = table[0].len();
    let height = table.len();
    table.insert(0, vec![0; width]);
    table.push(vec![0; width]);
    table.iter_mut().for_each(|row| {
        row.insert(0, 0);
        row.push(0);
    });
    Grid::from_data(width + 2, height + 2, table.into_iter().flatten().collect())
}

fn part1(board: &mut Grid<u8>) -> u64 {
    let mut queue: VecDeque<Point> = board
        .enumerate()
        .filter(|&(_, &tile)| tile == 0 || tile.count_ones() == 2)
        .map(|(pos, _)| pos)
        .collect();

    while let Some(pos) = queue.pop_front() {
        let tile = board[pos];
    
        for (i, &neighbor) in pos.neighbors().iter().enumerate() {
            if let Some(neighbor_tile) = board.get_mut(neighbor) &&
                (*neighbor_tile & 0b1111).count_ones() > 2 {
                let tile_val = tile & DIR[i];
                let neigh_down = *neighbor_tile & OPP[i];
                let neigh_up = (*neighbor_tile >> 4) & OPP[i];
                if tile_val == 0 && neigh_down != 0 {
                    *neighbor_tile &= !OPP[i];
                    if (*neighbor_tile & 0b1111).count_ones() == 2 {
                        queue.push_back(neighbor);
                        *neighbor_tile &= 0b1111;
                    }
                } else if tile_val != 0 &&neigh_up == 0 {
                    *neighbor_tile |= OPP[i] << 4;
                    if (*neighbor_tile >> 4).count_ones() == 2 {
                        queue.push_back(neighbor);
                        *neighbor_tile >>= 4;
                    }
                }
            }
        }
    }

    board
        .enumerate()
        .filter(|(pos, _)| pos.x > 0 && pos.y > 0)
        .map(|(pos, &tile)| get_time(tile, pos))
        .sum()
}
fn part2(_data: &str) -> u64 {
    0
}

pub fn solve() -> SolutionPair {
    let mut board = read_and_parse("inputs/day09.txt");
    let sol1 = part1(&mut board);
    let sol2 = part2("");

    (Solution::from(sol1), Solution::from(sol2))
}
