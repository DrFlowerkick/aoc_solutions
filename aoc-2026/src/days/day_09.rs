//!day_09.rs

use anyhow::Result;
use my_lib::{my_geometry::my_point::Point, my_u4::U4};
use std::collections::HashMap;

const UP: u8 = 0b0001;
const RIGHT: u8 = 0b0010;
const DOWN: u8 = 0b0100;
const LEFT: u8 = 0b1000;
const UP_DOWN: u8 = 0b0101;
const RIGHT_LEFT: u8 = 0b1010;
const UP_RIGHT: u8 = 0b0011;
const UP_LEFT: u8 = 0b1001;
const DOWN_RIGHT: u8 = 0b0110;
const DOWN_LEFT: u8 = 0b1100;
const FREE: u8 = 0b1111;

fn mask_to_dir(mask: U4) -> (i64, i64) {
    // y points down
    match mask.get() {
        UP => (0, -1),
        RIGHT => (1, 0),
        DOWN => (0, 1),
        LEFT => (-1, 0),
        _ => panic!("no direction mask"),
    }
}

#[derive(Clone)]
struct ChallengeInput {
    main_board: HashMap<Point, U4>,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        let mut main_board: HashMap<Point, U4> = HashMap::new();
        for (y, line) in value.lines().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                let pos = Point::new(x as i64, y as i64);
                let cell = match ch {
                    '#' => U4::new(0),
                    '.' => U4::new(FREE),
                    '|' => U4::new(UP_DOWN),
                    '-' => U4::new(RIGHT_LEFT),
                    'F' => U4::new(DOWN_RIGHT),
                    '7' => U4::new(DOWN_LEFT),
                    'L' => U4::new(UP_RIGHT),
                    'J' => U4::new(UP_LEFT),
                    _ => panic!("unknown char"),
                };
                main_board.insert(pos, cell);
            }
        }
        ChallengeInput { main_board }
    }
}

