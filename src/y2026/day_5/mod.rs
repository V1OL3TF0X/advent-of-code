pub struct Solution;
use std::str::FromStr;

use itertools::Itertools;
use queues::{queue, IsQueue, Queue};
use tap::prelude::*;

use crate::task_fns::SolveMode;

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        solve(file, 3).to_string()
    }

    fn task_2(&self, file: &str, _: SolveMode) -> String {
        solve(file, usize::MAX).to_string()
    }
}

fn solve(file: &str, limit: usize) -> usize {
    let possibilities: Vec<Button> = file
        .split_whitespace()
        .map(Button::from_str)
        .try_collect()
        .unwrap();
    let mut encountered = vec![false; 10_000];
    encountered[0] = true;
    let mut q = queue![(0, 0)];
    while let Ok((last, depth)) = q.remove() {
        for b in &possibilities {
            let new = b.exec(last);
            if new > 9999 || encountered[new] {
                continue;
            }
            encountered[new] = true;
            if depth == limit - 1 {
                continue;
            }
            let _ = q.add((new, depth + 1));
        }
    }
    encountered
        .into_iter()
        .enumerate()
        .filter(|d| d.1)
        .map(|d| d.0)
        .sum()
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(usize),
    Mult(usize),
    Divide(usize),
    Replace { from: usize, to: usize },
    ToOctal,
    Backspace,
}

impl Button {
    fn exec(&self, mut acc: usize) -> usize {
        match self {
            Button::Append(n) => acc * 10 + n,
            Button::Mult(n) => acc * n,
            Button::Divide(n) => acc / n,
            &Button::Replace { from, to } => {
                if acc == 0 {
                    if from == 0 {
                        to
                    } else {
                        acc
                    }
                } else {
                    let mut result = 0;
                    let mut multiplier = 1;
                    while acc > 0 {
                        let d = acc % 10;
                        result += (if d == from { to } else { d }) * multiplier;
                        acc /= 10;
                        multiplier *= 10;
                    }
                    result
                }
            }
            Button::ToOctal => {
                let mut result = 0;
                let mut multiplier = 1;
                while acc > 0 {
                    result += (acc % 8) * multiplier;
                    acc /= 8;
                    multiplier *= 10;
                }
                result
            }
            Button::Backspace => acc / 10,
        }
    }
}

impl FromStr for Button {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !(s.starts_with('[') && s.ends_with(']')) {
            return Err("button has to be of shape [XXX]");
        }
        let chars = &s.as_bytes()[1..s.len() - 1];
        match chars {
            b"oct" => Self::ToOctal.pipe(Ok),
            b"bksp" => Self::Backspace.pipe(Ok),
            [a @ b'0'..=b'9'] => Self::Append((a - b'0') as usize).pipe(Ok),
            [b'*', a @ b'0'..=b'9'] => Self::Mult((a - b'0') as usize).pipe(Ok),
            [b'/', a @ b'0'..=b'9'] => Self::Divide((a - b'0') as usize).pipe(Ok),
            [a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9'] => Self::Replace {
                from: (a - b'0') as usize,
                to: (b - b'0') as usize,
            }
            .pipe(Ok),
            _ => Err("Invalid input sequence"),
        }
    }
}
