//!day_07.rs

use anyhow::Result;
use my_lib::my_geometry::my_point::Point;
use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
};

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
enum LocationInstruction<'a> {
    At(Point),
    From(&'a str, Point),
    Between(&'a str, &'a str),
    FromMiddle(&'a str, &'a str),
}

impl<'a> From<&'a str> for LocationInstruction<'a> {
    fn from(value: &'a str) -> Self {
        if let Some(at_location) = value.strip_prefix("at ") {
            LocationInstruction::At(at_location.try_into().unwrap())
        } else if let Some((delta, source_location)) = value.split_once(" from ") {
            LocationInstruction::From(source_location, delta.try_into().unwrap())
        } else if let Some(between_instruction) = value.strip_prefix("between ") {
            let (a, b) = between_instruction.split_once(" and ").unwrap();
            LocationInstruction::Between(a, b)
        } else {
            panic!("unknown input");
        }
    }
}

impl<'a> LocationInstruction<'a> {
    fn contains_key(&self, key: &str) -> bool {
        match self {
            LocationInstruction::At(_) => false,
            LocationInstruction::From(source, _) => *source == key,
            LocationInstruction::Between(a, b) => *a == key || *b == key,
            LocationInstruction::FromMiddle(source, middle) => *source == key || *middle == key,
        }
    }
    fn invert_from(&'a self, key: &'a str) -> Option<(&'a str, Self)> {
        match self {
            LocationInstruction::From(source, delta) => {
                let delta = Point::new(-delta.x, -delta.y);
                Some((*source, LocationInstruction::From(key, delta)))
            }
            _ => None,
        }
    }
    fn to_from_middle(&'a self, key: &'a str, boundary_key: &'a str) -> Option<(&'a str, Self)> {
        match self {
            LocationInstruction::Between(a, b) if *b == boundary_key => {
                Some((*b, LocationInstruction::FromMiddle(*a, key)))
            }
            LocationInstruction::Between(a, b) if *a == boundary_key => {
                Some((*a, LocationInstruction::FromMiddle(*b, key)))
            }
            _ => None,
        }
    }
}

struct ChallengeInput<'a> {
    instructions: HashMap<&'a str, Vec<LocationInstruction<'a>>>,
}

impl<'a> From<&'a str> for ChallengeInput<'a> {
    fn from(value: &'a str) -> Self {
        let mut instructions: HashMap<&'a str, Vec<LocationInstruction<'a>>> = HashMap::new();
        for (key, instruction) in value.lines().filter_map(|l| l.split_once(" is ")) {
            let instruction = LocationInstruction::from(instruction);
            instructions
                .entry(key)
                .and_modify(|i| i.push(instruction))
                .or_insert(vec![instruction]);
        }

        ChallengeInput { instructions }
    }
}

impl<'a> ChallengeInput<'a> {
    fn solution_part_1(&'a self) -> String {
        let mut seen_instructions: HashSet<(&'a str, LocationInstruction<'a>)> = HashSet::new();
        let shovel = self.get_location("SHOVEL", &mut seen_instructions).unwrap();
        let mut out = String::new();
        write!(&mut out, "{},{}", shovel.x, shovel.y).unwrap();
        out
    }
    fn solution_part_2(&'a self) -> String {
        let mut seen_instructions: HashSet<(&'a str, LocationInstruction<'a>)> = HashSet::new();
        let x = self.get_location("X", &mut seen_instructions).unwrap();
        let mut out = String::new();
        write!(&mut out, "{},{}", x.x, x.y).unwrap();
        out
    }
    fn get_location(
        &'a self,
        key: &'a str,
        seen_instructions: &mut HashSet<(&'a str, LocationInstruction<'a>)>,
    ) -> Option<Point> {
        if let Some(instructions) = self.instructions.get(key) {
            for instruction in instructions.iter() {
                if let Some(location) = self.apply_instruction(*instruction, seen_instructions) {
                    return Some(location);
                }
            }
            None
        } else {
            let inverted_instructions = self.get_inverted_instructions_for_key(key);
            dbg!(&inverted_instructions);
            for (_, instruction) in inverted_instructions {
                dbg!(key);
                dbg!(&instruction);
                if seen_instructions.insert((key, instruction))
                    && let Some(location) = self.apply_instruction(instruction, seen_instructions)
                {
                    return Some(location);
                }
            }
            None
        }
    }
    fn apply_instruction(
        &'a self,
        instruction: LocationInstruction<'a>,
        seen_instructions: &mut HashSet<(&'a str, LocationInstruction<'a>)>,
    ) -> Option<Point> {
        match instruction {
            LocationInstruction::At(loc) => Some(loc),
            LocationInstruction::From(source, delta) => {
                let source = self.get_location(source, seen_instructions)?;
                Some(delta.add(source))
            }
            LocationInstruction::Between(a, b) => {
                let a = self.get_location(a, seen_instructions)?;
                let b = self.get_location(b, seen_instructions)?;
                Some(Point::new((a.x + b.x) / 2, (a.y + b.y) / 2))
            }
            LocationInstruction::FromMiddle(source, middle) => {
                let source = self.get_location(source, seen_instructions)?;
                let middle = self.get_location(middle, seen_instructions)?;
                let delta = middle.subtract(source);
                Some(middle.add(delta))
            }
        }
    }
    fn get_inverted_instructions_for_key(
        &'a self,
        target_key: &'a str,
    ) -> Vec<(&'a str, LocationInstruction<'a>)> {
        self.instructions
            .iter()
            .flat_map(|(k, v)| v.iter().map(move |i| (k, i)))
            .filter(|(_, i)| i.contains_key(target_key))
            .filter_map(|(key, instruction)| match instruction {
                LocationInstruction::From(_, _) => instruction.invert_from(key),
                LocationInstruction::Between(_, _) => instruction.to_from_middle(key, target_key),
                _ => None,
            })
            .collect()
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
    //assert_eq!(result_part2, YYY);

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
