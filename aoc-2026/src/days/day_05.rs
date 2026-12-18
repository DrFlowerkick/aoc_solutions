//!day_05.rs

use anyhow::Result;
use std::collections::HashSet;

#[derive(Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let button = value.strip_prefix('[').unwrap();
        let button = button.strip_suffix(']').unwrap();
        match button {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            b if b.starts_with('*') => Button::Multiply(b[1..].parse().unwrap()),
            b if b.starts_with('/') => Button::Divide(b[1..].parse().unwrap()),
            b if b.contains("->") => {
                let (o, n) = b.split_once("->").unwrap();
                Button::Replace(o.parse().unwrap(), n.parse().unwrap())
            }
            b => Button::Append(b.parse().unwrap()),
        }
    }
}

impl Button {
    fn apply(&self, mut value: usize, with_max_four_digits: bool) -> usize {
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
            Button::Replace(from, to) => {
                let mut result = 0;
                let mut place = 1;
                loop {
                    let d = value % 10;
                    result += (if d == *from { *to } else { d }) * place;
                    place *= 10;
                    value /= 10;
                    if value == 0 {
                        break;
                    }
                }
                result
            }
            Button::Octal => {
                let mut result = 0;
                let mut place = 1;
                while value > 0 {
                    result += (value % 8) * place;
                    place *= 10;
                    value /= 8;
                }
                result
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

struct ChallengeInput {
    buttons: Vec<Button>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            buttons: value.split_whitespace().map(Button::from).collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> usize {
        let mut values: HashSet<usize> = HashSet::new();
        let mut combination: Vec<Button> = Vec::new();
        self.try_all_combinations_of_three(&mut combination, &mut values);
        values.iter().sum()
    }
    fn try_all_combinations_of_three(
        &self,
        combination: &mut Vec<Button>,
        values: &mut HashSet<usize>,
    ) {
        if combination.len() == 3 {
            return;
        }
        for button in self.buttons.iter() {
            combination.push(*button);
            let value = ChallengeInput::calc_value_of_combination(combination, false);
            values.insert(value);
            self.try_all_combinations_of_three(combination, values);
            combination.pop();
        }
    }
    fn solution_part_2(&self) -> usize {
        let mut values = vec![false; 10_000];
        let mut combination: Vec<Button> = Vec::new();
        self.try_all_combinations(&mut combination, &mut values);
        values
            .iter()
            .enumerate()
            .filter_map(|(i, seen)| seen.then_some(i))
            .sum()
    }
    fn try_all_combinations(&self, combination: &mut Vec<Button>, values: &mut Vec<bool>) {
        let value = ChallengeInput::calc_value_of_combination(combination, true);
        if !values[value] {
            values[value] = true;
            for button in self.buttons.iter() {
                combination.push(*button);
                self.try_all_combinations(combination, values);
                combination.pop();
            }
        }
    }
    fn calc_value_of_combination(combination: &[Button], with_max_four_digits: bool) -> usize {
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
