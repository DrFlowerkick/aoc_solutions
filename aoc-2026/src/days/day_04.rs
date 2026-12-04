//!day_04.rs

use anyhow::Result;

#[derive(Clone, Copy, Eq)]
struct ColorChar(char);

impl From<char> for ColorChar {
    fn from(value: char) -> Self {
        ColorChar(value)
    }
}

impl PartialEq for ColorChar {
    fn eq(&self, other: &Self) -> bool {
        match (self.0, other.0) {
            ('?', _) | (_, '?') => true,
            (a, b) => a == b,
        }
    }
}

impl ColorChar {
    fn is_joker(&self) -> bool {
        self.0 == '?'
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Barcode {
    bc: Vec<ColorChar>,
}

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        Barcode {
            bc: value.chars().map(ColorChar::from).collect(),
        }
    }
}

impl From<&[ColorChar]> for Barcode {
    fn from(value: &[ColorChar]) -> Self {
        Self {
            bc: value.to_owned(),
        }
    }
}

impl Barcode {
    fn new() -> Self {
        Self { bc: vec![] }
    }
    fn instruction_size(&self) -> usize {
        'outer: for chunk_size in 1..=self.bc.len() {
            let mut chunk = Barcode::from(&self.bc[..chunk_size]);
            for bc_chunk in self.bc.chunks(chunk_size) {
                // bc_chunk may be shorter than chunk_size
                if &chunk.bc[..bc_chunk.len()] != bc_chunk {
                    continue 'outer;
                }
                chunk.merge(bc_chunk);
            }
            return chunk_size;
        }
        0
    }
    fn merge(&mut self, chunk: &[ColorChar]) {
        for (index, cc) in chunk.iter().enumerate() {
            if self.bc[index].is_joker() {
                self.bc[index] = *cc;
            }
        }
    }
    fn extend(&mut self, other: &Self) {
        self.bc.extend_from_slice(&other.bc);
    }
}

struct ChallengeInput {
    barcodes: Vec<Barcode>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            barcodes: value.lines().map(Barcode::from).collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> usize {
        self.barcodes.iter().map(|bc| bc.instruction_size()).sum()
    }
    fn solution_part_2(&self) -> usize {
        let mut one = Barcode::new();
        for bc in self.barcodes.iter() {
            one.extend(bc);
        }
        one.instruction_size()
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_04.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_04 part 1: {result_part1}");
    assert_eq!(result_part1, 8_221);

    let result_part2 = challenge.solution_part_2();
    println!("result day_04 part 2: {result_part2}");
    assert_eq!(result_part2, 1_837);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_04_part_1() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_04_example_part_1.txt");
        let example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_04 part 1: {result_part1}");
        assert_eq!(result_part1, 16);

        Ok(())
    }

    #[test]
    fn test_example_day_04_part_2() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_04_example_part_2.txt");
        let example = ChallengeInput::from(input);

        let result_part2 = example.solution_part_2();
        println!("result day_04 part 2: {result_part2}");
        assert_eq!(result_part2, 16);

        Ok(())
    }
}
