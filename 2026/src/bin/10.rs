use std::collections::{HashSet, VecDeque};

use common::{datastructs::grid::Grid, datatypes::vec2::Vec2, io::parse_into_lines_automatic};
use itertools::Itertools;

fn main() {
    dbg!(parse_and_solve_1(parse_into_lines_automatic("10")));
    dbg!(parse_and_solve_2(parse_into_lines_automatic("10")));
}

fn parse_and_solve_1(mut line_iter: impl Iterator<Item = String>) -> usize {
    let mut sum_boards = Vec::new();
    loop {
        let mut robot_positions = Vec::new();
        let grid = line_iter
            .by_ref()
            .take_while(|line| !line.is_empty())
            .enumerate()
            .map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .map(|(col, c)| {
                        c.eq(&'@')
                            .then(|| robot_positions.push(Vec2::from_row_column(row, col)));
                        c
                    })
                    .collect_vec()
            })
            .collect::<Grid<char>>();
        if grid.iter().count() == 0 {
            break;
        }
        sum_boards.push(
            robot_positions
                .into_iter()
                .map(|robot| shortest_path_bfs(robot, &grid))
                .sum(),
        );
    }
    sum_boards.iter().product()
}

fn shortest_path_bfs(start_pos: Vec2, grid: &Grid<char>) -> usize {
    let mut que = VecDeque::from([(start_pos, 0)]);
    let mut visited = HashSet::from([start_pos]);
    while let Some((pos, steps)) = que.pop_front() {
        let next_steps = steps + 1;
        for p in grid.four_connectedness(pos, |c| c.ne(&'#')) {
            if grid[p] == 'S' {
                return next_steps;
            }
            if visited.insert(p) {
                que.push_back((p, next_steps));
            }
        }
    }
    usize::MAX
}

fn parse_and_solve_2(mut line_iter: impl Iterator<Item = String>) -> usize {
    let mut sum_boards = Vec::new();
    loop {
        let mut robot_positions = Vec::new();
        let grid = line_iter
            .by_ref()
            .take_while(|line| !line.is_empty())
            .enumerate()
            .map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .map(|(col, c)| {
                        c.eq(&'@')
                            .then(|| robot_positions.push(Vec2::from_row_column(row, col)));
                        c
                    })
                    .collect_vec()
            })
            .collect::<Grid<char>>();
        if grid.iter().count() == 0 {
            break;
        }
        sum_boards.push(
            robot_positions
                .into_iter()
                .map(|robot| shortest_path_bfs(robot, &grid))
                .sum(),
        );
    }
    sum_boards.iter().product()
}

#[test]
fn day10_1() {
    let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    let result = parse_and_solve_1(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 48384);
}

#[test]
fn day10_2() {
    let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    let result = parse_and_solve_2(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 21 * 16 * 34);
}
