use std::collections::HashMap;

use common::io::parse_into_lines_automatic;
use itertools::Itertools;

fn main() {
    dbg!(parse_and_solve_1(parse_into_lines_automatic("2")));
    dbg!(parse_and_solve_2(parse_into_lines_automatic("2")));
}

fn parse_and_solve_1(mut line_iter: impl Iterator<Item = String>) -> usize {
    let waypoint = "roygbv";
    let mut dist_tbl = HashMap::new();
    waypoint.chars().for_each(|c| {
        let mut cycle = waypoint.chars().cycle();
        cycle.by_ref().take_while(|w| w != &c).count();
        let mut distances = HashMap::new();
        cycle.take(waypoint.len()).enumerate().for_each(|(i, w)| {
            distances.insert(w, i + 1);
        });
        dist_tbl.insert(c, distances);
    });
    let program = line_iter.next().unwrap();
    let mut at = 'r';
    program.chars().fold(0, |acc, c| {
        let dist = dist_tbl.get(&at).unwrap().get(&c).unwrap();
        at = c;
        acc + dist
    })
}

fn parse_and_solve_2(mut line_iter: impl Iterator<Item = String>) -> usize {
    let waypoint = "roygbv";
    let mut dist_tbl = HashMap::new();
    waypoint.chars().for_each(|c| {
        let mut cycle = waypoint.chars().cycle();
        cycle.by_ref().take_while(|w| w != &c).count();
        let mut distances = HashMap::new();
        cycle.take(waypoint.len()).enumerate().for_each(|(i, w)| {
            distances.insert(w, i + 1);
        });
        dist_tbl.insert(c, distances);
    });
    let program = line_iter.next().unwrap();
    let mut color_counts = HashMap::new();
    program.chars().for_each(|c| {
        *color_counts.entry(c).or_insert(0) += 1_usize;
    });
    let mut at = 'r';
    program.chars().fold(0, |acc, _c| {
        for (c, max_dist) in dist_tbl
            .get(&at)
            .unwrap()
            .iter()
            .sorted_by(|a, b| Ord::cmp(b.1, a.1))
        {
            let count = color_counts.entry(*c).or_default();
            if *count > 0 {
                *count -= 1;
                at = *c;
                return acc + *max_dist;
            }
        }
        acc
    })
}

#[test]
fn day2_1a() {
    let input = "roygbv";
    let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 11);
}

#[test]
fn day2_1b() {
    let input = "vbgyor";
    let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 30);
}

#[test]
fn day2_1c() {
    let input = "vvvvvv";
    let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 35);
}

#[test]
fn day2_2a() {
    let input = "rybryb";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 32);
}

#[test]
fn day2_2b() {
    let input = "vrvbvg";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 33);
}

#[test]
fn day2_2c() {
    let input = "groovyyoyo";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 55);
}

#[test]
fn day2_2d() {
    let input = "roygbvroygbvroygbv";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 103);
}
