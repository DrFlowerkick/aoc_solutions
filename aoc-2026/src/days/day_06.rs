//!day_06.rs

use anyhow::Result;
use my_lib::{
    my_geometry::my_point::{Point, Turns90},
    my_pixels::my_diamond::Diamond,
};
use petgraph::{
    algo::bellman_ford,
    graphmap::UnGraphMap,
    visit::{EdgeRef, NodeIndexable},
};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

struct ChallengeInput {
    map: UnGraphMap<u64, f64>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        let mut map: UnGraphMap<u64, f64> = UnGraphMap::new();
        for line in value.lines() {
            let (source, targets) = line.split_once('-').unwrap();
            for target in targets.split(',') {
                map.add_edge(source.parse().unwrap(), target.parse().unwrap(), 1.);
            }
        }
        ChallengeInput { map }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> u64 {
        let corners: Vec<_> = self
            .map
            .nodes()
            .filter(|n| self.map.edges(*n).count() == 2)
            .collect();
        let distances_to_all = bellman_ford(&self.map, corners[0]).unwrap();
        let distances_to_corners: Vec<_> = corners
            .iter()
            .enumerate()
            .map(|(i, c)| {
                (
                    corners[i],
                    distances_to_all.distances[self.map.to_index(*c)] as u64,
                )
            })
            .collect();
        let (diagonal_corner, diagonal_distance) = distances_to_corners
            .into_iter()
            .max_by_key(|(_, d)| *d)
            .unwrap();
        let second_corner = corners
            .iter()
            .skip(1)
            .find(|n| **n != diagonal_corner)
            .unwrap();
        let second_distances_to_all = bellman_ford(&self.map, *second_corner).unwrap();
        let half_distance = diagonal_distance / 2;
        let half_distance_nodes: HashSet<u64> = self
            .map
            .nodes()
            .filter(|n| distances_to_all.distances[self.map.to_index(*n)] as u64 == half_distance)
            .collect();
        let second_half_distance_nodes: HashSet<u64> = self
            .map
            .nodes()
            .filter(|n| {
                second_distances_to_all.distances[self.map.to_index(*n)] as u64 == half_distance
            })
            .collect();
        *half_distance_nodes
            .intersection(&second_half_distance_nodes)
            .next()
            .unwrap()
    }
    fn solution_part_2(&self, first: Point, second: Point, third: Point, target_id: u64) -> String {
        // setup initial orientation of up, right, left, and down
        let mut node_to_point: HashMap<u64, Point> = HashMap::new();
        let mut point_to_node: HashMap<Point, u64> = HashMap::new();

        // set first to center
        node_to_point.insert(1, first);
        point_to_node.insert(first, 1);

        // add up
        let mut neighbors: Vec<u64> = self.iter_neighbors(1).collect();
        let up_node = neighbors.pop().unwrap();
        node_to_point.insert(up_node, first.add((0, 1)));
        point_to_node.insert(first.add((0, 1)), up_node);

        // add down
        let mut neighbors_of_neighbors: Vec<HashSet<u64>> = neighbors
            .iter()
            .map(|n| self.iter_neighbors_filtered(*n, &node_to_point).collect())
            .collect();
        let neighbors_of_up: HashSet<u64> = self
            .iter_neighbors_filtered(up_node, &node_to_point)
            .collect();
        let (down_node_index, _) = neighbors_of_neighbors
            .iter()
            .enumerate()
            .find(|(_, cn)| cn.intersection(&neighbors_of_up).count() == 0)
            .unwrap();
        let down_node = neighbors.remove(down_node_index);
        neighbors_of_neighbors.remove(down_node_index);
        node_to_point.insert(down_node, first.add((0, -1)));
        point_to_node.insert(first.add((0, -1)), down_node);

        // add right
        let right_node = neighbors[0];
        node_to_point.insert(right_node, first.add((1, 0)));
        point_to_node.insert(first.add((1, 0)), right_node);

        // add left; in example this is None!
        if let Some(left_node) = neighbors.get(1) {
            node_to_point.insert(*left_node, first.add((-1, 0)));
            point_to_node.insert(first.add((-1, 0)), *left_node);
        }

        // generate coordinates on circumference of diamond
        // until ID 2, 3, and target_id have coordinates
        let dir = [(1, 1), (1, -1), (-1, -1), (-1, 1)];
        let offset = [(0, 1), (1, 0), (0, -1), (-1, 0)];
        let mut r = 1;
        let mut corners = Diamond::new(first, r).corners();
        let mut c_index = 1;
        let mut current = corners[0];
        while !(node_to_point.contains_key(&2)
            && node_to_point.contains_key(&3)
            && node_to_point.contains_key(&target_id))
        {
            if current == corners[c_index] {
                match c_index {
                    0 => {
                        // extend corners; corners out of map will be filtered
                        let corner_nodes: Vec<(usize, u64)> = corners
                            .iter()
                            .enumerate()
                            .filter_map(|(i, c)| point_to_node.get(c).map(|n| (i, *n)))
                            .flat_map(|(i, c)| {
                                // only one remains!
                                self.iter_neighbors_filtered(c, &node_to_point)
                                    .map(move |n| (i, n))
                            })
                            .collect();
                        r += 1;
                        corners = Diamond::new(first, r).corners();
                        for (index, corner_node) in corner_nodes.into_iter() {
                            let corner = corners[index];
                            node_to_point.insert(corner_node, corner);
                            point_to_node.insert(corner, corner_node);
                        }
                        current = corners[0];
                        c_index += 1;
                    }
                    3 => {
                        c_index = 0;
                    }
                    _ => {
                        c_index += 1;
                    }
                }
            }
            let next = current.add(dir[c_index]);
            if let Some(c) = point_to_node.get(&current)
                && let Some(n) = point_to_node.get(&next)
            {
                let c_n: HashSet<u64> = self.iter_neighbors_filtered(*c, &node_to_point).collect();
                let n_n: HashSet<u64> = self.iter_neighbors_filtered(*n, &node_to_point).collect();
                let intersection: HashSet<_> = c_n.intersection(&n_n).collect();
                let new_node = intersection.into_iter().copied().next().unwrap();
                let new_pos = current.add(offset[c_index]);
                node_to_point.insert(new_node, new_pos);
                point_to_node.insert(new_pos, new_node);
            }
            current = next;
        }

        let mut positions: Vec<_> = [2, 3, target_id]
            .iter()
            .filter_map(|id| node_to_point.get(id))
            .copied()
            .collect();

        // mirror an rotate for final orientation
        for _ in 0..4 {
            if positions[0] == second && positions[1] == third {
                break;
            }
            let mirrored: Vec<_> = positions.iter().map(|p| p.mirror_x_at_y(first.y)).collect();
            if mirrored[0] == second && mirrored[1] == third {
                positions = mirrored;
                break;
            }
            positions = positions
                .iter()
                .map(|p| p.turn_around_point(first, Turns90::T90, true))
                .collect();
        }

        let mut out = String::new();
        write!(&mut out, "{},{}", positions[2].x, positions[2].y).unwrap();
        out
    }
    fn iter_neighbors(&self, node: u64) -> impl Iterator<Item = u64> {
        self.map.edges(node).map(|e| e.target())
    }
    fn iter_neighbors_filtered(
        &self,
        node: u64,
        node_to_point: &HashMap<u64, Point>,
    ) -> impl Iterator<Item = u64> {
        self.iter_neighbors(node)
            .filter(|n| !node_to_point.contains_key(n))
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_06.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_06 part 1: {result_part1}");
    assert_eq!(result_part1, 499);

    let result_part2 =
        challenge.solution_part_2((47, 30).into(), (29, 59).into(), (56, 35).into(), 2026);
    println!("result day_06 part 2: {result_part2}");
    assert_eq!(result_part2, "45,55");

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_06() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_06_example.txt");
        let example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_06 part 1: {result_part1}");
        assert_eq!(result_part1, 6);

        let result_part2 =
            example.solution_part_2((11, 20).into(), (10, 22).into(), (12, 20).into(), 7);
        println!("result day_06 part 2: {result_part2}");
        assert_eq!(result_part2, "12,22");

        Ok(())
    }
}
