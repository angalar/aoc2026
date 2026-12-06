use crate::{Solution, SolutionPair};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::fs::read_to_string;

static COORDINATES: [(i32, i32); 4] = [(0, 0), (47, 30), (29, 59), (56, 35)];

fn read_and_parse(path: &str) -> HashMap<u32, Vec<u32>> {
    let mut result: HashMap<u32, Vec<u32>> = HashMap::new();
    read_to_string(path)
        .expect("Failed to read file")
        .lines()
        .filter(|line| !line.is_empty())
        .for_each(|line| {
            let (node, neighbors) = line.split_once('-').unwrap();
            let node: u32 = node.parse().unwrap();
            let neighbors: Vec<u32> = neighbors.split(',').map(|s| s.parse().unwrap()).collect();
            result.entry(node).or_default().extend(neighbors.clone());
            neighbors.iter().for_each(|&neighbor| {
                result.entry(neighbor).or_default().push(node);
            })
        });

    result.iter_mut().for_each(|(_, neighbors)| {
        neighbors.sort_unstable();
        neighbors.dedup();
    });

    result
}

fn get_distances(map: &HashMap<u32, Vec<u32>>, start: u32) -> HashMap<u32, u32> {
    let mut distances: HashMap<u32, u32> = HashMap::with_capacity(map.len());
    let mut queue: VecDeque<(u32, u32)> = VecDeque::with_capacity(map.len());

    queue.push_back((start, 0));
    distances.insert(start, 0);

    while let Some((current, distance)) = queue.pop_front() {
        if let Some(neighbors) = map.get(&current) {
            for &neighbor in neighbors {
                if let Entry::Vacant(e) = distances.entry(neighbor) {
                    e.insert(distance + 1);
                    queue.push_back((neighbor, distance + 1));
                }
            }
        }
    }

    distances
}

fn get_relative_coordinates(
    distances1: &HashMap<u32, u32>,
    distances2: &HashMap<u32, u32>,
    target: u32,
) -> (i32, i32) {
    let distance1 = *distances1.get(&target).unwrap() as i32;
    let distance2 = *distances2.get(&target).unwrap() as i32;
    let ry = (distance1 + distance2 - 40) / 2;
    let rx = distance1 - ry;

    (rx, ry)
}

fn transform((x, y): (i32, i32), symmetry: u32) -> (i32, i32) {
    match symmetry {
        0 => (x, y),
        1 => (40 - x, y),
        2 => (x, 40 - y),
        3 => (40 - x, 40 - y),
        4 => (y, x),
        5 => (40 - y, x),
        6 => (y, 40 - x),
        7 => (40 - y, 40 - x),
        _ => panic!("Invalid symmetry value"),
    }
}

fn part1(distances1: &HashMap<u32, u32>, distances2: &HashMap<u32, u32>) -> u32 {
    distances1
        .iter()
        .filter(|&(_, &d)| d == 40)
        .find(|(node, _)| *distances2.get(node).unwrap() == 40)
        .map(|(&node, _)| node)
        .unwrap()
}

fn part2(distances1: &HashMap<u32, u32>, distances2: &HashMap<u32, u32>) -> String {
    let relative_coord: [(i32, i32); 4] = [
        (0, 0),
        get_relative_coordinates(distances1, distances2, 1),
        get_relative_coordinates(distances1, distances2, 2),
        get_relative_coordinates(distances1, distances2, 3),
    ];
    let relative_target: (i32, i32) = get_relative_coordinates(distances1, distances2, 2026);

    'outer: for symmetry in 0..8 {
        let t1 = transform(relative_coord[1], symmetry);
        let dx = COORDINATES[1].0 - t1.0;
        let dy = COORDINATES[1].1 - t1.1;

        for i in 2..4 {
            let mut transformed = transform(relative_coord[i], symmetry);
            transformed.0 += dx;
            transformed.1 += dy;

            if transformed != COORDINATES[i] {
                continue 'outer;
            }
        }
        let transformed_target = transform(relative_target, symmetry);
        return format!(
            "{},{}",
            transformed_target.0 + dx,
            transformed_target.1 + dy
        );
    }

    unreachable!()
}

pub fn solve() -> SolutionPair {
    let map = read_and_parse("inputs/day06.txt");
    let corners: Vec<u32> = map
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .collect();
    let distances1 = get_distances(&map, corners[0]);
    let second_corner = *corners
        .iter()
        .find(|&&corner| *distances1.get(&corner).unwrap() == 40)
        .unwrap();
    let distances2 = get_distances(&map, second_corner);
    let sol1 = part1(&distances1, &distances2);
    let sol2 = part2(&distances1, &distances2);

    (Solution::from(sol1), Solution::from(sol2))
}
