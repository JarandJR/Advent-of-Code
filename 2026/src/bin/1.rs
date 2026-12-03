use std::collections::HashMap;

use common::io::parse_into_lines_automatic;
use itertools::Itertools;

fn main() {
    dbg!(parse_and_solve_1(parse_into_lines_automatic("1")));
    dbg!(parse_and_solve_2(parse_into_lines_automatic("1")));
}

fn parse_and_solve_1(line_iter: impl Iterator<Item = String>) -> usize {
    let mut id_count = HashMap::new();
    line_iter
        .filter_map(|str| str.parse::<usize>().ok())
        .for_each(|id| {
            id_count
                .entry(id)
                .and_modify(|count| *count += 1_usize)
                .or_insert(1);
        });
    id_count
        .iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .take(3)
        .fold(1, |acc, (id, _)| acc * id)
}

fn parse_and_solve_2(line_iter: impl Iterator<Item = String>) -> usize {
    let mut id_count = HashMap::new();
    line_iter
        .filter_map(|str| str.parse::<usize>().ok())
        .for_each(|id| {
            id_count
                .entry(id)
                .and_modify(|count| *count += 1_usize)
                .or_insert(1);
        });
    id_count
        .iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .rev()
        .take(3)
        .fold(1, |acc, (id, _)| acc * id)
}

#[test]
fn day1_1() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 186276);
}

#[test]
fn day1_2() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 193050);
}
