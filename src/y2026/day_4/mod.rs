pub struct Solution;

use std::collections::HashSet;

use crate::task_fns::SolveMode;

impl crate::task_fns::TaskFns for Solution {
    fn task_1(&self, file: &str, _: SolveMode) -> String {
        file.lines()
            .map(find_shortest_barcode)
            .sum::<usize>()
            .to_string()
    }

    fn task_2(&self, file: &str, _: SolveMode) -> String {
        find_shortest_barcode(&file.replace(
            if std::env::consts::OS == "windows" {
                "\r\n"
            } else {
                "\n"
            },
            "",
        ))
        .to_string()
    }
}

fn find_shortest_barcode(barcode: &str) -> usize {
    let mut enc = HashSet::new();
    let chars = barcode
        .chars()
        .enumerate()
        .filter(|(_, c)| *c != '?')
        .inspect(|&(_, c)| {
            enc.insert(c);
        })
        .collect::<Vec<_>>();
    if enc.is_empty() {
        return 1;
    }
    let mut div = enc.len();
    'search: loop {
        if div >= barcode.len() {
            return barcode.len();
        }
        let mut modulos = vec!['X'; div];
        for &(i, c) in &chars {
            let modulo = i % div;

            if modulos[modulo] == 'X' {
                modulos[modulo] = c;
                continue;
            }
            if modulos[modulo] != c {
                div += 1;
                continue 'search;
            }
        }
        return modulos.len();
    }
}
