//!day_12.rs

use anyhow::Result;
use my_lib::my_geometry::my_point::Point;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

const ALL_DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Right,
    Direction::Down,
    Direction::Left,
];

impl Direction {
    fn next(&self, pos: (usize, usize), size: usize) -> Option<(usize, usize)> {
        match self {
            Direction::Up => {
                if pos.1 == 0 {
                    return None;
                }
                Some((pos.0, pos.1 - 1))
            }
            Direction::Right => {
                if pos.0 == size - 1 {
                    return None;
                }
                Some((pos.0 + 1, pos.1))
            }
            Direction::Down => {
                if pos.1 == size - 1 {
                    return None;
                }
                Some((pos.0, pos.1 + 1))
            }
            Direction::Left => {
                if pos.0 == 0 {
                    return None;
                }
                Some((pos.0 - 1, pos.1))
            }
        }
    }
}

#[derive(Clone)]
struct RawRoom {
    name: char,
    recursive_map: Vec<Vec<char>>,
    mundane_map: HashSet<Point>,
}

impl From<&str> for RawRoom {
    fn from(value: &str) -> Self {
        let mut part_iter = value.split("\n\n");
        let name = part_iter.next().unwrap();
        let name = name.chars().nth(6).unwrap();

        let recursive_map = part_iter
            .next()
            .unwrap()
            .lines()
            .map(|l| l.chars().collect())
            .collect();

        let mundane_map = part_iter
            .next()
            .unwrap()
            .lines()
            .enumerate()
            .flat_map(|(y, l)| {
                l.chars()
                    .enumerate()
                    .filter_map(move |(x, c)| (c == '.').then_some(Point::new(x as i64, y as i64)))
            })
            .collect();

        Self {
            name,
            recursive_map,
            mundane_map,
        }
    }
}

type DistanceMap = Vec<Vec<Option<usize>>>;

#[derive(Clone, Debug)]
struct Room {
    name: char,
    size: usize,
    recursive_map: Vec<Vec<char>>,
    distance_map: DistanceMap,
}

impl From<RawRoom> for Room {
    fn from(value: RawRoom) -> Self {
        let size = value.recursive_map.len();
        let max_dim = (size - 1) as i64;
        assert_eq!(max_dim % 2, 0);
        let mid = max_dim / 2;
        // up, right, down, left
        let urdl = [(mid, 0), (max_dim, mid), (mid, max_dim), (0, mid)];
        let distance_map = urdl
            .into_iter()
            .map(Point::from)
            .map(|start| {
                let mut dm = HashMap::new();
                let mut queue = VecDeque::new();
                queue.push_back((start, 0));
                while let Some((pos, distance)) = queue.pop_front() {
                    if dm.contains_key(&pos) {
                        continue;
                    }
                    dm.insert(pos, distance);
                    for next in [(0, 1), (1, 0), (0, -1), (-1, 0)]
                        .into_iter()
                        .map(|dir| pos.add(dir))
                        .filter(|n| value.mundane_map.contains(n))
                    {
                        queue.push_back((next, distance + 1));
                    }
                }
                // distances to other entries/exits
                urdl.into_iter()
                    .map(Point::from)
                    .map(|end| {
                        if start == end {
                            None
                        } else {
                            dm.get(&end).copied()
                        }
                    })
                    .collect()
            })
            .collect();
        Room {
            name: value.name,
            size,
            recursive_map: value.recursive_map,
            distance_map,
        }
    }
}

fn mirror_side(side: usize) -> usize {
    match side {
        0 => 2,
        1 => 3,
        2 => 0,
        3 => 1,
        _ => panic!("side must be between 0 and 3"),
    }
}

