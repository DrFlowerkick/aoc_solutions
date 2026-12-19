//!day_11.rs

use std::collections::VecDeque;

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
        // instead of single number apply instructions to ranges. Since instructions
        // result in overlapping ranges, we merge below resulting ranges. We
        // add counts of overlapping ranges, since every resulting range may contain
        // inputs, which result in ID 2026.
        // initial range is full value range and count 1
        let mut ranges = vec![((i128::MIN, i128::MAX), 1)];
        for (action, condition) in self.instructions.iter() {
            // conditions may apply only to part of range. We split of ranges,
            // which do not comply to condition, collect them and add them to ranges.
            let mut splitted_ranges = Vec::new();
            for ((min, max), count) in ranges.iter_mut() {
                // split range may modify min and max, if only part of range complies
                // to condition.
                let (apply, split) = condition.split_range(min, max);
                if let Some(split) = split {
                    splitted_ranges.push((split, *count));
                }
                if apply {
                    let min_result = action.apply(*min);
                    let max_result = action.apply(*max);
                    *min = min_result.min(max_result);
                    *max = min_result.max(max_result);
                }
            }
            ranges.extend(splitted_ranges);

            // merge ranges and add counts of overlapping ranges
            let mut merged = Vec::new();
            for ((min, max), count) in ranges.iter() {
                let mut check_ranges = VecDeque::new();
                check_ranges.push_back(((*min, *max), *count));
                'outer: while let Some(((mut c_min, mut c_max), c_count)) = check_ranges.pop_front()
                {
                    for index in 0..merged.len() {
                        let ((m_min, m_max), m_count) = merged.get_mut(index).unwrap();
                        // no overlap, try next merged range
                        if c_max < *m_min || c_min > *m_max {
                            continue;
                        }
                        // split off range from check range above merged range and
                        // push it to check_ranges to check it against other merged ranges
                        if c_min <= *m_max && c_max > *m_max {
                            check_ranges.push_back(((*m_max + 1, c_max), c_count));
                            c_max = *m_max;
                        }
                        // split off range from check range below merged range and
                        // push it to check_ranges to check it against other merged ranges
                        if c_max >= *m_min && c_min < *m_min {
                            check_ranges.push_back(((c_min, *m_min - 1), c_count));
                            c_min = *m_min;
                        }
                        let mut front = None;
                        let mut back = None;
                        // split off not overlapping range from merged range below check range and
                        // push it to back to merged ranges (see below)
                        if c_min > *m_min {
                            front = Some(((*m_min, c_min - 1), *m_count));
                            *m_min = c_min;
                        }
                        // split off not overlapping range from merged range above check range and
                        // push it to back to merged ranges (see below)
                        if c_max < *m_max {
                            back = Some(((c_max + 1, *m_max), *m_count));
                            *m_max = c_max;
                        }
                        // add counts to completely overlapping range
                        *m_count += c_count;
                        // push not overlapping parts from merge range back to merged
                        merged.extend(front);
                        merged.extend(back);
                        // everything is merged, move on to next check range
                        continue 'outer;
                    }
                    // no overlap of check range -> push it to merged
                    merged.push(((c_min, c_max), c_count));
                }
            }
            ranges = merged;
        }
        ranges
            .iter()
            .find_map(|((min, max), count)| (*min <= 2026 && 2026 <= *max).then_some(*count))
            .unwrap()
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_11.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_11 part 1: {result_part1}");
    assert_eq!(result_part1, 27_248_337);

    let result_part2 = challenge.solution_part_2();
    println!("result day_11 part 2: {result_part2}");
    assert_eq!(result_part2, 207_873_533_846_238);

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

        Ok(())
    }
}
