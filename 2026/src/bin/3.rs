use std::collections::HashSet;

use common::{datastructs::grid::Grid, datatypes::vec2::Vec2, io::parse_into_lines_automatic};
use itertools::Itertools;

fn main() {
    dbg!(parse_and_solve_1(parse_into_lines_automatic("3")));
    dbg!(parse_and_solve_2(parse_into_lines_automatic("3")));
}

fn parse_and_solve_1(line_iter: impl Iterator<Item = String>) -> usize {
    let mut tree_positions = Vec::new();
    let grid = line_iter
        .enumerate()
        .map(|(row, line)| {
            line.chars()
                .enumerate()
                .map(|(col, c)| {
                    c.eq(&'#')
                        .then(|| tree_positions.push(Vec2::from_row_column(row, col)));
                    c
                })
                .collect_vec()
        })
        .collect::<Grid<char>>();
    let mut count = 0;
    for (i, tree_pos) in tree_positions.iter().enumerate() {
        for other_pos in &tree_positions[i + 1..] {
            let diag = *tree_pos - *other_pos;
            let pos_x = Vec2::new(other_pos.x + diag.x, other_pos.y);
            let pos_y = Vec2::new(other_pos.x, other_pos.y + diag.y);
            let is_square = grid[pos_x].eq(&'#') && grid[pos_y].eq(&'#');
            if diag.x == diag.y && is_square {
                count += 1;
            }
        }
    }
    count
}

fn parse_and_solve_2(line_iter: impl Iterator<Item = String>) -> usize {
    let mut tree_positions = Vec::new();
    line_iter.enumerate().for_each(|(row, line)| {
        line.chars().enumerate().for_each(|(col, c)| {
            c.eq(&'#')
                .then(|| tree_positions.push(Vec2::from_row_column(row, col)));
        });
    });
    let mut count = 0;
    let tree_set = tree_positions.iter().copied().collect::<HashSet<Vec2>>();
    for (i, a_pos) in tree_positions.iter().enumerate() {
        for b_pos in &tree_positions[i + 1..] {
            let dx = b_pos.x - a_pos.x;
            let dy = b_pos.y - a_pos.y;

            let c = Vec2::new(2 * a_pos.x + dx - dy, 2 * a_pos.y + dy + dx);
            let d = Vec2::new(2 * a_pos.x + dx + dy, 2 * a_pos.y + dy - dx);
            let has_fractional_coordinates =
                c.x % 2 != 0 || c.y % 2 != 0 || d.x % 2 != 0 || d.y % 2 != 0;
            if has_fractional_coordinates {
                continue;
            }
            let c = Vec2::new(c.x / 2, c.y / 2);
            let d = Vec2::new(d.x / 2, d.y / 2);
            if tree_set.contains(&c) && tree_set.contains(&d) {
                count += 1;
            }
        }
    }
    // Each square is counted twice, once for each diagonal.
    count / 2
}

#[test]
fn day3_1_one_squares() {
    let inputs = [
        "#...#
.....
.....
.....
#...#",
        ".#..#
.....
.....
.#..#
.....",
        ".....
.....
.##..
.##..
.....",
        "#.###
.##.#
##.##
.#.#.
.##.#",
    ];
    for input in inputs {
        let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
        assert_eq!(result, 1);
    }
}

#[test]
fn day3_1_two_squares() {
    let inputs = [
        "#..#
.##.
.##.
#..#",
        "#...#
.....
..#.#
.....
#.#.#",
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        ".##..
.##.#
.....
#.##.
..##.",
    ];
    for input in inputs {
        let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
        assert_eq!(result, 2);
    }
}

#[test]
fn day3_1_five_square() {
    let input = "#.#.#
.....
#.#.#
.....
#.#.#";
    let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 5);
}

#[test]
fn day3_1_30_square() {
    let input = "#####
#####
#####
#####
#####";
    let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 30);
}

#[test]
fn day3_2_one_squares() {
    let inputs = [
        "#...#
.....
.....
.....
#...#",
        ".#...
....#
.....
#....
...#.",
        "..#..
.....
#...#
.....
..#..",
        "....#..
.......
#......
.......
......#
.......
..#....",
    ];
    for input in inputs {
        let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
        assert_eq!(result, 1);
    }
}

#[test]
fn day3_2_six_squares() {
    let inputs = [
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
    ];
    for input in inputs {
        let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
        assert_eq!(result, 6);
    }
}

#[test]
fn day3_2_five_square() {
    let input = "#.###
.##.#
##.##
.#.#.
.##.#";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 5);
}

#[test]
fn day3_2_196_square() {
    let input = "#######
#######
#######
#######
#######
#######
#######";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 196);
}
