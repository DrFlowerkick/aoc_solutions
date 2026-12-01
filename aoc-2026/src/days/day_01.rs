//!day_01.rs

use anyhow::Result;
use std::collections::HashMap;

struct ChallengeInput {
    ids: Vec<u64>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            ids: value.lines().map(|n| n.parse().unwrap()).collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1_and_2(&self) -> (u64, u64) {
        let mut collect: HashMap<u64, u64> = HashMap::new();
        for id in self.ids.iter() {
            collect.entry(*id).and_modify(|v| *v += 1).or_insert(1);
        }
        let mut sorted: Vec<(u64, u64)> = collect.into_iter().collect();
        sorted.sort_by_key(|(_, c)| *c);
        (
            sorted.iter().rev().take(3).map(|(v, _)| *v).product(),
            sorted.iter().take(3).map(|(v, _)| *v).product(),
        )
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_01.txt");
    let challenge = ChallengeInput::from(input);

    let (result_part1, result_part2) = challenge.solution_part_1_and_2();
    println!("result day_01 part 1: {result_part1}");
    assert_eq!(result_part1, 206_750_750);

    println!("result day_01 part 2: {result_part2}");
    assert_eq!(result_part2, 25145320);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_01() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_01_example.txt");
        let example = ChallengeInput::from(input);

        let (result_part1, result_part2) = example.solution_part_1_and_2();
        println!("result day_01 part 1: {result_part1}");
        assert_eq!(result_part1, 186_276);

        println!("result day_01 part 2: {result_part2}");
        assert_eq!(result_part2, 193050);

        Ok(())
    }
}
