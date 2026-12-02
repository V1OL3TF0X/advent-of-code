pub struct Solution;
use itertools::Itertools;

use crate::task_fns::SolveMode;

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        run_all(file, |line| {
            let mut repeat = 0;
            let mut index = 0;
            line.chars().for_each(|c| {
                let next = get_waypoint_index(&c);
                if next <= index {
                    repeat += 1;
                }
                index = next;
            });
            repeat * 6 + index
        })
    }

    fn task_2(&self, file: &str, _: SolveMode) -> String {
        run_all(file, |line| {
            let mut counts = [0usize; 6];
            line.chars()
                .for_each(|c| counts[get_waypoint_rearranged_index(&c)] += 1);
            let mut last_ind = 0;
            (0..6).fold(0, |result, i| {
                if counts[i].eq(&0usize) {
                    return result;
                }
                let new = result + 6 * (counts[i] - 1) + (6 + last_ind - i);
                last_ind = i;
                new
            })
        })
    }
}

fn run_all(file: &str, cb: impl Fn(&str) -> usize) -> String {
    file.lines().map(cb).join("\n")
}

fn get_waypoint_index(waypoint: &char) -> usize {
    match waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("waypoints can only be r o y g b or v!"),
    }
}
fn get_waypoint_rearranged_index(waypoint: &char) -> usize {
    match waypoint {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => unreachable!("waypoints can only be r o y g b or v!"),
    }
}
