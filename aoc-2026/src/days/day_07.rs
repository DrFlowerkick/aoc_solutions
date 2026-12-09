//!day_07.rs

use anyhow::Result;
use my_lib::my_geometry::my_point::Point;
use std::{
    collections::{HashMap, HashSet},
    fmt::{Display, Write},
};

#[derive(Clone, Hash, Eq, PartialEq, Debug)]
enum LocationInstruction {
    At(Point),
    From(String, Point),
    Between(String, String),
    FromMiddle(String, String),
}

impl From<&str> for LocationInstruction {
    fn from(value: &str) -> Self {
        if let Some(at_location) = value.strip_prefix("at ") {
            LocationInstruction::At(at_location.try_into().unwrap())
        } else if let Some((delta, source_location)) = value.split_once(" from ") {
            LocationInstruction::From(source_location.to_string(), delta.try_into().unwrap())
        } else if let Some(between_instruction) = value.strip_prefix("between ") {
            let (a, b) = between_instruction.split_once(" and ").unwrap();
            let x = a.min(b);
            let y = a.max(b);
            LocationInstruction::Between(x.to_string(), y.to_string())
        } else {
            panic!("unknown input");
        }
    }
}

impl Display for LocationInstruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LocationInstruction::At(pos) => write!(f, "at {},{}", pos.x, pos.y),
            LocationInstruction::From(source, delta) => {
                write!(f, "from {}: {},{}", source, delta.x, delta.y)
            }
            LocationInstruction::Between(a, b) => write!(f, "between {} and {}", a, b),
            LocationInstruction::FromMiddle(source, middle) => {
                write!(f, "from {} over middle {}", source, middle)
            }
        }
    }
}

impl LocationInstruction {
    fn replace_key(&mut self, old_key: &str, new_key: &str) {
        match self {
            LocationInstruction::From(source, _) => {
                if source == old_key {
                    *source = new_key.to_string();
                }
            }
            LocationInstruction::Between(a, b) => {
                if a == old_key {
                    *a = new_key.to_string();
                }
                if b == old_key {
                    *b = new_key.to_string();
                }
            }
            LocationInstruction::FromMiddle(source, middle) => {
                if source == old_key {
                    *source = new_key.to_string();
                }
                if middle == old_key {
                    *middle = new_key.to_string();
                }
            }
            _ => (),
        }
    }
    fn invert_from(&self, key: &str) -> Option<(String, Self)> {
        match self {
            LocationInstruction::From(source, delta) => {
                let delta = Point::new(-delta.x, -delta.y);
                Some((
                    source.clone(),
                    LocationInstruction::From(key.to_string(), delta),
                ))
            }
            _ => None,
        }
    }
    fn to_from_middle(&self, middle_key: &str, boundary_key: &str) -> Option<(String, Self)> {
        match self {
            LocationInstruction::Between(a, b) if *b == boundary_key => Some((
                b.clone(),
                LocationInstruction::FromMiddle(a.clone(), middle_key.to_string()),
            )),
            LocationInstruction::Between(a, b) if *a == boundary_key => Some((
                a.clone(),
                LocationInstruction::FromMiddle(b.clone(), middle_key.to_string()),
            )),
            _ => None,
        }
    }
}

struct ChallengeInput {
    instructions: HashMap<String, Vec<LocationInstruction>>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        let mut instructions: HashMap<String, Vec<LocationInstruction>> = HashMap::new();
        for (key, instruction) in value.lines().filter_map(|l| l.split_once(" is ")) {
            let instruction = LocationInstruction::from(instruction);
            instructions
                .entry(key.to_string())
                .and_modify(|i| i.push(instruction.clone()))
                .or_insert(vec![instruction]);
        }

