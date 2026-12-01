use itertools::Itertools;
#[allow(clippy::wildcard_imports)]
use utils::*;

#[derive(Debug, PartialEq)]
struct InputData(Vec<u64>);

fn parse(input: &str) -> ParseResult<'_, InputData> {
    use nom::{
        Parser,
        character::complete::{line_ending, u64},
        combinator::map,
        multi::separated_list1,
    };

    map(separated_list1(line_ending, u64), InputData).parse(input)
}

#[allow(clippy::unnecessary_wraps)]
fn part1(input: &InputData) -> AocResult<u64> {
    Ok(input
        .0
        .iter()
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .rev()
        .take(3)
        .map(|(id, _)| *id)
        .product())
}

#[allow(clippy::unnecessary_wraps)]
fn part2(input: &InputData) -> AocResult<u64> {
    Ok(input
        .0
        .iter()
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .take(3)
        .map(|(id, _)| *id)
        .product())
}

aoc_main!(parse, part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_parser() {
        assert_parser!(
            parse,
            INPUT,
            InputData(vec![
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
            ])
        );
    }

    #[test]
    fn test_part1() {
        assert_part!(parse, part1, INPUT, 186276);
    }

    #[test]
    fn test_part2() {
        assert_part!(parse, part2, INPUT, 193050);
    }
}
