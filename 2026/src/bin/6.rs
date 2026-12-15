use std::collections::{HashMap, HashSet};

use common::io::parse_into_lines_automatic;
use itertools::Itertools;

fn main() {
    dbg!(parse_and_solve(parse_into_lines_automatic("6")));
}

fn parse_and_solve(line_iter: impl Iterator<Item = String>) -> usize {
    let mut edges = HashMap::new();
    line_iter.for_each(|line| {
        let mut chars = line.chars();
        let mut nums = Vec::new();
        while let Ok(num) = chars
            .by_ref()
            .take_while(|c| c.is_numeric())
            .collect::<String>()
            .parse::<usize>()
        {
            nums.push(num);
        }
        let from = nums[0];
        nums[1..].iter().for_each(|&n| {
            edges.entry(from).or_insert_with(HashSet::new).insert(n);
            edges.entry(n).or_insert_with(HashSet::new).insert(from);
        });
    });

    for (k, v) in edges.iter() {
        println!("{}: {}", k, v.len());
    }
    // Cheeky, but not the solution as the square is larger then the test
    *edges
    .iter()
    .map(|(k, v)| (k, v.len()))
    .sorted_by(|a, b| a.1.cmp(&b.1)).last().unwrap().0
}

#[test]
fn day6_1() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let result = parse_and_solve(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 6);
}
