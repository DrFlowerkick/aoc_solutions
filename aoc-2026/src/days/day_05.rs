//!day_05.rs

use anyhow::Result;
use std::{collections::HashSet, fmt::Write};

#[derive(Clone)]
enum Button<'a> {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> From<&'a str> for Button<'a> {
    fn from(value: &'a str) -> Self {
        let button = value.strip_prefix('[').unwrap();
        let button = button.strip_suffix(']').unwrap();
        match button {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            b if b.starts_with('*') => Button::Multiply(b[1..].parse().unwrap()),
            b if b.starts_with('/') => Button::Divide(b[1..].parse().unwrap()),
            b if b.contains("->") => {
                let (o, n) = b.split_once("->").unwrap();
                Button::Replace(o, n)
            }
            b => Button::Append(b.parse().unwrap()),
        }
    }
}

impl<'a> Button<'a> {
    fn apply(&self, value: u64, with_max_four_digits: bool) -> u64 {
        let new_value = match self {
            Button::Append(app) => {
                if value == 0 {
                    *app
                } else {
                    value * 10 + *app
                }
            }
            Button::Multiply(fac) => value * *fac,
            Button::Divide(div) => value / *div,
            Button::Replace(o, n) => {
                let mut value_str = String::new();
                write!(&mut value_str, "{}", value).unwrap();
                value_str.replace(o, n).parse().unwrap()
            }
            Button::Octal => {
                let mut value_str = String::new();
                write!(&mut value_str, "{:o}", value).unwrap();
                value_str.parse().unwrap()
            }
            Button::Backspace => value / 10,
        };
        if with_max_four_digits && new_value > 9999 {
            value
        } else {
            new_value
        }
    }
}

struct ChallengeInput<'a> {
    buttons: Vec<Button<'a>>,
}

impl<'a> From<&'a str> for ChallengeInput<'a> {
    fn from(value: &'a str) -> Self {
        ChallengeInput {
            buttons: value.split_whitespace().map(Button::from).collect(),
        }
    }
}

impl<'a> ChallengeInput<'a> {
    fn solution_part_1(&'a self) -> u64 {
        let mut values: HashSet<u64> = HashSet::new();
        let mut combination: Vec<&'a Button> = Vec::new();
        self.try_all_combinations_of_three(&mut combination, &mut values);
        values.iter().sum()
    }
    fn try_all_combinations_of_three(
        &'a self,
        combination: &mut Vec<&Button<'a>>,
        values: &mut HashSet<u64>,
    ) {
        if combination.len() == 3 {
            return;
        }
        for button in self.buttons.iter() {
            combination.push(button);
            let value = ChallengeInput::calc_value_of_combination(combination, false);
            values.insert(value);
            self.try_all_combinations_of_three(combination, values);
            combination.pop();
        }
    }
    fn solution_part_2(&'a self) -> u64 {
        let mut values: HashSet<u64> = HashSet::new();
        let mut combination: Vec<&'a Button> = Vec::new();
        self.try_all_combinations(&mut combination, &mut values);
        values.iter().sum()
    }
    fn try_all_combinations(
        &'a self,
        combination: &mut Vec<&Button<'a>>,
        values: &mut HashSet<u64>,
    ) {
        let value = ChallengeInput::calc_value_of_combination(combination, true);
        if values.insert(value) {
            for button in self.buttons.iter() {
                combination.push(button);
                self.try_all_combinations(combination, values);
                combination.pop();
            }
        }
    }
    fn calc_value_of_combination(
        combination: &mut Vec<&Button<'a>>,
        with_max_four_digits: bool,
    ) -> u64 {
        let mut value = 0;
        for b in combination.iter() {
            value = b.apply(value, with_max_four_digits);
        }
        value
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_05.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_05 part 1: {result_part1}");
    assert_eq!(result_part1, 14_771);

    let result_part2 = challenge.solution_part_2();
    println!("result day_05 part 2: {result_part2}");
    assert_eq!(result_part2, 43_203_833);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_05() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_05_example.txt");
        let example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_05 part 1: {result_part1}");
        assert_eq!(result_part1, 4_268);

        let result_part2 = example.solution_part_2();
        println!("result day_05 part 2: {result_part2}");
        assert_eq!(result_part2, 35_332_647);

        Ok(())
    }
}
