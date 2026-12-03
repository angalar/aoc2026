use crate::etc::grid::Grid;
use crate::etc::point::Point;
use crate::{Solution, SolutionPair};
use std::fs::read_to_string;

enum Field {
    Empty,
    Tree,
}
use Field::*;

impl Field {
    fn from_char(c: char) -> Field {
        match c {
            '.' => Empty,
            '#' => Tree,
            _ => panic!("Invalid character: {}", c),
        }
    }
}

fn have_square(p1: Point, p2: Point, forest: &Grid<Field>) -> bool {
    let edge = (p2.x - p1.x).abs();
    let p3 = Point::new(p1.x, p1.y + edge);
    let p4 = Point::new(p2.x, p2.y + edge);

    matches!((forest.get(p3), forest.get(p4)), (Some(Tree), Some(Tree)))
}
fn have_square2(p1: Point, p2: Point, forest: &Grid<Field>) -> usize {
    let delta_x = p2.x - p1.x;
    let delta_y = p2.y - p1.y;
    let delta1 = Point::new(-delta_y, delta_x);
    let delta2 = Point::new(delta_y, -delta_x);
    let p3 = p1 + delta1;
    let p4 = p2 + delta1;
    let p5 = p1 + delta2;
    let p6 = p2 + delta2;

    let first = matches!((forest.get(p3), forest.get(p4)), (Some(Tree), Some(Tree))) as usize;
    let second = matches!((forest.get(p5), forest.get(p6)), (Some(Tree), Some(Tree))) as usize;

    first + second
}

fn read_and_parse(path: &str) -> Grid<Field> {
    let input = read_to_string(path).expect("Failed to read input file");
    Grid::<Field>::map_from_str(&input, Field::from_char)
}

fn part1(forest: &Grid<Field>) -> u32 {
    let mut groups: Vec<Vec<isize>> = vec![Vec::new(); forest.height()];
    forest.enumerate().for_each(|(p, f)| {
        if let Tree = f {
            groups[p.y as usize].push(p.x);
        }
    });

    let mut count = 0;
    for (y, group) in groups.iter().enumerate() {
        for (i, &x1) in group.iter().enumerate() {
            for &x2 in group.iter().skip(i + 1) {
                let p1 = Point::new(x1, y as isize);
                let p2 = Point::new(x2, y as isize);
                if have_square(p1, p2, forest) {
                    count += 1;
                }
            }
        }
    }

    count
}
fn part2(forest: &Grid<Field>) -> u32 {
    let trees: Vec<Point> = forest
        .enumerate()
        .filter_map(|(p, f)| if let Tree = f { Some(p) } else { None })
        .collect();
    let mut count = 0;

    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            count += have_square2(trees[i], trees[j], forest) as u32;
        }
    }

    count / 4
}

pub fn solve() -> SolutionPair {
    let forest = read_and_parse("inputs/day03.txt");
    let sol1 = part1(&forest);
    let sol2 = part2(&forest);

    (Solution::from(sol1), Solution::from(sol2))
}
