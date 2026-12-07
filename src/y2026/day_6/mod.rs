pub struct Solution;
use std::collections::HashMap;

use itertools::Itertools;
use nalgebra::{Matrix3, Point2};
use regex::Regex;
use tap::Pipe;

use crate::task_fns::SolveMode;

lazy_static::lazy_static! {
    static ref REG: Regex = Regex::new(r"(?P<from>\d+)-(?P<to>\d+(?:,\d+)*)").unwrap();
}

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        let (grid, width, height) = make_grid(file);
        grid[height / 2][width / 2].to_string()
    }

    fn task_2(&self, file: &str, mode: SolveMode) -> String {
        let (target_coords, target) = match mode {
            SolveMode::Sample => (
                [
                    Point2::new(11.0, 20.0),
                    Point2::new(10.0, 22.0),
                    Point2::new(12.0, 20.0),
                ],
                7,
            ),
            SolveMode::Real => (
                [
                    Point2::new(47.0, 30.0),
                    Point2::new(29.0, 59.0),
                    Point2::new(56.0, 35.0),
                ],
                2026,
            ),
        };
        let (grid, width, height) = make_grid(file);
        let target_current_coords = (0..width)
            .cartesian_product(0..height)
            .find(|&(x, y)| grid[y][x] == target)
            .map(|(x, y)| Point2::new(x as f32, y as f32))
            .unwrap()
            .to_homogeneous();
        let corner_coords = (0..width)
            .cartesian_product(0..height)
            .filter(|&(x, y)| grid[y][x] <= 3)
            .sorted_by_key(|&(x, y)| grid[y][x])
            .map(|(x, y)| Point2::new(x as f32, y as f32))
            .collect::<Vec<_>>();
        let x = Matrix3::from_columns(&[
            corner_coords[0].to_homogeneous(),
            corner_coords[1].to_homogeneous(),
            corner_coords[2].to_homogeneous(),
        ]);
        let y = Matrix3::from_columns(&[
            target_coords[0].to_homogeneous(),
            target_coords[1].to_homogeneous(),
            target_coords[2].to_homogeneous(),
        ]);
        (y * x.try_inverse().unwrap() * target_current_coords)
            .pipe(|p| format!("{},{}", p[0].round(), p[1].round()))
    }
}

fn make_grid(file: &str) -> (Vec<Vec<usize>>, usize, usize) {
    let connections =
        file.lines()
            .fold(HashMap::<usize, Vec<usize>>::new(), |mut connections, l| {
                let caps = REG.captures(l).expect(l);
                let from: usize = caps["from"].parse().expect(l);
                let to: Vec<usize> = caps["to"].split(',').map(str::parse).try_collect().unwrap();
                to.iter().for_each(|t| {
                    connections
                        .entry(*t)
                        .and_modify(|c| {
                            if !c.contains(&from) {
                                c.push(from);
                            }
                        })
                        .or_insert_with(|| vec![from]);
                });
                connections
                    .entry(from)
                    .and_modify(|c| {
                        to.iter().for_each(|t| {
                            if !c.contains(t) {
                                c.push(*t)
                            }
                        })
                    })
                    .or_insert(to);
                connections
            });
    let corners = connections
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| k)
        .copied()
        .collect::<Vec<_>>();
    let corner_siblings = connections.get(&corners[0]).unwrap();
    let mut used = vec![false; *connections.keys().max().unwrap() + 1];
    let mut grid = vec![
        vec![corners[0], corner_siblings[0]],
        vec![corner_siblings[1]],
    ];
    used[corners[0]] = true;
    used[corner_siblings[0]] = true;
    used[corner_siblings[1]] = true;
    let mut current = corner_siblings[0];
    let mut current_ind = 1;
    // construct first side of the grid
    while !corners.contains(&current) {
        current = *connections
            .get(&current)
            .unwrap()
            .iter()
            .filter(|n| !used[**n])
            .min_by_key(|n| connections.get(n).unwrap().len())
            .unwrap();
        grid[0].push(current);
        current_ind += 1;
        used[current] = true;
    }
    let width = current_ind + 1;
    let height = connections.len() / width - 1;
    //center
    for row in 1..height {
        let first_siblings = connections
            .get(&grid[row][0])
            .unwrap()
            .iter()
            .filter(|n| !used[**n])
            .copied()
            .collect::<Vec<_>>();
        let (next_start, next) = if connections.get(&first_siblings[0]).unwrap().len()
            < connections.get(&first_siblings[1]).unwrap().len()
        {
            (first_siblings[0], first_siblings[1])
        } else {
            (first_siblings[1], first_siblings[0])
        };
        grid.push(vec![next_start]);
        assert!(
            !used[next_start] && !used[next],
            "either {next} or {next_start} was already used: {grid:?}\n{connections:?}\n{used:?}"
        );
        used[next_start] = true;
        used[next] = true;
        grid[row].push(next);
        for i in 2..width {
            let current = grid[row][i - 1];
            let sibling_to_find = grid[row - 1][i];
            let new = *connections
                .get(&current)
                .unwrap()
                .iter()
                .find(|node| {
                    !used[**node] && connections.get(*node).unwrap().contains(&sibling_to_find)
                })
                .unwrap();
            grid[row].push(new);
            assert!(
                !used[new],
                "{new} was already used: {grid:?}\n{connections:?}\n{used:?}"
            );
            used[new] = true;
        }
    }
    // last row
    for i in 1..width {
        let current = grid[height][i - 1];
        let sibling_to_find = grid[height - 1][i];
        grid[height].push(
            *connections
                .get(&current)
                .unwrap()
                .iter()
                .find(|node| {
                    !used[**node] && connections.get(*node).unwrap().contains(&sibling_to_find)
                })
                .unwrap(),
        );
        used[grid[height][i]] = true;
    }
    (grid, width, height + 1)
}
