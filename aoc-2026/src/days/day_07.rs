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
    fn replace_key(&self, old_key: &str, new_key: &str) -> Option<LocationInstruction> {
        match self {
            LocationInstruction::At(_) => (),
            LocationInstruction::From(source, delta) => {
                if delta.x == 0 && delta.y == 0 {
                    return None;
                }
                if source == old_key {
                    return Some(LocationInstruction::From(new_key.to_string(), *delta));
                }
            }
            LocationInstruction::Between(a, b) => {
                if a == old_key {
                    let x = new_key.min(b);
                    let y = new_key.max(b);
                    return Some(LocationInstruction::Between(x.to_string(), y.to_string()));
                }
                if b == old_key {
                    let x = new_key.min(a);
                    let y = new_key.max(a);
                    return Some(LocationInstruction::Between(x.to_string(), y.to_string()));
                }
            }
            LocationInstruction::FromMiddle(source, middle) => {
                if source == old_key {
                    return Some(LocationInstruction::FromMiddle(
                        new_key.to_string(),
                        middle.clone(),
                    ));
                }
                if middle == old_key {
                    return Some(LocationInstruction::FromMiddle(
                        source.clone(),
                        new_key.to_string(),
                    ));
                }
            }
        }
        Some(self.clone())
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
    instructions: HashMap<String, HashSet<LocationInstruction>>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        let mut instructions: HashMap<String, HashSet<LocationInstruction>> = HashMap::new();
        for (key, instruction) in value.lines().filter_map(|l| l.split_once(" is ")) {
            let instruction = LocationInstruction::from(instruction);
            instructions
                .entry(key.to_string())
                .and_modify(|i| {
                    i.insert(instruction.clone());
                })
                .or_insert(vec![instruction].into_iter().collect());
        }

        ChallengeInput { instructions }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self, key_positions: &mut HashMap<String, Point>) -> String {
        //let mut key_positions: HashMap<String, Point> = HashMap::new();
        let mut seen: Vec<String> = Vec::new();
        let mut seen_key: HashSet<String> = HashSet::new();
        let shovel = self
            .get_location(
                &"SHOVEL".to_string(),
                &mut seen,
                key_positions,
                &mut seen_key,
            )
            .unwrap();
        let mut out = String::new();
        write!(&mut out, "{},{}", shovel.x, shovel.y).unwrap();
        out
    }
    fn solution_part_2(&mut self, key_positions: &mut HashMap<String, Point>) -> String {
        //let mut original_keys: Vec<String> = self.instructions.keys().cloned().collect();
        //original_keys.sort();
        //let mut key_positions: HashMap<String, Point> = HashMap::new();
        dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        self.print_info();
        self.insert_inverted_instructions();
        self.combine_from_instructions();
        self.search_in_between_with_from();
        self.print_info();
        dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        dbg!(key_positions.len());
        self.search_and_expand_from(key_positions);
        self.search_and_expand_in_between(key_positions);
        dbg!(key_positions.len());
        self.search_and_prune_identical_instructions();
        self.search_in_between_with_from();
        dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        self.search_and_expand_from(key_positions);
        self.search_and_expand_in_between(key_positions);
        dbg!(key_positions.len());
        self.search_and_prune_identical_instructions();
        self.search_in_between_with_from();
        dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        self.search_and_expand_from(key_positions);
        self.search_and_expand_in_between(key_positions);
        dbg!(key_positions.len());
        self.print_info();
        self.search_and_prune_identical_instructions();
        self.search_in_between_with_from();
        dbg!(self.instructions.values().flat_map(|i| i.iter()).count());
        self.print_info();
        let mut seen: Vec<String> = Vec::new();
        let mut seen_key: HashSet<String> = HashSet::new();
        let x = self.get_location(&"X".to_string(), &mut seen, key_positions, &mut seen_key);
        dbg!(key_positions.len());
        if x.is_none() {
            let mut seen_key: Vec<String> = seen_key.into_iter().collect();
            seen_key.sort();
            for (key, instructions) in seen_key
                .iter()
                .filter_map(|k| self.instructions.get(k).map(|i| (k, i)))
            {
                for instruction in instructions.iter() {
                    if let LocationInstruction::At(pos) = instruction {
                        println!("{key} is at {},{}", pos.x, pos.y);
                    }
                    if let LocationInstruction::From(source, delta) = instruction {
                        let s_pos = key_positions.get(source).and_then(|v| {
                            let mut value = String::new();
                            write!(value, "{source}: {},{}", v.x, v.y).unwrap();
                            Some(value)
                        });
                        let k_pos = key_positions.get(key).and_then(|v| {
                            let mut value = String::new();
                            write!(value, "{key}: {},{}", v.x, v.y).unwrap();
                            Some(value)
                        });
                        println!(
                            "{} is {},{} from {}",
                            k_pos.unwrap_or(key.to_owned()),
                            delta.x,
                            delta.y,
                            s_pos.unwrap_or(source.to_owned())
                        );
                    }
                    if let LocationInstruction::Between(a, b) = instruction {
                        let a_pos = key_positions.get(a).and_then(|v| {
                            let mut value = String::new();
                            write!(value, "{a}: {},{}", v.x, v.y).unwrap();
                            Some(value)
                        });
                        let b_pos = key_positions.get(b).and_then(|v| {
                            let mut value = String::new();
                            write!(value, "{b}: {},{}", v.x, v.y).unwrap();
                            Some(value)
                        });
                        let k_pos = key_positions.get(key).and_then(|v| {
                            let mut value = String::new();
                            write!(value, "{key}: {},{}", v.x, v.y).unwrap();
                            Some(value)
                        });
                        println!(
                            "{} is between {} and {}",
                            k_pos.unwrap_or(key.to_owned()),
                            a_pos.unwrap_or(a.to_owned()),
                            b_pos.unwrap_or(b.to_owned())
                        );
                    }
                }
            }
        }
        let x = x.unwrap();
        let mut out = String::new();
        write!(&mut out, "{},{}", x.x, x.y).unwrap();
        out
    }
    fn get_location(
        &self,
        key: &String,
        seen: &mut Vec<String>,
        key_positions: &mut HashMap<String, Point>,
        seen_key: &mut HashSet<String>,
    ) -> Option<Point> {
        seen_key.insert(key.to_owned());
        if let Some(pos) = key_positions.get(key) {
            return Some(*pos);
        }
        if seen.contains(key) {
            // circle
            return None;
        }
        seen.push(key.to_owned());
        if let Some(instructions) = self.instructions.get(key) {
            for instruction in instructions.iter() {
                if let Some(location) =
                    self.apply_instruction(instruction, seen, key_positions, seen_key)
                {
                    key_positions.insert(key.to_string(), location);
                    seen.pop();
                    return Some(location);
                }
            }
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
        seen_key: &mut HashSet<String>,
    ) -> Option<Point> {
        /*for _ in 0..((seen.len() - 1) * 2 + 1) {
            print!(" ");
        }
        println!("{instruction}");*/
        match instruction {
            LocationInstruction::At(loc) => Some(*loc),
            LocationInstruction::From(source, delta) => {
                let source = self.get_location(source, seen, key_positions, seen_key)?;
                Some(delta.add(source))
            }
            LocationInstruction::Between(a, b) => {
                let a = self.get_location(a, seen, key_positions, seen_key)?;
                let b = self.get_location(b, seen, key_positions, seen_key)?;
                Some(Point::new((a.x + b.x) / 2, (a.y + b.y) / 2))
            }
            LocationInstruction::FromMiddle(source, middle) => {
                let source = self.get_location(source, seen, key_positions, seen_key)?;
                let middle = self.get_location(middle, seen, key_positions, seen_key)?;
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
                for remove_key in keys.iter().skip(1) {
                    for instruction in self.instructions.remove(remove_key).unwrap().into_iter() {
                        self.instructions
                            .get_mut(&keys[0])
                            .unwrap()
                            .insert(instruction);
                    }

                    for instructions in self.instructions.values_mut() {
                        *instructions = instructions
                            .iter()
                            .filter_map(|i| i.replace_key(remove_key, &keys[0]))
                            .collect();
                    }
                }
            } else {
                break;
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
    fn combine_from_instructions(&mut self) {
        let mut seen: HashSet<(String, String)> = HashSet::new();
        'outer: loop {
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
                    if s2 == k1 && s1 != k2 && seen.insert((s2.clone(), k1.clone())) {
                        let new_from = LocationInstruction::From(s1.clone(), d1.add(*d2));
                        self.insert_instruction(k2.clone(), new_from);
                        continue 'outer;
                    }
                    if s1 == k2 && s2 != k1 && seen.insert((s1.clone(), k2.clone())) {
                        let new_from = LocationInstruction::From(s2.clone(), d1.add(*d2));
                        self.insert_instruction(k1.clone(), new_from);
                        continue 'outer;
                    }
                }
            }

            break;
        }
    }
    fn search_and_expand_from(&mut self, key_positions: &mut HashMap<String, Point>) {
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
                let mut seen: Vec<String> = Vec::new();
                let mut seen_key: HashSet<String> = HashSet::new();
                let k1_pos = self.get_location(k1, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let k2_pos = self.get_location(k2, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let s1_pos = self.get_location(s1, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let s2_pos = self.get_location(s2, &mut seen, key_positions, &mut seen_key);
                seen.clear();

                // 1. identical key and delta -> sources have identical values
                if k1 == k2 && d1 == d2 {
                    if let Some(pos) = s1_pos {
                        key_positions.insert(s2.clone(), pos);
                    } else if let Some(pos) = s2_pos {
                        key_positions.insert(s1.clone(), pos);
                    } else if s1 != s2 {
                        self.insert_same_pos_keys(s1, s2);
                    }
                }
                // 2. identical source and delta -> keys have identical value
                if s1 == s2 && d1 == d2 {
                    if let Some(pos) = k1_pos {
                        key_positions.insert(k2.clone(), pos);
                    } else if let Some(pos) = k2_pos {
                        key_positions.insert(k1.clone(), pos);
                    } else if k1 != k2 {
                        self.insert_same_pos_keys(k1, k2);
                    }
                }
            }
        }
    }
    fn search_in_between_with_from(&mut self) {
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
        for (key, a, b) in all_in_between.iter() {
            // check if a and b have each a from instruction with inverse delta
            if let Some(a_instructions) = self.instructions.get(a).cloned()
                && let Some(b_instructions) = self.instructions.get(b).cloned()
            {
                for a_instruction in a_instructions.iter() {
                    for b_instruction in b_instructions.iter() {
                        match (a_instruction, b_instruction) {
                            (
                                LocationInstruction::From(a_source, a_delta),
                                LocationInstruction::From(b_source, b_delta),
                            ) if a_delta.add(*b_delta) == (0, 0).into() => {
                                dbg!("found new in between");
                                if a_source == b_source {
                                    // key == a1_source == b1_source
                                    self.insert_same_pos_keys(key, a_source);
                                } else {
                                    // key is between a_source and b_source
                                    let new_between = LocationInstruction::Between(
                                        a_source.clone(),
                                        b_source.clone(),
                                    );
                                    self.insert_instruction(key.clone(), new_between);
                                }
                            }
                            _ => (),
                        }
                    }
                }
            }
        }
    }
    fn search_and_expand_in_between(&mut self, key_positions: &mut HashMap<String, Point>) {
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
                let mut seen: Vec<String> = Vec::new();
                let mut seen_key: HashSet<String> = HashSet::new();
                let k1_pos = self.get_location(k1, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let k2_pos = self.get_location(k2, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let a1_pos = self.get_location(a1, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let a2_pos = self.get_location(a2, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let b1_pos = self.get_location(b1, &mut seen, key_positions, &mut seen_key);
                seen.clear();
                let b2_pos = self.get_location(b2, &mut seen, key_positions, &mut seen_key);
                seen.clear();

                // 1. same key and a -> b1 and b2 have same position
                // 2. same key and same pos for a: b1 and b2 have same position
                // 3. same pos for key and same a: b1 and b2 have same position
                if (k1 == k2 && a1 == a2)
                    || (k1 == k2 && a1_pos == a2_pos && a1_pos.is_some())
                    || (k1_pos == k2_pos && k1_pos.is_some() && a1 == a2)
                {
                    if let Some(pos) = b1_pos {
                        key_positions.insert(b2.clone(), pos);
                    } else if let Some(pos) = b2_pos {
                        key_positions.insert(b1.clone(), pos);
                    } else if b1 != b2 {
                        self.insert_same_pos_keys(b1, b2);
                    }
                }
                // 4. same key and b -> a1 and a2 have same position
                // 5. same key and same pos for b: a1 and a2 have same position
                // 6. same pos for key and same b: a1 and a2 have same position
                if (k1 == k2 && b1 == b2)
                    || (k1 == k2 && b1_pos == b2_pos && b1_pos.is_some())
                    || (k1_pos == k2_pos && k1_pos.is_some() && b1 == b2)
                {
                    if let Some(pos) = a1_pos {
                        key_positions.insert(a2.clone(), pos);
                    } else if let Some(pos) = a2_pos {
                        key_positions.insert(a1.clone(), pos);
                    } else if a1 != a2 {
                        self.insert_same_pos_keys(a1, a2);
                    }
                }
                // 7. same a and b -> k1 and k2 have same position
                // 8. same a and same pos for b: k1 and k2 have same position
                // 9. same b and same pos for a: k1 and k2 have same position
                if (a1 == a2 && b1 == b2)
                    || (a1 == a2 && b1_pos == b2_pos && b1_pos.is_some())
                    || (b1 == b2 && a1_pos == a2_pos && a1_pos.is_some())
                {
                    if let Some(pos) = k1_pos {
                        key_positions.insert(k2.clone(), pos);
                    } else if let Some(pos) = k2_pos {
                        key_positions.insert(k1.clone(), pos);
                    } else if k1 != k2 {
                        self.insert_same_pos_keys(k1, k2);
                    }
                }
                // 10. same key, same pos for a1 and b2: a2 and b1 have same position
                if k1 == k2 && a1_pos == b2_pos && a1_pos.is_some() {
                    if let Some(pos) = a2_pos {
                        key_positions.insert(b1.clone(), pos);
                    } else if let Some(pos) = b1_pos {
                        key_positions.insert(a2.clone(), pos);
                    } else if a2 != b1 {
                        self.insert_same_pos_keys(a2, b1);
                    }
                }
                // 11. same key, same pos for a2 and b1: a1 and b2 have same position
                if k1 == k2 && a2_pos == b1_pos && a2_pos.is_some() {
                    if let Some(pos) = a1_pos {
                        key_positions.insert(b2.clone(), pos);
                    } else if let Some(pos) = b2_pos {
                        key_positions.insert(a1.clone(), pos);
                    } else if a1 != b2 {
                        self.insert_same_pos_keys(a1, b2);
                    }
                }
            }
        }
    }
    fn insert_instruction(&mut self, key: String, instruction: LocationInstruction) {
        self.instructions
            .entry(key)
            .and_modify(|i| {
                i.insert(instruction.clone());
            })
            .or_insert(vec![instruction].into_iter().collect());
    }
    fn insert_same_pos_keys(&mut self, key_1: &String, key_2: &String) {
        let delta = Point::new(0, 0);
        let instruction_1 = LocationInstruction::From(key_2.to_owned(), delta);
        let instruction_2 = LocationInstruction::From(key_1.to_owned(), delta);
        self.insert_instruction(key_1.to_owned(), instruction_1);
        self.insert_instruction(key_2.to_owned(), instruction_2);
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_07.txt");
    let mut challenge = ChallengeInput::from(input);
    let mut key_positions: HashMap<String, Point> = HashMap::new();
    let result_part1 = challenge.solution_part_1(&mut key_positions);
    println!("result day_07 part 1: {result_part1}");
    assert_eq!(result_part1, "17147,16737");

    let result_part2 = challenge.solution_part_2(&mut key_positions);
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
        let mut key_positions: HashMap<String, Point> = HashMap::new();

        let result_part1 = example.solution_part_1(&mut key_positions);
        println!("result day_07 part 1: {result_part1}");
        assert_eq!(result_part1, "10185,13797");

        Ok(())
    }
}
