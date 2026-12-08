pub struct Solution;
use std::collections::HashMap;

use itertools::Itertools;
use tap::{Pipe, Tap};

use crate::task_fns::SolveMode;

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        solve_simple(file, "SHOVEL")
    }

    fn task_2(&self, file: &str, _: SolveMode) -> String {
        solve_eq(file, "X")
    }
}
fn solve_simple(file: &str, target: &str) -> String {
    let mut instructions: HashMap<&str, Coord<'_>> = file
        .lines()
        .map(|l| l.split_once(" is ").unwrap())
        .map(|(pt, coord)| (pt, Coord::try_from(coord).expect("all coords should parse")))
        .collect();
    solve(target, &mut instructions);
    let Coord::At(from_x, from_y) = instructions.get(target).unwrap() else {
        panic!("after solving, \"{target}\" should be absolute");
    };
    format!("{from_x},{from_y}")
}

fn solve<'a, 'b: 'a>(from: &'b str, instr: &mut HashMap<&'a str, Coord<'a>>) {
    let current = *instr.get(from).expect(from);
    match &current {
        Coord::At(_, _) => {}
        Coord::Relative(x, y, p) => {
            solve(p, instr);
            let Coord::At(from_x, from_y) = instr.get(p).unwrap() else {
                panic!("after solving, {from} should be absolute");
            };
            instr.insert(from, Coord::At(*from_x + x, *from_y + y));
        }
        Coord::Between(p1, p2) => {
            solve(p1, instr);
            solve(p2, instr);
            let Coord::At(p1_x, p1_y) = instr.get(p1).unwrap() else {
                panic!("after solving, {p1} should be absolute");
            };
            let Coord::At(p2_x, p2_y) = instr.get(p2).unwrap() else {
                panic!("after solving, {p2} should be absolute");
            };
            instr.insert(from, Coord::At((*p1_x + p2_x) / 2, (*p1_y + p2_y) / 2));
        }
    }
}

fn solve_eq(file: &str, target: &str) -> String {
    let (vars, equations) = file
        .lines()
        .map(|l| l.split_once(" is ").unwrap())
        .map(|(pt, coord)| (pt, Coord::try_from(coord).expect("all coords should parse")))
        .map(Equation::from)
        .fold(
            (HashMap::<&str, usize>::new(), Vec::<Equation<'_>>::new()),
            |mut collectors, eq| {
                eq.coeffs.iter().for_each(|c| {
                    let last = collectors.0.len();
                    collectors.0.entry(c.0).or_insert(last);
                });
                collectors.1.push(eq);
                collectors
            },
        );
    let var_n = vars.len(); // x and y
    let mut matrix = equations
        .into_iter()
        .map(|eq| {
            vec![0.0; var_n].tap_mut(|v| {
                eq.coeffs.iter().for_each(|c| v[vars[c.0]] += c.1);
                v.push(eq.eq.0);
                v.push(eq.eq.1);
            })
        })
        .collect_vec();

    let target_index = vars[target];
    let pivot = gj(&mut matrix, var_n + 2 /* x and y rows */).pipe(|p| {
        p[target_index].unwrap_or_else(|| {
            let vars_in_order = vec![""; var_n].tap_mut(|vs| {
                vars.iter().for_each(|(k, v)| {
                    vs[*v] = k;
                });
                vs.push("x");
                vs.push("y");
            });
            panic!(
                "X should be pinned: {p:?}\n{}",
                p.iter()
                    .enumerate()
                    .filter(|(_, v)| v.is_some())
                    .map(|(i, v)| format!("{} -> {v:?}", vars_in_order[i]))
                    .join("\n")
            )
        })
    });
    assert!(
        (0..var_n + 2)
            .filter(|&i| i != target_index)
            .map(|i| matrix[pivot][i])
            .any(|c| c.abs() > 1e-6),
        "{target} shouldn't depend on anything now"
    );

    format!("{},{}", matrix[pivot][var_n], matrix[pivot][var_n + 1])
}
fn gj(matrix: &mut [Vec<f32>], n: usize) -> Vec<Option<usize>> {
    let mut pivots = vec![None; n];
    let mut rank = 0;
    for col in 0..n {
        let Some(best_candidate) = matrix
            .iter()
            .skip(rank)
            .position_max_by(|a, b| a[col].abs().total_cmp(&b[col].abs()))
            .map(|i| i + rank)
        else {
            break;
        };
        if matrix[best_candidate][col].abs() < 1e-9 {
            // already reduced
            continue;
        }
        matrix.swap(rank, best_candidate);
        (0..matrix.len()).for_each(|i| {
            if i == rank {
                let factor = 1.0 - 1.0 / matrix[rank][col];
                if factor == 0.0 {
                    return;
                }
                matrix[rank].iter_mut().for_each(|v| *v -= factor * *v);
                return;
            }
            let factor = matrix[i][col] / matrix[rank][col];
            if factor == 0.0 {
                return;
            }
            // magic with indices to not clone the pivot array
            let (i_col, rank_col) = matrix.split_at_mut(rank.max(i)).pipe(|(left, right)| {
                if rank < i {
                    (&mut right[0], &left[rank])
                } else {
                    (&mut left[i], &right[0])
                }
            });
            i_col
                .iter_mut()
                .zip(rank_col.iter())
                .for_each(|(v, p)| *v -= p * factor);
        });
        pivots[col] = Some(rank);
        rank += 1;
    }
    pivots
}

#[derive(Debug)]
struct Equation<'a> {
    coeffs: Vec<(&'a str, f32)>,
    eq: (f32, f32),
}
impl<'a> From<(&'a str, Coord<'a>)> for Equation<'a> {
    fn from((o, coord): (&'a str, Coord<'a>)) -> Self {
        match coord {
            Coord::At(x, y) => Self {
                coeffs: vec![(o, 1.0)],
                eq: (x as f32, y as f32),
            },
            Coord::Between(p1, p2) => Self {
                coeffs: vec![(o, 2.0), (p1, -1.0), (p2, -1.0)],
                eq: (0.0, 0.0),
            },
            Coord::Relative(x, y, p) => Self {
                coeffs: vec![(o, 1.0), (p, -1.0)],
                eq: (x as f32, y as f32),
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Coord<'a> {
    At(isize, isize),
    Relative(isize, isize, &'a str),
    Between(&'a str, &'a str),
}

impl<'a> TryFrom<&'a str> for Coord<'a> {
    type Error = &'static str;

    fn try_from(s: &'a str) -> Result<Self, Self::Error> {
        if s.starts_with("at ") {
            let (n1, n2) = s
                .trim_prefix("at ")
                .trim()
                .split_once(',')
                .and_then(|(s1, s2)| Some((s1.parse().ok()?, s2.parse().ok()?)))
                .ok_or("couldn't parse the values for at coord")?;
            return Self::At(n1, n2).pipe(Ok);
        }
        if s.starts_with("between") {
            let (p1, p2) = s
                .trim_prefix("between")
                .trim()
                .split_once(" and ")
                .ok_or("couldn't parse between coord")?;
            return Self::Between(p1, p2).pipe(Ok);
        }
        if !s.contains("from") {
            return Err("Wrong variant");
        }
        let (nums, pt) = s
            .split_once(" from ")
            .ok_or("couldn't parse between coord")?;
        let (n1, n2) = nums
            .split_once(',')
            .and_then(|(s1, s2)| Some((s1.parse().ok()?, s2.parse().ok()?)))
            .ok_or("couldn't parse the values for at coord")?;
        Self::Relative(n1, n2, pt).pipe(Ok)
    }
}
