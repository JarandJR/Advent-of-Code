use std::collections::HashMap;

use common::io::parse_into_lines_automatic;

fn main() {
    dbg!(parse_and_solve(parse_into_lines_automatic("4")));
    dbg!(parse_and_solve(std::iter::once(
        parse_into_lines_automatic("4").collect::<String>()
    )));
}

fn parse_and_solve(line_iter: impl Iterator<Item = String>) -> usize {
    line_iter
        .map(|line| {
            let mut colors = HashMap::new();
            line.chars()
                .enumerate()
                .flat_map(|(i, c)| c.ne(&'?').then(|| (c, i)))
                .for_each(|(c, pos)| {
                    colors.entry(c).or_insert(Vec::new()).push(pos);
                });
            (1..=line.len())
                .find(|ins| {
                    let mut seen = HashMap::new();
                    let valid = colors.iter().all(|(color, positions)| {
                        positions
                            .iter()
                            .all(|pos| seen.entry(pos % ins).or_insert(color) == &color)
                    });
                    valid
                })
                .unwrap_or(1)
        })
        .sum()
}

#[test]
fn day4_1() {
    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
???rvv??"; // Extra case for testing
    let result = parse_and_solve(input.lines().map(|s| s.to_owned()));
    assert_eq!(result, 16 + 3);
}

#[test]
fn day4_2() {
    let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    let result = parse_and_solve(std::iter::once(input.lines().collect::<String>()));
    assert_eq!(result, 16);
}
