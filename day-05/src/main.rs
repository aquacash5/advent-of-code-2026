use std::collections::{HashSet, VecDeque};

use itertools::{Itertools, repeat_n};
#[allow(clippy::wildcard_imports)]
use utils::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

impl Operation {
    fn parse(input: &str) -> ParseResult<'_, Self> {
        use nom::{
            Parser,
            branch::alt,
            bytes::complete::tag,
            character::complete::{anychar, u8},
            combinator::map,
            sequence::{delimited, separated_pair},
        };

        let append = map(delimited(tag("["), u8, tag("]")), Self::Append);
        let multiply = map(delimited(tag("[*"), u8, tag("]")), Self::Multiply);
        let divide = map(delimited(tag("[/"), u8, tag("]")), Self::Divide);
        let replace = map(
            delimited(
                tag("["),
                separated_pair(anychar, tag("->"), anychar),
                tag("]"),
            ),
            |(from, to)| Self::Replace { from, to },
        );
        let octal = map(tag("[oct]"), |_| Self::Octal);
        let backspace = map(tag("[bksp]"), |_| Self::Backspace);

        alt((append, multiply, divide, replace, octal, backspace)).parse(input)
    }

    fn apply(&self, num: u64) -> u64 {
        match *self {
            Operation::Append(n) => (num * 10) + u64::from(n),
            Operation::Multiply(n) => num * u64::from(n),
            Operation::Divide(n) => num / u64::from(n),
            Operation::Replace { from, to } => format!("{num}")
                .replace(from, &to.to_string())
                .parse()
                .unwrap_or(0),
            Operation::Octal => format!("{num:o}").parse().unwrap_or(0),
            Operation::Backspace => num / 10,
        }
    }
}

#[derive(Debug, PartialEq)]
struct InputData(Vec<Operation>);

fn parse(input: &str) -> ParseResult<'_, InputData> {
    use nom::{Parser, bytes::complete::tag, combinator::map, multi::separated_list1};

    map(separated_list1(tag(" "), Operation::parse), InputData).parse(input)
}

#[allow(clippy::unnecessary_wraps)]
fn part1(input: &InputData) -> AocResult<u64> {
    Ok(repeat_n(&input.0, 3)
        .multi_cartesian_product()
        .map(|t| t.iter().fold(0_u64, |acc, cur| cur.apply(acc)))
        .unique()
        .sum())
}

#[allow(clippy::unnecessary_wraps)]
fn part2(input: &InputData) -> AocResult<u64> {
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut queue: VecDeque<u64> = VecDeque::from([0]);
    while let Some(num) = queue.pop_front() {
        for op in &input.0 {
            let new_num = op.apply(num);
            if new_num <= 9999 && seen.insert(new_num) {
                queue.push_back(new_num);
            }
        }
    }
    Ok(seen.iter().sum())
}

aoc_main!(parse, part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn test_parser() {
        use Operation::*;

        assert_parser!(
            parse,
            INPUT,
            InputData(vec![
                Append(9),
                Multiply(9),
                Divide(2),
                Replace { from: '1', to: '9' },
                Octal,
                Backspace
            ])
        );
    }

    #[test]
    fn test_part1() {
        assert_part!(parse, part1, INPUT, 4268);
    }

    #[test]
    fn test_part2() {
        assert_part!(parse, part2, INPUT, 35332647);
    }
}
