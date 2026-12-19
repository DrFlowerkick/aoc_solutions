//!day_11.rs

//use std::collections::HashSet;
use anyhow::Result;

#[derive(Clone, Copy)]
enum Action {
    Add(i128),
    Sub(i128),
}

impl Action {
    fn apply(&self, acc: i128) -> i128 {
        match self {
            Action::Add(val) => acc.saturating_add(*val),
            Action::Sub(val) => val.saturating_sub(acc),
        }
    }
    fn get_val(&self) -> i128 {
        match self {
            Action::Add(val) => *val,
            Action::Sub(val) => *val,
        }
    }
    fn reverse_apply(&self, acc: i128) -> i128 {
        match self {
            Action::Add(val) => acc - *val,
            Action::Sub(val) => *val - acc,
        }
    }
}

#[derive(Clone, Copy)]
enum Condition {
    Greater(i128),
    Less(i128),
    None,
}

impl Condition {
    fn check(&self, acc: i128) -> bool {
        match self {
            Condition::Greater(min) => acc > *min,
            Condition::Less(max) => acc < *max,
            Condition::None => true,
        }
    }
    fn is_compare(&self) -> bool {
        !matches!(self, Condition::None)
    }
    fn split_range(&self, min: &mut i128, max: &mut i128) -> (bool, Option<(i128, i128)>) {
        match self {
            Condition::Greater(c_min) => {
                if *min > *c_min {
                    (true, None)
                } else if *max <= *c_min {
                    (false, None)
                } else {
                    let split = (*min, *c_min);
                    *min = c_min + 1;
                    (true, Some(split))
                }
            }
            Condition::Less(c_max) => {
                if *max < *c_max {
                    (true, None)
                } else if *min >= *c_max {
                    (false, None)
                } else {
                    let split = (*c_max, *max);
                    *max = c_max - 1;
                    (true, Some(split))
                }
            }
            Condition::None => (true, None),
        }
    }
}

struct ChallengeInput {
    instructions: Vec<(Action, Condition)>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            instructions: value
                .lines()
                .map(|line| {
                    let t: Vec<&str> = line.split_whitespace().collect();
                    match t.as_slice() {
                        ["acc", "=", "acc", "+", val] => {
                            (Action::Add(val.parse().unwrap()), Condition::None)
                        }
                        ["acc", "=", val, "-", "acc"] => {
                            (Action::Sub(val.parse().unwrap()), Condition::None)
                        }
                        ["acc", "=", "acc", "+", val, "if", "acc", ">", min] => (
                            Action::Add(val.parse().unwrap()),
                            Condition::Greater(min.parse().unwrap()),
                        ),
                        ["acc", "=", "acc", "+", val, "if", "acc", "<", max] => (
                            Action::Add(val.parse().unwrap()),
                            Condition::Less(max.parse().unwrap()),
                        ),
                        ["acc", "=", val, "-", "acc", "if", "acc", ">", min] => (
                            Action::Sub(val.parse().unwrap()),
                            Condition::Greater(min.parse().unwrap()),
                        ),
                        ["acc", "=", val, "-", "acc", "if", "acc", "<", max] => (
                            Action::Sub(val.parse().unwrap()),
                            Condition::Less(max.parse().unwrap()),
                        ),
                        unknown => panic!("unknown input: {:?}", unknown),
                    }
                })
                .collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> i128 {
        let mut acc = 2026;
        for (action, condition) in self.instructions.iter() {
            if condition.check(acc) {
                acc = action.apply(acc);
            }
        }
        acc
    }
    fn solution_part_2(&self) -> usize {
        self.reverse_instructions(self.instructions.len() - 1, 2026) //, &mut seen)
    }
    fn reverse_instructions(&self, index: usize, acc: i128) -> usize {
        let (action, condition) = self.instructions[index];
        let new_acc = action.reverse_apply(acc);
        if index == 0 {
            let mut out = 0;
            if condition.is_compare() {
                if condition.check(new_acc) {
                    out += 1;
                }
                if !condition.check(acc) {
                    out += 1;
                }
            } else {
                out += 1;
            }
            return out;
        }
        if condition.is_compare() {
            let mut out = 0;
            if condition.check(new_acc) {
                out += self.reverse_instructions(index - 1, new_acc);
            }
            if !condition.check(acc) {
                out += self.reverse_instructions(index - 1, acc);
            }
            out
        } else {
            self.reverse_instructions(index - 1, new_acc)
        }
    }
    fn solution_part_2_v02(&self) -> usize {
        let mut ranges = vec![(i128::MIN, i128::MAX)];
        for (action, condition) in self.instructions.iter() {
            let mut splitted_ranges = Vec::new();
            for (min, max) in ranges.iter_mut() {
                let (apply, split) = condition.split_range(min, max);
                if let Some(split) = split {
                    splitted_ranges.push(split);
                }
                if apply {
                    let min_result = action.apply(*min);
                    let max_result = action.apply(*max);
                    *min = min_result.min(max_result);
                    *max = min_result.max(max_result);
                }
            }
            ranges.extend(splitted_ranges);
            dbg!(&ranges);
        }
        ranges
            .iter()
            .filter(|(min, max)| *min <= 2026 && 2026 <= *max)
            .count()
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_11.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_11 part 1: {result_part1}");
    assert_eq!(result_part1, 27_248_337);

    let result_part2 = challenge.solution_part_2_v02();
    println!("result day_11 part 2: {result_part2}");
    //assert_eq!(result_part2, YYY);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_11() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_11_example.txt");
        let example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_11 part 1: {result_part1}");
        assert_eq!(result_part1, 3_545);

        let result_part2 = example.solution_part_2();
        println!("result day_11 part 2: {result_part2}");
        assert_eq!(result_part2, 40);

        let result_part2 = example.solution_part_2_v02();
        println!("result day_11 part 2: {result_part2}");
        assert_eq!(result_part2, 40);

        Ok(())
    }
}
