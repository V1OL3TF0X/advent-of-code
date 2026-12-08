pub struct Solution;
use std::{collections::HashMap, ops::RangeInclusive, str::FromStr};

use itertools::Itertools;
use tap::{Pipe, Tap};

use crate::task_fns::SolveMode;

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        SeedData::from_str(file).unwrap().pipe(solve)
    }

    fn task_2(&self, file: &str, _: SolveMode) -> String {
        SeedData::from_str(file)
            .unwrap()
            .tap_mut(|i| i.start += 100_000_000_000_000)
            .pipe(solve)
    }
}

fn solve(init: SeedData) -> String {
    let mut letter_cache =
        HashMap::from_iter(init.seed.iter().copied().map(char::from).enumerate());
    #[allow(clippy::single_range_in_vec_init)]
    let mut ranges = vec![0..=(init.seed.len() - 1)];
    let mut step = 1;
    while let Some(r) = ranges.last()
        && *r.end() < init.len + init.start
    {
        ranges.push((r.end() + 1)..=(r.end() + step));
        step += 1;
    }
    ((init.start - 1)..(init.start + init.len - 1))
        .map(|i| find_password_letter(i, &mut letter_cache, &ranges))
        .collect()
}

fn find_password_letter(
    i: usize,
    cache: &mut HashMap<usize, char>,
    ranges: &[RangeInclusive<usize>],
) -> char {
    if let Some(&c) = cache.get(&i) {
        return c;
    }
    let (index, including_range) = ranges
        .iter()
        .enumerate()
        .rev()
        .find(|(_, r)| r.contains(&i))
        .unwrap_or_else(|| panic!("no range found containing {i}\n{ranges:?}"));
    let n = index + including_range.end() - i - 1;
    let c = find_password_letter(n, cache, ranges);
    cache.insert(i, c);
    c
}

struct SeedData {
    seed: Vec<u8>,
    len: usize,
    start: usize,
}

impl FromStr for SeedData {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let l = s
            .lines()
            .take(3)
            .map(|s| {
                s.split_once(": ")
                    .map(|t| t.1)
                    .ok_or("couldn't parse the input")
            })
            .collect_vec();
        Self {
            seed: l[0]?.into(),
            start: l[1]?.parse().or(Err("couldn't parse length"))?,
            len: l[2]?.parse().or(Err("couldn't parse length"))?,
        }
        .pipe(Ok)
    }
}
