//!day_03.rs

use anyhow::Result;
use my_lib::my_geometry::my_point::Point;
use std::collections::HashSet;

struct ChallengeInput {
    trees: Vec<Point>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            trees: value
                .lines()
                .enumerate()
                .flat_map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .filter(|(_, c)| *c == '#')
                        .map(move |(x, _)| Point::new(x as i64, y as i64))
                })
                .collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1_and_2(&self, allow_rotation: bool) -> usize {
        // looking in hash set for existing values is faster than looking in vec!
        let fast_search: HashSet<_> = self.trees.iter().collect();
        let mut squares: HashSet<[Point; 4]> = HashSet::new();
        for (i, a) in self.trees.iter().enumerate() {
            for b in self.trees.iter().skip(i + 1) {
                let delta_x = a.delta_x(*b);
                if delta_x == 0 || allow_rotation {
                    let delta_y = a.delta_y(*b);
                    let delta_pos = Point::new(delta_y, delta_x);
                    let c = a.add(delta_pos);
                    let d = b.add(delta_pos);
                    if a.delta(d) == b.delta(c)
                        && fast_search.contains(&c)
                        && fast_search.contains(&d)
                    {
                        let mut corners = [*a, *b, c, d];
                        corners.sort();
                        squares.insert(corners);
                    }
                }
            }
        }

        squares.len()
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_03.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1_and_2(false);
    println!("result day_03 part 1: {result_part1}");
    assert_eq!(result_part1, 285);

    let result_part2 = challenge.solution_part_1_and_2(true);
    println!("result day_03 part 2: {result_part2}");
    assert_eq!(result_part2, 912);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_03_part_1() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_03_example_part_1.txt");
        let solutions = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];

        for (solution, (example, map)) in solutions
            .into_iter()
            .zip(input.split("\n\n").map(|m| (ChallengeInput::from(m), m)))
        {
            let result_part1 = example.solution_part_1_and_2(false);
            println!("result day_03 part 1: {result_part1}");
            assert_eq!(result_part1, solution, "{map}");
        }

        Ok(())
    }

    #[test]
    fn test_example_day_03_part_2() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_03_example_part_2.txt");
        let solutions = [1, 1, 1, 1, 6, 6, 5, 196];

        for (solution, (example, map)) in solutions
            .into_iter()
            .zip(input.split("\n\n").map(|m| (ChallengeInput::from(m), m)))
        {
            let result_part2 = example.solution_part_1_and_2(true);
            println!("result day_03 part 2: {result_part2}");
            assert_eq!(result_part2, solution, "{map}");
        }

        Ok(())
    }
}
