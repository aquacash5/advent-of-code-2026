use itertools::Itertools;

#[allow(clippy::wildcard_imports)]
use utils::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn compatible(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Unknown, _) | (_, Self::Unknown) => true,
            _ => self == other,
        }
    }
}

#[derive(Debug, PartialEq)]
struct InputData(Vec<Vec<Color>>);

fn shortest_repeat(input: &[Color]) -> Vec<Color> {
    (1..)
        .into_iter()
        .find_map(|size| {
            let mut mask = vec![Color::Unknown; size];
            for (i, c) in (0..size).cycle().zip(input.iter()) {
                if *c == Color::Unknown {
                    continue;
                }
                if !c.compatible(&mask[i]) {
                    return None;
                }
                mask[i] = *c;
            }
            Some(mask)
        })
        .unwrap()
}

fn parse(input: &str) -> ParseResult<'_, InputData> {
    use nom::{
        Parser,
        branch::alt,
        bytes::complete::tag,
        character::complete::line_ending,
        combinator::map,
        multi::{many1, separated_list1},
    };

    let red = map(tag("r"), |_| Color::Red);
    let orange = map(tag("o"), |_| Color::Orange);
    let yellow = map(tag("y"), |_| Color::Yellow);
    let green = map(tag("g"), |_| Color::Green);
    let blue = map(tag("b"), |_| Color::Blue);
    let violet = map(tag("v"), |_| Color::Violet);
    let unknown = map(tag("?"), |_| Color::Unknown);
    let color = alt((red, orange, yellow, green, blue, violet, unknown));

    let rows = many1(color);

    map(separated_list1(line_ending, rows), InputData).parse(input)
}

#[allow(clippy::unnecessary_wraps)]
fn part1(input: &InputData) -> AocResult<usize> {
    Ok(input
        .0
        .iter()
        .map(|colors| shortest_repeat(colors))
        .map(|t| t.len())
        .sum())
}

#[allow(clippy::unnecessary_wraps)]
fn part2(input: &InputData) -> AocResult<usize> {
    let single = input.0.iter().flatten().copied().collect_vec();
    Ok(shortest_repeat(&single).len())
}

aoc_main!(parse, part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
    const INPUT_2: &str = "rro??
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
?r??v?r
";

    #[test]
    fn test_parser() {
        use Color::*;

        assert_parser!(
            parse,
            INPUT_1,
            InputData(vec![
                vec![Red, Green, Blue, Red, Green, Blue, Red, Green, Blue, Red],
                vec![Unknown, Red, Violet],
                vec![
                    Orange, Unknown, Unknown, Violet, Unknown, Unknown, Unknown, Yellow
                ],
                vec![
                    Unknown, Unknown, Blue, Green, Unknown, Violet, Unknown, Unknown
                ],
                vec![
                    Unknown, Unknown, Blue, Unknown, Unknown, Unknown, Unknown, Unknown
                ],
                vec![Unknown, Unknown, Unknown]
            ])
        );
    }

    #[test]
    fn test_part1() {
        assert_part!(parse, part1, INPUT_1, 16);
    }

    #[test]
    fn test_part2() {
        assert_part!(parse, part2, INPUT_2, 16);
    }
}