impl Room {
    fn calc_recursive_room<'a>(&'a self, rooms: &'a [Room]) -> Room {
        let mut distance_map = vec![vec![None; self.size * 4]; self.size * 4];
        for (side_index_start, distance_to_end) in
            distance_map.iter_mut().enumerate().take(self.size * 4)
        {
            let side_start = side_index_start / self.size;
            let node_start = side_index_start % self.size;
            let start = self.side_node_to_pos(side_start, node_start);
            let mut queue = VecDeque::new();
            queue.push_back((start, side_start, 0));
            let mut pos_distance_map = vec![vec![false; self.size]; self.size];
            while let Some((pos, side_in, steps)) = queue.pop_front() {
                if !pos_distance_map[pos.1][pos.0] {
                    pos_distance_map[pos.1][pos.0] = true;
                    let pos_room = self.pos_to_room(pos, rooms);
                    // check if is side
                    let (side_a, side_b) = self.pos_to_side_index(pos);
                    if let Some(side_index_end) = side_a
                        && side_index_end != side_index_start
                    {
                        let side_out = side_index_end / self.size;
                        if let Some(steps_through_pos) =
                            pos_room.get_steps_through_node(side_in, side_out)
                        {
                            distance_to_end[side_index_end] = Some(steps + steps_through_pos);
                        }
                    }
                    if let Some(side_index_end) = side_b
                        && side_index_end != side_index_start
                    {
                        let side_out = side_index_end / self.size;
                        if let Some(steps_through_pos) =
                            pos_room.get_steps_through_node(side_in, side_out)
                        {
                            distance_to_end[side_index_end] = Some(steps + steps_through_pos);
                        }
                    }

                    for (side_out, next) in ALL_DIRECTIONS
                        .into_iter()
                        .enumerate()
                        .filter_map(|(i, d)| d.next(pos, self.size).map(|n| (i, n)))
                    {
                        if let Some(steps_through_pos) =
                            pos_room.get_steps_through_node(side_in, side_out)
                        {
                            // +1 extra step to enter next room
                            queue.push_back((
                                next,
                                mirror_side(side_out),
                                steps + 1 + steps_through_pos,
                            ));
                        }
                    }
                }
            }
        }
        let mut recursive_room = self.clone();
        recursive_room.reset_distance_map();
        // check and flatten distance map
        for (side_index_in, out) in distance_map.iter().enumerate() {
            let side_in = side_index_in / self.size;
            let node_in = side_index_in % self.size;
            for (side_index_out, steps) in out
                .iter()
                .enumerate()
                .flat_map(|(sio, s)| s.map(|steps| (sio, steps)))
            {
                let side_out = side_index_out / self.size;
                let node_out = side_index_out % self.size;
                // we assert that all entries and exits are in the middle of each side, if any.
                assert_eq!(node_in, self.size / 2);
                assert_eq!(node_out, self.size / 2);
                recursive_room.distance_map[side_in][side_out] = Some(steps);
            }
        }
        recursive_room
    }
    fn side_node_to_pos(&self, side: usize, node: usize) -> (usize, usize) {
        match side {
            0 => (node, 0),                             // top
            1 => (self.size - 1, node),                 // right
            2 => (self.size - node - 1, self.size - 1), // bottom
            3 => (0, self.size - node - 1),             // left
            _ => panic!("side must be between 0 and 3"),
        }
    }
    fn pos_to_side_index(&self, pos: (usize, usize)) -> (Option<usize>, Option<usize>) {
        match pos {
            (x, y) if x == 0 && y == 0 => {
                // top left corner
                (Some(0), Some(self.size * 4 - 1))
            }
            (x, y) if x == self.size - 1 && y == 0 => {
                // top right corner
                (Some(self.size), Some(self.size - 1))
            }
            (x, y) if x == self.size - 1 && y == self.size - 1 => {
                // bottom right corner
                (Some(self.size * 2), Some(self.size * 2 - 1))
            }
            (x, y) if x == 0 && y == self.size - 1 => {
                // bottom left corner
                (Some(self.size * 3), Some(self.size * 3 - 1))
            }
            (x, 0) => {
                // top without corners
                (Some(x), None)
            }
            (x, y) if x == self.size - 1 => {
                // right without corners
                (Some(self.size + y), None)
            }
            (x, y) if y == self.size - 1 => {
                // bottom without corners
                (Some(self.size * 3 - x - 1), None)
            }
            (0, y) => {
                // left without corners
                (Some(self.size * 4 - y - 1), None)
            }
            _ => (None, None),
        }
    }
    fn pos_to_room<'a>(&'a self, pos: (usize, usize), rooms: &'a [Room]) -> &'a Room {
        let room_char = self.recursive_map[pos.1][pos.0];
        if self.name == room_char {
            self
        } else {
            rooms.iter().find(|r| r.name == room_char).unwrap()
        }
    }
    fn get_steps_through_node(&self, side_in: usize, side_out: usize) -> Option<usize> {
        self.distance_map[side_in][side_out]
    }
    fn reset_distance_map(&mut self) {
        for out in self.distance_map.iter_mut() {
            for steps in out.iter_mut() {
                *steps = None;
            }
        }
    }
}

#[derive(Debug)]
struct ChallengeInput {
    rooms: Vec<Room>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        ChallengeInput {
            rooms: value
                .split("\n\n\n")
                .map(|r| RawRoom::from(r).into())
                .collect(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&mut self) -> usize {
        for _ in 0..9 {
            let rooms = self
                .rooms
                .iter()
                .map(|r| r.calc_recursive_room(&self.rooms))
                .collect();
            self.rooms = rooms;
        }
        let room_capital_t = self.rooms.iter().find(|r| r.name == 'T').unwrap();
        room_capital_t.distance_map[3][1].unwrap()
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_12.txt");
    let mut challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_12 part 1: {result_part1}");
    assert_eq!(result_part1, 990_240_950_358_056);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_12() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_12_example.txt");
        let mut example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_12 part 1: {result_part1}");
        assert_eq!(result_part1, 19_472_200);

        Ok(())
    }
}
