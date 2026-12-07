use crate::etc::point::Pointf;
use crate::{Solution, SolutionPair};
use std::collections::HashMap;
use std::fs::read_to_string;

struct Equation {
    terms: HashMap<usize, f64>,
    rhs: Pointf,
}

impl Equation {
    fn new() -> Self {
        Self {
            terms: HashMap::new(),
            rhs: Pointf::default(),
        }
    }
    fn add_term(&mut self, var: usize, coeff: f64) {
        self.terms.insert(var, coeff);
    }
    fn set_rhs(&mut self, rhs: Pointf) {
        self.rhs = rhs;
    }
    fn scale(&mut self, factor: f64) {
        for coeff in self.terms.values_mut() {
            *coeff *= factor;
        }
        self.rhs *= factor;
    }
    fn add_scaled(&mut self, other: &Self, factor: f64) {
        for (&var, &coeff) in &other.terms {
            let entry = self.terms.entry(var).or_default();
            *entry += coeff * factor;
            if is_zero(*entry) {
                self.terms.remove(&var);
            }
        }
        self.rhs += other.rhs * factor;
    }
}

fn is_zero(value: f64) -> bool {
    value.abs() < 1e-9
}

fn get_index<'a>(name: &'a str, map: &mut HashMap<&'a str, usize>) -> usize {
    let next_index = map.len();
    *map.entry(name).or_insert(next_index)
}

fn read_and_parse(path: &str) -> (Vec<Equation>, usize, usize, usize) {
    let input = read_to_string(path).expect("Failed to read input file");
    let mut vars: HashMap<&str, usize> = HashMap::new();
    let mut equations: Vec<Equation> = Vec::new();

    for line in input.lines() {
        let (name, rest) = line.split_once(" is ").unwrap();
        let index = get_index(name, &mut vars);
        let mut equation = Equation::new();
        equation.add_term(index, 1.0);

        match rest {
            _ if rest.starts_with("at ") => {
                let (x, y) = rest[3..].split_once(',').unwrap();
                let point = Pointf::new(x.parse().unwrap(), y.parse().unwrap());
                equation.set_rhs(point);
            }
            _ if rest.starts_with("between ") => {
                let (a, b) = rest[8..].split_once(" and ").unwrap();
                equation.add_term(get_index(a, &mut vars), -0.5);
                equation.add_term(get_index(b, &mut vars), -0.5);
            }
            _ => {
                let (delta, a) = rest.split_once(" from ").unwrap();
                let (dx, dy) = delta.split_once(',').unwrap();
                equation.add_term(get_index(a, &mut vars), -1.0);
                equation.set_rhs(Pointf::new(dx.parse().unwrap(), dy.parse().unwrap()));
            }
        }

        equations.push(equation);
    }

    (equations, vars["SHOVEL"], vars["X"], vars.len())
}

fn solve_eq(
    mut equations: Vec<Equation>,
    target1: usize,
    target2: usize,
    num_vars: usize,
) -> (Pointf, Pointf) {
    let mut deferred: Vec<(Equation, usize)> = Vec::new();

    while let Some((idx, _)) = equations
        .iter()
        .enumerate()
        .min_by_key(|(_, eq)| eq.terms.len())
    {
        let mut pivot = equations.swap_remove(idx);

        let (&var, &coeff) = pivot
            .terms
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .unwrap();
        pivot.scale(1.0 / coeff);

        for eq in &mut equations {
            if let Some(&c) = eq.terms.get(&var) {
                eq.add_scaled(&pivot, -c);
            }
        }

        equations.retain(|eq| !eq.terms.is_empty());
        deferred.push((pivot, var));
    }

    let mut solved: Vec<Option<Pointf>> = vec![None; num_vars];

    for (pivot, var) in deferred.into_iter().rev() {
        let mut rhs = pivot.rhs;
        let mut solvable = true;

        for (&other_var, &coeff) in &pivot.terms {
            if other_var == var {
                continue;
            }
            if let Some(val) = solved[other_var] {
                rhs -= val * coeff;
            } else {
                solvable = false;
                break;
            }
        }

        if solvable {
            solved[var] = Some(rhs);
        }
    }

    (solved[target1].unwrap(), solved[target2].unwrap())
}

fn part1(p: Pointf) -> String {
    p.print_rounded()
}
fn part2(p: Pointf) -> String {
    p.print_rounded()
}

pub fn solve() -> SolutionPair {
    let (equations, target1, target2, num_vars) = read_and_parse("inputs/day07.txt");
    let (t1, t2) = solve_eq(equations, target1, target2, num_vars);
    let sol1 = part1(t1);
    let sol2 = part2(t2);

    (Solution::from(sol1), Solution::from(sol2))
}
