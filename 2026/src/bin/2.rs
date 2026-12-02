use std::collections::HashMap;

use common::io::parse_into_lines_automatic;

fn main() {
    dbg!(parse_and_solve_1(parse_into_lines_automatic("2")));
}

fn parse_and_solve_1(mut line_iter: impl Iterator<Item = String>) -> usize {
    let waypoint = "roygbv";
    let mut dist_tbl = HashMap::new();
    waypoint.chars().for_each(|c| {
        let mut cycle = waypoint.chars().cycle();
        cycle.by_ref().take_while(|w| w != &c).count();
        let mut distances = HashMap::new();
        cycle.take(waypoint.len()).enumerate().for_each(|(i, w)| {distances.insert(w, i+1);});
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