        ChallengeInput { instructions }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> String {
        let mut key_positions: HashMap<String, Point> = HashMap::new();
        let mut seen: Vec<String> = Vec::new();
        let shovel = self
            .get_location(&"SHOVEL".to_string(), &mut seen, &mut key_positions)
            .unwrap();
        let mut out = String::new();
        write!(&mut out, "{},{}", shovel.x, shovel.y).unwrap();
        out
    }
    fn solution_part_2(&mut self) -> String {
        let mut key_positions: HashMap<String, Point> = HashMap::new();
        self.search_and_expand_form();
        self.search_and_expand_in_between();
        dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        self.print_info();
        //self.search_and_prune_identical_instructions();
        //dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        //self.print_info();
        self.insert_inverted_instructions();
        dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        self.print_info();
        //self.search_and_prune_identical_instructions();
        //dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        //self.print_info();
        //self.solve_all_solvable();
        //let mut seen: HashSet<(String, LocationInstruction)> = HashSet::new();
        let mut seen: Vec<String> = Vec::new();
        dbg!(key_positions.len());
        println!("first run for X");
        self.get_location(&"X".to_string(), &mut seen, &mut key_positions);
        seen.clear();
        dbg!(key_positions.len());
        println!("second run for X");
        self.get_location(&"X".to_string(), &mut seen, &mut key_positions);
        seen.clear();
        dbg!(key_positions.len());
        println!("third run for X");
        let x = self
            .get_location(&"X".to_string(), &mut seen, &mut key_positions)
            .unwrap();
        dbg!(key_positions.len());
        let mut out = String::new();
        write!(&mut out, "{},{}", x.x, x.y).unwrap();
        out
    }
    fn get_location(
        &self,
        key: &String,
        seen: &mut Vec<String>,
        key_positions: &mut HashMap<String, Point>,
    ) -> Option<Point> {
        if let Some(pos) = key_positions.get(key) {
            return Some(*pos);
        }
        if seen.contains(key) {
            // circle
            return None;
        }
        for _ in 0..seen.len() {
            print!("  ");
        }
        println!("{key}");
        seen.push(key.to_owned());
        if let Some(instructions) = self.instructions.get(key) {
            for instruction in instructions.iter() {
                if let Some(location) = self.apply_instruction(instruction, seen, key_positions) {
                    key_positions.insert(key.to_string(), location);
                    for _ in 0..seen.len() {
                        print!("  ");
                    }
                    println!("{key} is at {},{}", location.x, location.y);
                    seen.pop();
                    return Some(location);
                }
            }
            for _ in 0..seen.len() {
                print!("  ");
            }
            println!("{key}: not located");
            seen.pop();
            None
        } else {
            dbg!("key without instruction?!?!");
            seen.pop();
            None
        }
    }
    fn apply_instruction(
        &self,
        instruction: &LocationInstruction,
        seen: &mut Vec<String>,
        key_positions: &mut HashMap<String, Point>,
    ) -> Option<Point> {
        for _ in 0..((seen.len() - 1) * 2 + 1) {
            print!(" ");
        }
        println!("{instruction}");
        match instruction {
            LocationInstruction::At(loc) => Some(*loc),
            LocationInstruction::From(source, delta) => {
                let source = self.get_location(source, seen, key_positions)?;
                Some(delta.add(source))
            }
            LocationInstruction::Between(a, b) => {
                let a = self.get_location(a, seen, key_positions)?;
                let b = self.get_location(b, seen, key_positions)?;
                Some(Point::new((a.x + b.x) / 2, (a.y + b.y) / 2))
            }
            LocationInstruction::FromMiddle(source, middle) => {
                let source = self.get_location(source, seen, key_positions)?;
                let middle = self.get_location(middle, seen, key_positions)?;
                let delta = middle.subtract(source);
                Some(middle.add(delta))
            }
        }
    }
    fn print_info(&self) {
        let num_at = self
            .instructions
            .values()
            .flat_map(|i| i.iter())
            .filter(|i| matches!(i, LocationInstruction::At(_)))
            .count();
        let num_from = self
            .instructions
            .values()
            .flat_map(|i| i.iter())
            .filter(|i| matches!(i, LocationInstruction::From(_, _)))
            .count();
        let num_between = self
            .instructions
            .values()
            .flat_map(|i| i.iter())
            .filter(|i| matches!(i, LocationInstruction::Between(_, _)))
            .count();
        let num_middle = self
            .instructions
            .values()
            .flat_map(|i| i.iter())
            .filter(|i| matches!(i, LocationInstruction::FromMiddle(_, _)))
            .count();
        dbg!(num_at, num_from, num_between, num_middle);
    }
    fn search_and_prune_identical_instructions(&mut self) {
        loop {
            let mut instruction_to_key: HashMap<LocationInstruction, Vec<String>> = HashMap::new();
            for (key, instructions) in self.instructions.iter() {
                for instruction in instructions.iter() {
                    instruction_to_key
                        .entry(instruction.clone())
                        .and_modify(|v| v.push(key.clone()))
                        .or_insert(vec![key.clone()]);
                }
            }
            // if there are keys with identical instructions, merge them
            if let Some((_, keys)) = instruction_to_key.iter().find(|(_, k)| k.len() > 1) {
                assert_eq!(keys.len(), 2);
                let mut merged: HashSet<_> = self
                    .instructions
                    .get(&keys[0])
                    .unwrap()
                    .iter()
                    .cloned()
                    .collect();
                for instruction in self.instructions.remove(&keys[1]).unwrap().into_iter() {
                    merged.insert(instruction);
                }
                self.instructions
                    .entry(keys[0].clone())
                    .and_modify(|v| *v = merged.into_iter().collect());

                for instructions in self.instructions.values_mut() {
                    for instruction in instructions.iter_mut() {
                        instruction.replace_key(&keys[1], &keys[0]);
                    }
                    *instructions = instructions
                        .iter()
                        .collect::<HashSet<_>>()
                        .into_iter()
                        .cloned()
                        .collect();
                }
            } else {
                break;
            }
        }
    }
    fn search_and_expand_form(&mut self) {
        let all_from: Vec<_> = self
            .instructions
            .iter()
            .flat_map(|(key, instructions)| {
                instructions.iter().filter_map(|i| {
                    if let LocationInstruction::From(source, delta) = i {
                        Some((key.to_owned(), source.to_owned(), *delta))
                    } else {
                        None
                    }
                })
            })
            .collect();

        for (i, (k1, s1, d1)) in all_from.iter().enumerate() {
            for (k2, s2, d2) in all_from.iter().skip(i + 1) {
                // 1. identical key and delta
                if k1 == k2 && d1 == d2 {
                    let new_key = s1.to_owned();
                    let source = s2.to_owned();
                    let new_from = LocationInstruction::From(source.clone(), (0, 0).into());
                    self.insert_instruction(new_key, new_from);
                }
                // 2. identical source and delta
                if s1 == s2 && d1 == d2 {
                    let new_key = k1.to_owned();
                    let source = k2.to_owned();
                    let new_from = LocationInstruction::From(source.clone(), (0, 0).into());
                    self.insert_instruction(new_key, new_from);
                }
            }
        }
    }
    fn search_and_expand_in_between(&mut self) {
        let all_in_between: Vec<_> = self
            .instructions
            .iter()
            .flat_map(|(key, instructions)| {
                instructions.iter().filter_map(|i| {
                    if let LocationInstruction::Between(a, b) = i {
                        Some((key.to_owned(), a.to_owned(), b.to_owned()))
                    } else {
                        None
                    }
                })
            })
            .collect();
        for (i, (k1, a1, b1)) in all_in_between.iter().enumerate() {
            for (k2, a2, b2) in all_in_between.iter().skip(i + 1) {
                // 1. same key and a
                if k1 == k2 && a1 == a2 {
                    let new_key = b1.clone();
                    let source = b2.clone();
                    let new_from = LocationInstruction::From(source, (0, 0).into());
                    self.insert_instruction(new_key, new_from);
                }
                // 2. same key and b
                if k1 == k2 && b1 == b2 {
                    let new_key = a1.clone();
                    let source = a2.clone();
                    let new_from = LocationInstruction::From(source, (0, 0).into());
                    self.insert_instruction(new_key, new_from);
                }
                // 2. same a and b
                if a1 == a2 && b1 == b2 {
                    let new_key = k1.clone();
                    let source = k2.clone();
                    let new_from = LocationInstruction::From(source, (0, 0).into());
                    self.insert_instruction(new_key, new_from);
                }
            }
        }
    }
    fn insert_inverted_instructions(&mut self) {
        let current_instructions = self.instructions.clone();
        for (key, instructions) in current_instructions.iter() {
            for instruction in instructions.iter() {
                if let Some((new_key, inverted_from)) = instruction.invert_from(key) {
                    assert_ne!(key, &new_key);
                    self.insert_instruction(new_key, inverted_from);
                }
                if let LocationInstruction::Between(a, b) = instruction {
                    let (new_key, from_middle_a) = instruction.to_from_middle(key, a).unwrap();
                    assert_eq!(&new_key, a);
                    self.insert_instruction(new_key, from_middle_a);
                    let (new_key, from_middle_b) = instruction.to_from_middle(key, b).unwrap();
                    assert_eq!(&new_key, b);
                    self.insert_instruction(new_key, from_middle_b);
                }
            }
        }
    }
    fn insert_instruction(&mut self, key: String, instruction: LocationInstruction) {
        self.instructions
            .entry(key)
            .and_modify(|i| i.push(instruction.clone()))
            .or_insert(vec![instruction]);
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_07.txt");
    let mut challenge = ChallengeInput::from(input);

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
