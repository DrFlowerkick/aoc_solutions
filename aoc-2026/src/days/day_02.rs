//!day_02.rs

use std::ops::Sub;

use anyhow::Result;

#[derive(Clone, Copy)]
enum Color {
    Red = 0_isize,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("unexpected color char"),
        }
    }
}

impl Sub for Color {
    type Output = isize;

    fn sub(self, rhs: Self) -> Self::Output {
        let sub = self as isize - rhs as isize;
        if sub <= 0 { sub + 6 } else { sub }
    }
}

struct ChallengeInput {
    colors: Vec<Color>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            colors: value.chars().map(Color::from).collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> isize {
        self.colors[0] - Color::Red
            + self.colors[1..]
                .iter()
                .zip(self.colors.iter())
                .map(|(c_1, c_2)| *c_1 - *c_2)
                .sum::<isize>()
    }
    fn solution_part_2(&mut self) -> isize {
        self.colors
            .sort_by_key(|a| std::cmp::Reverse(*a - Color::Red));
        self.solution_part_1()
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_02.txt");
    let mut challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_02 part 1: {result_part1}");
    assert_eq!(result_part1, 3_400);

    let result_part2 = challenge.solution_part_2();
    println!("result day_02 part 2: {result_part2}");
    assert_eq!(result_part2, 5_599);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_02_part_1() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_02_example_part_1.txt");

        let solutions_part_1 = [16, 11, 30, 35];

        for (solution, example) in solutions_part_1
            .into_iter()
            .zip(input.lines().map(ChallengeInput::from))
        {
            let result_part1 = example.solution_part_1();
            println!("result day_02 part 1: {result_part1}");
            assert_eq!(result_part1, solution);
        }

        Ok(())
    }
    #[test]
    fn test_example_day_02() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_02_example_part_2.txt");

        let solutions_part_2 = [32, 33, 55, 103];

        for (solution, mut example) in solutions_part_2
            .into_iter()
            .zip(input.lines().map(ChallengeInput::from))
        {
            let result_part2 = example.solution_part_2();
            println!("result day_02 part 2: {result_part2}");
            assert_eq!(result_part2, solution);
        }

        Ok(())
    }
}
