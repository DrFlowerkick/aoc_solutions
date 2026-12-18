//!day_10.rs

use anyhow::Result;
use my_lib::my_geometry::my_point::Point;
use std::collections::{BTreeSet, HashMap, VecDeque};

struct ChallengeInput {
    regions: Vec<HashMap<Point, char>>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            regions: value
                .split("\n\n")
                .map(|r| {
                    r.lines()
                        .enumerate()
                        .flat_map(|(y, l)| {
                            l.chars().enumerate().filter_map(move |(x, c)| {
                                (c != '#').then_some((Point::new(x as i64, y as i64), c))
                            })
                        })
                        .collect()
                })
                .collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> usize {
        (0..self.regions.len())
            .into_iter()
            .map(|region| self.check_region(region))
            .product()
    }
    fn check_region(&self, region: usize) -> usize {
        let (bots, distance_maps) = self.get_bots_and_distance_maps_to_shelter(region);
        bots.iter()
            .zip(distance_maps.iter())
            .filter_map(|(b, dm)| dm.get(b))
            .sum()
    }
    fn get_bots_and_distance_maps_to_shelter(
        &self,
        region: usize,
    ) -> (Vec<Point>, Vec<HashMap<Point, usize>>) {
        let bots: Vec<_> = self.regions[region]
            .iter()
            .filter_map(|(p, c)| (*c == '@').then_some(*p))
            .collect();
        let shelters: Vec<_> = self.regions[region]
            .iter()
            .filter_map(|(p, c)| (*c == 'S').then_some(*p))
            .collect();
        let distance_maps: Vec<_> = shelters
            .iter()
            .map(|s| self.get_distance_map_of_shelter(region, *s))
            .collect();
        let distance_maps: Vec<_> = bots
            .iter()
            .filter_map(|b| distance_maps.iter().find(|dm| dm.contains_key(b)))
            .cloned()
            .collect();
        (bots, distance_maps)
    }
    fn get_distance_map_of_shelter(&self, region: usize, shelter: Point) -> HashMap<Point, usize> {
        let mut distance_map = HashMap::new();
        let mut queue: VecDeque<(Point, usize)> = VecDeque::new();
        queue.push_back((shelter, 0));
        while let Some((pos, distance)) = queue.pop_front() {
            if distance_map.contains_key(&pos) {
                continue;
            }
            distance_map.insert(pos, distance);
            for neighbor in [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .map(|dir| pos.add(dir))
                .filter(|n| self.regions[region].contains_key(n))
            {
                queue.push_back((neighbor, distance + 1));
            }
        }
        distance_map
    }
    fn solution_part_2(&self) -> usize {
        (0..self.regions.len())
            .into_iter()
            .map(|region| self.check_region_broadcast_mode(region))
            .product()
    }
    fn check_region_broadcast_mode(&self, region: usize) -> usize {
        let (bots, distance_maps) = self.get_bots_and_distance_maps_to_shelter(region);
        let get_max_distance = |b: &[Point], dm: &[HashMap<Point, usize>]| {
            *b.iter()
                .zip(dm.iter())
                .filter_map(|(b, dm)| dm.get(b))
                .max()
                .unwrap()
        };
        // seen with seen steps is required to discard states with some postions but more steps
        let mut seen: HashMap<_, _> = HashMap::new();
        let mut queue: BTreeSet<_> = BTreeSet::new();
        // max_distance is the least possible number of steps to shelter for all bots
        let max_distance = get_max_distance(&bots, &distance_maps);
        queue.insert((max_distance, max_distance, bots));
        while let Some((steps_plus_max_distance, max_distance, bots)) = queue.pop_first() {
            let steps = steps_plus_max_distance - max_distance;
            if max_distance == 0 {
                return steps;
            }
            if let Some(seen_steps) = seen.get(&bots)
                && *seen_steps <= steps
            {
                continue;
            }
            seen.insert(bots.clone(), steps);
            for next_bots in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(|dir| {
                bots.iter()
                    .map(|b| {
                        let may_be_pos = b.add(dir);
                        if self.regions[region].contains_key(&may_be_pos) {
                            may_be_pos
                        } else {
                            *b
                        }
                    })
                    .collect::<Vec<_>>()
            }) {
                let md = get_max_distance(&next_bots, &distance_maps);
                queue.insert((md + steps + 1, md, next_bots));
            }
        }
        0
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_10.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_10 part 1: {result_part1}");
    assert_eq!(result_part1, 35_880_192_000);

    let result_part2 = challenge.solution_part_2();
    println!("result day_10 part 2: {result_part2}");
    assert_eq!(result_part2, 866_455_425);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_10() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_10_example.txt");
        let example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_10 part 1: {result_part1}");
        assert_eq!(result_part1, 48_384);

        let result_part2 = example.solution_part_2();
        println!("result day_10 part 2: {result_part2}");
        assert_eq!(result_part2, 21 * 16 * 34);

        Ok(())
    }
}