impl ChallengeInput {
    fn solution_part_1(&mut self) -> u64 {
        loop {
            let mut next = self.main_board.clone();
            for (pos, _) in self.main_board.iter().filter(|(_, c)| c.get() == FREE) {
                let filter = |_m, c| c != FREE;
                let connections_from_neighbors = self.get_connections_from_neighbors(pos, filter);
                match connections_from_neighbors.count_ones() {
                    nc if nc == 0 || nc == 1 => {
                        let filter = |_m, c| c == FREE;
                        let connections_from_free_neighbors =
                            self.get_connections_from_neighbors(pos, filter);
                        if nc + connections_from_free_neighbors.count_ones() == 2 {
                            next.insert(
                                *pos,
                                connections_from_neighbors | connections_from_free_neighbors,
                            );
                        }
                    }
                    2 => {
                        next.insert(*pos, connections_from_neighbors);
                    }
                    _ => (),
                }
            }
            if self.main_board == next {
                // no changes
                break;
            }
            self.main_board = next;
        }
        self.get_print_time()
    }
    fn get_connections_from_neighbors(&self, pos: &Point, filter: impl Fn(u8, u8) -> bool) -> U4 {
        let mask = [U4::new(UP), U4::new(DOWN), U4::new(RIGHT), U4::new(LEFT)];

        let mut connections_from_neighbors = U4::new(0);
        for (mask, neighbor) in mask
            .into_iter()
            .map(|m| (m, mask_to_dir(m)))
            .filter_map(|(m, d)| self.main_board.get(&pos.add(d)).map(|n| (m, *n)))
            .filter(|(m, n)| filter(m.get(), n.get()))
        {
            connections_from_neighbors |= mask & neighbor.rotate_left(2);
        }
        connections_from_neighbors
    }
    fn get_print_time(&self) -> u64 {
        self.main_board
            .iter()
            .map(|(p, c)| {
                let x_value = (p.x * 1000) as u64;
                let y_value = p.y as u64;
                let factor = 1 + x_value + y_value;
                match c.get() {
                    UP_DOWN => factor * 2,
                    RIGHT_LEFT => factor * 3,
                    DOWN_RIGHT => factor * 5,
                    DOWN_LEFT => factor * 7,
                    UP_RIGHT => factor * 11,
                    UP_LEFT => factor * 13,
                    _ => 0,
                }
            })
            .sum()
    }
    fn solution_part_2(&mut self) -> u64 {
        if self.main_board.values().all(|c| c.get() != FREE) {
            return self.get_print_time();
        }
        let (pos, single_connection_from_neighbor) = self
            .main_board
            .iter()
            .find_map(|(pos, cell)| {
                let filter = |_m, c| c != FREE;
                let connections_from_neighbor = self.get_connections_from_neighbors(pos, filter);
                (cell.get() == FREE && connections_from_neighbor.count_ones() == 1)
                    .then_some((*pos, connections_from_neighbor))
            })
            .unwrap();
        let start_pos = pos.add(mask_to_dir(single_connection_from_neighbor));
        self.draw_single_loop(pos, single_connection_from_neighbor, start_pos)
    }
    fn draw_single_loop(
        &mut self,
        pos: Point,
        single_connection_from_neighbor: U4,
        start_pos: Point,
    ) -> u64 {
        if pos == start_pos {
            return if self.main_board.values().all(|c| c.get() != FREE) {
                self.get_print_time()
            } else {
                0
            };
        }
        let cell = *self.main_board.get(&pos).unwrap();
        if cell.get() == FREE {
            let filter = |m, c| m != single_connection_from_neighbor.get() && c != FREE;
            let connections_from_neighbors = self.get_connections_from_neighbors(&pos, filter);
            match connections_from_neighbors.count_ones() {
                0 => {
                    // no other connections. Check FREE neighbors
                    let filter = |_m, c| c == FREE;
                    let connections_from_free_neighbors =
                        self.get_connections_from_neighbors(&pos, filter);
                    let mask = [U4::new(UP), U4::new(DOWN), U4::new(RIGHT), U4::new(LEFT)];
                    for m in mask
                        .into_iter()
                        .filter_map(|m| (m & connections_from_free_neighbors == m).then_some(m))
                    {
                        // found free neighbor -> check if it results in solution
                        self.main_board
                            .entry(pos)
                            .and_modify(|c| *c = single_connection_from_neighbor | m);
                        let next_pos = pos.add(mask_to_dir(m));
                        let solution = self.draw_single_loop(
                            next_pos,
                            m.rotate_left(2), // rotate 2 to invert direction of connection
                            start_pos,
                        );
                        if solution > 0 {
                            return solution;
                        }
                        self.main_board.entry(pos).and_modify(|c| *c = cell);
                    }
                }
                1 => {
                    // found one other neighbor with connection to pos
                    self.main_board.entry(pos).and_modify(|c| {
                        *c = single_connection_from_neighbor | connections_from_neighbors
                    });
                    let next_pos = pos.add(mask_to_dir(connections_from_neighbors));
                    let solution = self.draw_single_loop(
                        next_pos,
                        connections_from_neighbors.rotate_left(2), // rotate 2 to invert direction of connection
                        start_pos,
                    );
                    if solution > 0 {
                        return solution;
                    }
                    self.main_board
                        .entry(pos)
                        .and_modify(|c| *c = U4::new(FREE));
                }
                _ => {
                    // two or three other open connections to pos.
                }
            }
        } else {
            // find other outgoing connection
            let other = cell & !single_connection_from_neighbor;
            let next_pos = pos.add(mask_to_dir(other));
            let solution = self.draw_single_loop(
                next_pos,
                other.rotate_left(2), // rotate 2 to invert direction of connection
                start_pos,
            );
            if solution > 0 {
                return solution;
            }
        }
        0
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_09.txt");
    let mut challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_09 part 1: {result_part1}");
    assert_eq!(result_part1, 8_020_142_987);

    let result_part2 = challenge.solution_part_2();
    println!("result day_09 part 2: {result_part2}");
    //assert_eq!(result_part2, YYY);

    Ok(())
}

#[cfg(test)]
mod tests {

