use std::iter;

use itertools::Itertools;
#[allow(clippy::wildcard_imports)]
use utils::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn distance(&self, other: &Self) -> usize {
        if self == other {
            6
        } else {
            let self_u = *self as usize;
            let other_u = *other as usize;

            if self_u < other_u {
                other_u - self_u
            } else {
                6usize - (self_u - other_u)
            }
        }
    }
}

#[derive(Debug, PartialEq)]
struct InputData(Vec<Color>);

fn parse(input: &str) -> ParseResult<'_, InputData> {
    use nom::{Parser, branch::alt, bytes::complete::tag, combinator::map, multi::many1};
    //roygbv
    let red = map(tag("r"), |_| Color::Red);
    let orange = map(tag("o"), |_| Color::Orange);
    let yellow = map(tag("y"), |_| Color::Yellow);
    let green = map(tag("g"), |_| Color::Green);
    let blue = map(tag("b"), |_| Color::Blue);
    let violet = map(tag("v"), |_| Color::Violet);
    let color = alt((red, orange, yellow, green, blue, violet));

    map(many1(color), InputData).parse(input)
}

#[allow(clippy::unnecessary_wraps)]
fn part1(input: &InputData) -> AocResult<usize> {
    let start = iter::once(&Color::Red);

    Ok(start
        .chain(input.0.iter())
        .tuple_windows()
        .map(|(a, b)| a.distance(b))
        .sum())
}

#[allow(clippy::unnecessary_wraps)]
fn part2(input: &InputData) -> AocResult<usize> {
    Ok(input
        .0
        .iter()
        .copied()
        .counts()
        .iter()
        .sorted_by_key(|(k, _)| Color::Red.distance(k))
        .rev()
        .fold((Color::Red, 0usize), |(last, total), (color, count)| {
            (*color, total + last.distance(color) + (6 * (count - 1)))
        })
        .1)
}

aoc_main!(parse, part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_1: &str = "roygbv";
    const INPUT_2: &str = "vbgyor";
    const INPUT_3: &str = "vvvvvv";
    const INPUT_4: &str = "vrvbvg";
    const INPUT_5: &str = "groovyyoyo";
    const INPUT_6: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_parser() {
        use Color::*;

        assert_parser!(
            parse,
            INPUT_1,
            InputData(vec![Red, Orange, Yellow, Green, Blue, Violet])
        );
        assert_parser!(
            parse,
            INPUT_2,
            InputData(vec![Violet, Blue, Green, Yellow, Orange, Red])
        );
        assert_parser!(
            parse,
            INPUT_3,
            InputData(vec![Violet, Violet, Violet, Violet, Violet, Violet])
        );
    }

    #[test]
    fn test_part1() {
        assert_part!(parse, part1, INPUT_1, 11);
        assert_part!(parse, part1, INPUT_2, 30);
        assert_part!(parse, part1, INPUT_3, 35);
    }

    #[test]
    fn test_part2() {
        assert_part!(parse, part2, INPUT_4, 33);
        assert_part!(parse, part2, INPUT_5, 55);
        assert_part!(parse, part2, INPUT_6, 103);
    }
}
