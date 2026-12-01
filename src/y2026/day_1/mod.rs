pub struct Solution;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::task_fns::SolveMode;

#[derive(Eq, Debug)]
struct Count(usize, usize);
impl PartialEq for Count {
    fn eq(&self, other: &Self) -> bool {
        self.1.eq(&other.1)
    }
}
impl PartialOrd for Count {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Count {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.1.cmp(&other.1)
    }
}

impl From<(usize, &usize)> for Count {
    fn from(value: (usize, &usize)) -> Self {
        Count(value.0, *value.1)
    }
}

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        let mut counts = [0usize; 1000];
        parse_input(file).for_each(|e| counts[e] += 1);
        let mut heap = BinaryHeap::from_iter(counts.iter().enumerate().map(Count::from));

        let mut prod = 1;
        (0..3).for_each(|_| {
            let n = unsafe { heap.pop().unwrap_unchecked() };
            println!("{n:?}");
            prod *= n.0;
        });
        prod.to_string()
    }

    fn task_2(&self, file: &str, _: SolveMode) -> String {
        let mut counts = [usize::MAX; 1000];
        parse_input(file).for_each(|e| {
            if counts[e].eq(&usize::MAX) {
                counts[e] = 1;
            } else {
                counts[e] += 1;
            }
        });
        let mut heap =
            BinaryHeap::from_iter(counts.iter().enumerate().map(Count::from).map(Reverse));

        let mut prod = 1;
        (0..3).for_each(|_| {
            let n = unsafe { heap.pop().unwrap_unchecked() };
            println!("{n:?}");
            prod *= n.0 .0;
        });
        prod.to_string()
    }
}

fn parse_input(file: &str) -> impl Iterator<Item = usize> + use<'_> {
    file.split_whitespace().flat_map(str::parse::<usize>)
}
