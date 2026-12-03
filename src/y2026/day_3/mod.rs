pub struct Solution;
use itertools::Itertools;

use crate::task_fns::SolveMode;

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        run_all(file, |grid| {
            let grid = to_grid(grid);
            let grid_y = grid.len();
            let grid_x = grid[0].len();

            grid.iter()
                .take(grid_y - 1)
                .enumerate()
                .flat_map(|(y, row)| {
                    row.iter()
                        .enumerate()
                        .take(grid_x - 1)
                        .filter(|(_, c)| **c)
                        .flat_map(move |(x, _)| {
                            (1..(grid_y - y).min(grid_x - x)).map(move |d| (x, y, d))
                        })
                })
                .filter(|&(start_x, start_y, d)| {
                    grid[start_y][start_x + d]
                        && grid[start_y + d][start_x]
                        && grid[start_y + d][start_x + d]
                })
                .count()
        })
    }

    fn task_2(&self, file: &str, _: SolveMode) -> String {
        run_all(file, |grid| {
            let grid = to_grid(grid);
            let grid_y = grid.len();
            let grid_x = grid[0].len();

            grid.iter()
                .take(grid_y - 1)
                .enumerate()
                .flat_map(|(y, row)| {
                    row.iter()
                        .enumerate()
                        .take(grid_x - 1)
                        .filter(|(_, c)| **c)
                        .flat_map(move |(x, _)| {
                            (0..(grid_y - y).min(x + 1)).flat_map(move |dy| {
                                (1..(grid_x - x))
                                    .filter(move |dx| {
                                        !(*dx == 0 && dy == 0) && *dx + dy + y < grid_y
                                    })
                                    .map(move |dx| (x, y, dx, dy))
                            })
                        })
                })
                .filter(|&(start_x, start_y, dx, dy)| {
                    grid[start_y + dy][start_x + dx]
                        && grid[start_y + dx][start_x - dy]
                        && grid[start_y + dx + dy][start_x - dy + dx]
                })
                .count()
        })
    }
}

fn run_all(file: &str, cb: impl Fn(&str) -> usize) -> String {
    file.split(if std::env::consts::OS == "windows" {
        "\r\n\r\n"
    } else {
        "\n\n"
    })
    .map(cb)
    // .enumerate()
    // .map(|(i, case)| {
    //     println!("grid {i}");
    //     cb(case)
    // })
    .join("\n")
}

fn to_grid(grid_str: &str) -> Vec<Vec<bool>> {
    grid_str
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>()
}