    use std::fmt::Display;

    use super::*;

    impl Display for ChallengeInput {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let max_x = self.main_board.keys().map(|p| p.x).max().unwrap();
            let max_y = self.main_board.keys().map(|p| p.y).max().unwrap();

            for y in 0..=max_y {
                for x in 0..=max_x {
                    let ch = match self.main_board.get(&Point::new(x, y)).unwrap().get() {
                        UP_DOWN => '|',
                        RIGHT_LEFT => '-',
                        DOWN_RIGHT => 'F',
                        DOWN_LEFT => '7',
                        UP_RIGHT => 'L',
                        UP_LEFT => 'J',
                        FREE => '.',
                        _ => '#',
                    };
                    write!(f, "{ch}")?;
                }
                if y != max_y {
                    writeln!(f)?;
                }
            }
            Ok(())
        }
    }

    #[test]
    fn test_connections() {
        let ud = U4::new(UP_DOWN);
        let rl = U4::new(RIGHT_LEFT);
        let dr = U4::new(DOWN_RIGHT);
        let dl = U4::new(DOWN_LEFT);
        let ur = U4::new(UP_RIGHT);
        let ul = U4::new(UP_LEFT);
        let u = U4::new(UP);
        let r = U4::new(RIGHT);
        let d = U4::new(DOWN);
        let l = U4::new(LEFT);
        let null = U4::new(0);

        assert_eq!(u & ud.rotate_left(2), u);
        assert_eq!(u & dr.rotate_left(2), u);
        assert_eq!(u & dl.rotate_left(2), u);

        assert_eq!(r & rl.rotate_left(2), r);
        assert_eq!(r & dl.rotate_left(2), r);
        assert_eq!(r & ul.rotate_left(2), r);

        assert_eq!(d & ud.rotate_left(2), d);
        assert_eq!(d & ur.rotate_left(2), d);
        assert_eq!(d & ul.rotate_left(2), d);

        assert_eq!(l & rl.rotate_left(2), l);
        assert_eq!(l & dr.rotate_left(2), l);
        assert_eq!(l & ur.rotate_left(2), l);

        assert_eq!(u & rl.rotate_left(2), null);
        assert_eq!(u & ur.rotate_left(2), null);
        assert_eq!(u & ul.rotate_left(2), null);

        assert_eq!(r & ud.rotate_left(2), null);
        assert_eq!(r & ur.rotate_left(2), null);
        assert_eq!(r & dr.rotate_left(2), null);

        assert_eq!(d & rl.rotate_left(2), null);
        assert_eq!(d & dr.rotate_left(2), null);
        assert_eq!(d & dl.rotate_left(2), null);

        assert_eq!(l & ud.rotate_left(2), null);
        assert_eq!(l & ul.rotate_left(2), null);
        assert_eq!(l & dl.rotate_left(2), null);
    }

    #[test]
    fn test_print_time() {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_09_example_tiny.txt");
        let example = ChallengeInput::from(input);

        assert_eq!(example.get_print_time(), 50_104);
    }

    #[test]
    fn test_example_day_09() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_09_example.txt");
        let mut example = ChallengeInput::from(input);
        println!("{example}");
        println!("__________\n");
        let result_part1 = example.solution_part_1();
        println!("{example}");
        println!("result day_09 part 1: {result_part1}");
        assert_eq!(result_part1, 1_853_455);

        let result_part2 = example.solution_part_2();
        println!("{example}");

        println!("result day_09 part 2: {result_part2}");
        assert_eq!(result_part2, 2_663_193);

        Ok(())
    }
}
