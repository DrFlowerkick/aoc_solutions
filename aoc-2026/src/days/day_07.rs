//!day_07.rs

use anyhow::Result;
use my_lib::my_algo_collection::linear_equation_solver::{
    Equation, Error, Interner, ToEquation, solve_for,
};
use std::fmt::Write;

// The three kinds of input lines.
#[derive(Debug, PartialEq)]
pub enum Rule {
    /// `A is at 10,20`
    At { loc: String, x: i64, y: i64 },
    /// `B is +3,-4 from A`
    Rel {
        loc: String,
        dx: i64,
        dy: i64,
        base: String,
    },
    /// `M is between A and C`
    Between { loc: String, a: String, b: String },
}

/// Parses `"12,-5"` (also `"+12,-5"`) into a pair of integers.
fn parse_pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').expect("unsupported format");
    // `i64::from_str` accepts a leading '+', so "+17" works as well.
    (
        a.parse().expect("parse error"),
        b.parse().expect("parse error"),
    )
}

/// Parses one input line by splitting on whitespace and matching the shape.
impl From<&str> for Rule {
    fn from(value: &str) -> Self {
        let t: Vec<&str> = value.split_whitespace().collect();
        match t.as_slice() {
            [loc, "is", "at", xy] => {
                let (x, y) = parse_pair(xy);
                Rule::At {
                    loc: loc.to_string(),
                    x,
                    y,
                }
            }
            [loc, "is", rel, "from", base] => {
                let (dx, dy) = parse_pair(rel);
                Rule::Rel {
                    loc: loc.to_string(),
                    dx,
                    dy,
                    base: base.to_string(),
                }
            }
            [loc, "is", "between", a, "and", b] => Rule::Between {
                loc: loc.to_string(),
                a: a.to_string(),
                b: b.to_string(),
            },
            _ => panic!("unexpected format"),
        }
    }
}

impl ToEquation<2> for Rule {
    fn to_equation(&self, ids: &mut Interner) -> Equation<2> {
        match self {
            // loc = (x, y)
            Rule::At { loc, x, y } => Equation {
                terms: vec![(ids.id(loc), 1)],
                coord: [i128::from(*x), i128::from(*y)],
            },
            // loc - base = (dx, dy)
            Rule::Rel { loc, dx, dy, base } => Equation {
                terms: vec![(ids.id(loc), 1), (ids.id(base), -1)],
                coord: [i128::from(*dx), i128::from(*dy)],
            },
            // 2*loc - a - b = 0   (loc is exactly halfway between a and b)
            Rule::Between { loc, a, b } => Equation {
                terms: vec![(ids.id(loc), 2), (ids.id(a), -1), (ids.id(b), -1)],
                coord: [0, 0],
            },
        }
    }
}

struct ChallengeInput {
    rules: Vec<Rule>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            rules: value.lines().map(Rule::from).collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> String {
        let shovel = self.solve_equations_for_target("SHOVEL").unwrap();
        let mut out = String::new();
        write!(&mut out, "{},{}", shovel[0], shovel[1]).unwrap();
        out
    }
    fn solution_part_2(&self) -> String {
        let barrel = self.solve_equations_for_target("X").unwrap();
        let mut out = String::new();
        write!(&mut out, "{},{}", barrel[0], barrel[1]).unwrap();
        out
    }
    fn solve_equations_for_target(&self, target: &str) -> Result<[i128; 2], Error> {
        let mut ids = Interner::default();
        let equations: Vec<_> = self.rules.iter().map(|r| r.to_equation(&mut ids)).collect();
        solve_for(&equations, &ids, target)
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_07.txt");
    let challenge = ChallengeInput::from(input);
    let result_part1 = challenge.solution_part_1();
    println!("result day_07 part 1: {result_part1}");
    assert_eq!(result_part1, "17147,16737");

    let result_part2 = challenge.solution_part_2();
    println!("result day_07 part 2: {result_part2}");
    assert_eq!(result_part2, "17124,14708");

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_07() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_07_example.txt");
        let example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_07 part 1: {result_part1}");
        assert_eq!(result_part1, "10185,13797");

        Ok(())
    }
}
