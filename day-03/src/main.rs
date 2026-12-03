use std::{collections::HashSet, hash::Hash, num::NonZeroUsize};

#[allow(clippy::wildcard_imports)]
use utils::*;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Square {
    top_left: Coordinate,
    top_right: Coordinate,
    bottom_left: Coordinate,
    bottom_right: Coordinate,
}

impl Square {
    fn within(&self, set: &HashSet<Coordinate>) -> bool {
        set.contains(&self.top_left)
            && set.contains(&self.top_right)
            && set.contains(&self.bottom_left)
            && set.contains(&self.bottom_right)
    }

    fn rotate(&self, rotation: usize) -> Option<Self> {
        let temp = Self {
            top_left: self.top_left,
            top_right: Coordinate {
                row: self.top_right.row.checked_add(rotation)?,
                col: self.top_right.col.checked_sub(rotation)?,
            },
            bottom_left: Coordinate {
                row: self.bottom_left.row.checked_sub(rotation)?,
                col: self.bottom_left.col.checked_sub(rotation)?,
            },
            bottom_right: Coordinate {
                row: self.bottom_right.row,
                col: self.bottom_right.col.checked_sub(rotation * 2)?,
            },
        };
        if (temp.top_right.row <= temp.top_left.row
            && temp.bottom_left.row <= temp.top_left.row
            && temp.bottom_right.row <= temp.top_left.row)
            || (temp.top_right.col <= temp.top_left.col
                && temp.bottom_left.col <= temp.top_left.col
                && temp.bottom_right.col <= temp.top_left.col)
        {
            None
        } else {
            Some(temp)
        }
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Coordinate {
    row: usize,
    col: usize,
}

impl Coordinate {
    fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    fn square(&self, size: NonZeroUsize) -> Square {
        let alt_row = self.row + size.get();
        let alt_col = self.col + size.get();

        Square {
            top_left: *self,
            top_right: Coordinate::new(self.row, alt_col),
            bottom_left: Coordinate::new(alt_row, self.col),
            bottom_right: Coordinate::new(alt_row, alt_col),
        }
    }
}

#[derive(Debug, PartialEq)]
struct InputData {
    coordinates: HashSet<Coordinate>,
    width: usize,
    height: usize,
}

fn parse(input: &str) -> ParseResult<'_, InputData> {
    let coordinates: HashSet<Coordinate> = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.bytes()
                .enumerate()
                .filter(|(_, c)| *c == b'#')
                .map(move |(col, _)| Coordinate::new(row, col))
        })
        .collect();
    let width = coordinates
        .iter()
        .map(|coordinate| coordinate.col)
        .max()
        .unwrap();
    let height = coordinates
        .iter()
        .map(|coordinate| coordinate.row)
        .max()
        .unwrap();
    Ok((
        input,
        InputData {
            coordinates,
            width,
            height,
        },
    ))
}

#[allow(clippy::unnecessary_wraps)]
fn part1(input: &InputData) -> AocResult<usize> {
    Ok(input
        .coordinates
        .iter()
        .flat_map(|coordinate| {
            let remaining_size = (input.width + 1) - coordinate.row;
            (1..=remaining_size)
                .into_iter()
                .map(|size| NonZeroUsize::new(size).unwrap())
                .filter(|size| coordinate.square(*size).within(&input.coordinates))
        })
        .count())
}

#[allow(clippy::unnecessary_wraps)]
fn part2(input: &InputData) -> AocResult<usize> {
    Ok(input
        .coordinates
        .iter()
        .flat_map(|coordinate| {
            let remaining_size = (input.width + 1) - coordinate.row;
            (1..=remaining_size)
                .into_iter()
                .map(|size| NonZeroUsize::new(size).unwrap())
                .flat_map(move |size| {
                    (0..=size.get())
                        .filter_map(move |rotation| coordinate.square(size).rotate(rotation))
                        .filter(|square| square.within(&input.coordinates))
                })
        })
        .count())
}

aoc_main!(parse, part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_1: &str = "#...#
.....
.....
.....
#...#
";
    const INPUT_2: &str = ".#..#
.....
.....
.#..#
.....
";
    const INPUT_3: &str = ".....
.....
.##..
.##..
.....
";
    const INPUT_4: &str = "#.###
.##.#
##.##
.#.#.
.##.#
";
    const INPUT_5: &str = "#..#
.##.
.##.
#..#
";
    const INPUT_6: &str = ".#...
....#
.....
#....
...#.
";
    const INPUT_7: &str = "#.###
.##.#
##.##
.#.#.
.##.#
";
    const INPUT_8: &str = "#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn test_parser() {
        assert_parser!(
            parse,
            INPUT_1,
            InputData {
                coordinates: HashSet::from([
                    Coordinate { row: 0, col: 0 },
                    Coordinate { row: 4, col: 4 },
                    Coordinate { row: 0, col: 4 },
                    Coordinate { row: 4, col: 0 }
                ]),
                height: 4,
                width: 4,
            }
        );
    }

    #[test]
    fn test_part1() {
        assert_part!(parse, part1, INPUT_1, 1);
        assert_part!(parse, part1, INPUT_2, 1);
        assert_part!(parse, part1, INPUT_3, 1);
        assert_part!(parse, part1, INPUT_4, 1);
        assert_part!(parse, part1, INPUT_5, 2);
    }

    #[test]
    fn test_part2() {
        assert_part!(parse, part1, INPUT_1, 1);
        assert_part!(parse, part1, INPUT_2, 1);
        assert_part!(parse, part1, INPUT_3, 1);
        assert_part!(parse, part1, INPUT_4, 1);
        assert_part!(parse, part1, INPUT_5, 2);
        assert_part!(parse, part2, INPUT_6, 1);
        assert_part!(parse, part2, INPUT_7, 5);
        assert_part!(parse, part2, INPUT_8, 196);
    }
}
