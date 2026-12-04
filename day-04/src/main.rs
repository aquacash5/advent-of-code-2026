use itertools::{Itertools, repeat_n};
use rayon::prelude::*;
#[allow(clippy::wildcard_imports)]
use utils::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, PartialEq)]
struct InputData(Vec<Vec<Option<Color>>>);

fn parse(input: &str) -> ParseResult<'_, InputData> {
    use nom::{
        Parser,
        branch::alt,
        bytes::complete::tag,
        character::complete::line_ending,
        combinator::map,
        multi::{many1, separated_list1},
    };
    //roygbv
    let red = map(tag("r"), |_| Some(Color::Red));
    let orange = map(tag("o"), |_| Some(Color::Orange));
    let yellow = map(tag("y"), |_| Some(Color::Yellow));
    let green = map(tag("g"), |_| Some(Color::Green));
    let blue = map(tag("b"), |_| Some(Color::Blue));
    let violet = map(tag("v"), |_| Some(Color::Violet));
    let unknown = map(tag("?"), |_| None);
    let color = alt((red, orange, yellow, green, blue, violet, unknown));

    let rows = many1(color);

    map(separated_list1(line_ending, rows), InputData).parse(input)
}

#[allow(clippy::unnecessary_wraps)]
fn part1(input: &InputData) -> AocResult<usize> {
    Ok(input
        .0
        .iter()
        .map(|t| (t, t.iter().filter_map(|t| *t).unique().collect_vec()))
        .filter_map(|(map, items)| {
            if map.iter().all(|o| o.is_none()) {
                return Some(vec![Color::Red]);
            }
            (1..=map.len())
                .flat_map(|size| repeat_n(items.iter().copied(), size).multi_cartesian_product())
                .find(|template| {
                    template
                        .iter()
                        .cycle()
                        .zip(map.iter())
                        .all(|(r, l)| *r == l.unwrap_or(*r))
                })
        })
        .map(|t| t.len())
        .sum())
}

#[allow(clippy::unnecessary_wraps)]
fn part2(input: &InputData) -> AocResult<usize> {
    let single = input.0.iter().flatten().collect_vec();
    let all_colors = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];
    Ok((1..=single.len())
        .flat_map(|size| repeat_n(all_colors.into_iter(), size).multi_cartesian_product())
        .par_bridge()
        .find_first(|template| {
            template
                .iter()
                .cycle()
                .zip(single.iter())
                .all(|(r, l)| *r == l.unwrap_or(*r))
        })
        .iter()
        .len())
}

aoc_main!(parse, part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn test_parser() {
        use Color::*;

        assert_parser!(
            parse,
            INPUT,
            InputData(vec![
                vec![
                    Some(Red),
                    Some(Green),
                    Some(Blue),
                    Some(Red),
                    Some(Green),
                    Some(Blue),
                    Some(Red),
                    Some(Green),
                    Some(Blue),
                    Some(Red)
                ],
                vec![None, Some(Red), Some(Violet)],
                vec![
                    Some(Orange),
                    None,
                    None,
                    Some(Violet),
                    None,
                    None,
                    None,
                    Some(Yellow)
                ],
                vec![
                    None,
                    None,
                    Some(Blue),
                    Some(Green),
                    None,
                    Some(Violet),
                    None,
                    None
                ],
                vec![None, None, Some(Blue), None, None, None, None, None],
                vec![None, None, None]
            ])
        );
    }

    #[test]
    fn test_part1() {
        assert_part!(parse, part1, INPUT, 16);
    }

    #[test]
    fn test_part2() {
        assert_part!(parse, part2, INPUT, 16);
    }
}
