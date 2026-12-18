//!day_09.rs

use anyhow::Result;
use my_lib::{my_geometry::my_point::Point, my_u4::U4};
use std::collections::{HashMap, HashSet, VecDeque};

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

enum ResultTrySetTwoConnections {
    Two(U4),
    MayBeTwo,
    TooManyFixed,
    NotEnoughFree,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Snake {
    size: usize,
    head: Point,
    head_dir: U4,
    head_next: Point,
    tail: Point,
    tail_dir: U4,
    tail_next: Point,
}

impl Snake {
    fn new(pos: Point, cell: U4) -> Self {
        let snake_directions: Vec<_> = [U4::new(UP), U4::new(DOWN), U4::new(RIGHT), U4::new(LEFT)]
            .into_iter()
            .filter(|dir| *dir & cell == *dir)
            .collect();
        Snake {
            size: 1,
            head: pos,
            head_dir: snake_directions[0],
            head_next: pos.add(mask_to_dir(snake_directions[0])),
            tail: pos,
            tail_dir: snake_directions[1],
            tail_next: pos.add(mask_to_dir(snake_directions[1])),
        }
    }
    fn extend(&mut self, pos: Point, cell: U4) {
        if self.head_next == pos {
            self.head = pos;
            self.head_dir = cell & !self.head_dir.rotate_left(2);
            self.head_next = pos.add(mask_to_dir(self.head_dir));
        } else {
            self.tail = pos;
            self.tail_dir = cell & !self.tail_dir.rotate_left(2);
            self.tail_next = pos.add(mask_to_dir(self.tail_dir));
        }
        self.size += 1;
    }
    fn connect_at(&mut self, pos: Point, other: Snake) {
        self.size += 1 + other.size;
        match (self.head_next == pos, other.head_next == pos) {
            (true, true) => {
                self.head = other.tail;
                self.head_dir = other.tail_dir;
                self.head_next = other.tail_next;
            }
            (true, false) => {
                self.head = other.head;
                self.head_dir = other.head_dir;
                self.head_next = other.head_next;
            }
            (false, true) => {
                self.tail = other.tail;
                self.tail_dir = other.tail_dir;
                self.tail_next = other.tail_next;
            }
            (false, false) => {
                self.tail = other.head;
                self.tail_dir = other.head_dir;
                self.tail_next = other.head_next;
            }
        }
    }
}

#[derive(Clone)]
struct SnakeNest {
    snakes: Vec<Snake>,
}

impl SnakeNest {
    fn check_final_snake(&self, max_size: usize) -> bool {
        self.snakes.len() == 1 && self.snakes[0].size == max_size
    }
    fn iter_snake_ends(&self) -> impl Iterator<Item = (Point, U4)> {
        self.snakes
            .iter()
            .flat_map(|s| [(s.head_next, s.head_dir), (s.tail_next, s.tail_dir)].into_iter())
    }
    fn check_snake_ends(&mut self, pos: Point, cell: U4, max_size: usize) -> bool {
        // check snakes. pos may be:
        // 1.) head_next of one snake -> extend it
        // 2.) tail_next of one snake -> extend it
        // 3.) head_next of two snakes -> connect them
        // 4.) tail_next of two snakes -> connect them
        // 5.) head_next and tail_next of two different snakes -> connect them
        // 6.) head_next and tail_next of the same snake
        //     -> return false if size < max_size (cycle!)
        // 7.) no connection to any snake -> add new size 1 snake
        let mut snake_connections: Vec<usize> = Vec::new();
        for (index, snake) in self.snakes.iter().enumerate() {
            if snake.head_next == pos {
                snake_connections.push(index);
            }
            if snake.tail_next == pos {
                snake_connections.push(index);
            }
        }
        match snake_connections.len() {
            0 => {
                // new snake
                self.snakes.push(Snake::new(pos, cell));
            }
            1 => {
                // extend snake
                self.snakes[snake_connections[0]].extend(pos, cell);
            }
            2 => {
                if snake_connections[0] != snake_connections[1] {
                    // connect snakes
                    snake_connections.sort();
                    let removed_snake = self.snakes.remove(snake_connections[1]);
                    self.snakes[snake_connections[0]].connect_at(pos, removed_snake);
                } else {
                    // circle: max size?
                    self.snakes[snake_connections[0]].size += 1;
                    if self.snakes[snake_connections[0]].size < max_size {
                        // too small snake -> inner circle
                        return true;
                    }
                }
            }
            _ => {
                // too many snakes meeting -> dead end
                return true;
            }
        }
        false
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
            let mut next = self.clone();
            for (pos, _) in self.main_board.iter().filter(|(_, c)| c.get() == FREE) {
                next.try_set_two_connections(*pos);
            }
            if self.main_board == next.main_board {
                // no changes
                break;
            }
            self.main_board = next.main_board;
        }
        self.get_print_time()
    }
    fn try_set_two_connections(&mut self, pos: Point) -> ResultTrySetTwoConnections {
        let filter = |_m, c| c != FREE;
        let connections_from_neighbors = self.get_connections_from_neighbors(&pos, filter);
        match connections_from_neighbors.count_ones() {
            nc if nc == 0 || nc == 1 => {
                let filter = |_m, c| c == FREE;
                let connections_from_free_neighbors =
                    self.get_connections_from_neighbors(&pos, filter);
                match nc + connections_from_free_neighbors.count_ones() {
                    0 | 1 => ResultTrySetTwoConnections::NotEnoughFree,
                    2 => {
                        let new_cell = connections_from_neighbors | connections_from_free_neighbors;
                        self.main_board.insert(pos, new_cell);
                        ResultTrySetTwoConnections::Two(new_cell)
                    }
                    _ => ResultTrySetTwoConnections::MayBeTwo,
                }
            }
            2 => {
                self.main_board.insert(pos, connections_from_neighbors);
                ResultTrySetTwoConnections::Two(connections_from_neighbors)
            }
            _ => ResultTrySetTwoConnections::TooManyFixed,
        }
    }
    fn get_connections_from_neighbors(&self, pos: &Point, filter: impl Fn(u8, u8) -> bool) -> U4 {
        let mut connections_from_neighbors = U4::new(0);
        for (mask, neighbor) in [U4::new(UP), U4::new(DOWN), U4::new(RIGHT), U4::new(LEFT)]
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
        let snakes = self.prepare_snakes();
        let max_size = self.main_board.values().filter(|c| c.get() != 0).count();
        self.probing(snakes, max_size)
    }
    fn prepare_snakes(&self) -> SnakeNest {
        let mut seen: HashSet<Point> = HashSet::new();
        let mut snakes: Vec<Snake> = Vec::new();
        for (pos, cell) in self
            .main_board
            .iter()
            .filter(|(_, c)| c.get() != 0 && c.get() != FREE)
        {
            if seen.insert(*pos) {
                let directions: Vec<_> =
                    [U4::new(UP), U4::new(DOWN), U4::new(RIGHT), U4::new(LEFT)]
                        .into_iter()
                        .filter(|m| *m & *cell == *m)
                        .collect();
                let (head, head_dir, count_to_head) =
                    self.follow_path(*pos, directions[0], &mut seen);
                let (tail, tail_dir, count_to_tail) =
                    self.follow_path(*pos, directions[1], &mut seen);
                let snake = Snake {
                    size: 1 + count_to_head + count_to_tail,
                    head,
                    head_dir,
                    head_next: head.add(mask_to_dir(head_dir)),
                    tail,
                    tail_dir,
                    tail_next: tail.add(mask_to_dir(tail_dir)),
                };
                snakes.push(snake);
            }
        }
        SnakeNest { snakes }
    }
    fn follow_path(
        &self,
        mut pos: Point,
        mut dir: U4,
        seen: &mut HashSet<Point>,
    ) -> (Point, U4, usize) {
        let mut count = 0;
        loop {
            let next_pos = pos.add(mask_to_dir(dir));
            if let Some(cell) = self.main_board.get(&next_pos)
                && cell.get() != FREE
            {
                seen.insert(next_pos);
                pos = next_pos;
                dir = *cell & !dir.rotate_left(2);
                count += 1;
                continue;
            }
            return (pos, dir, count);
        }
    }
    fn probing(&mut self, mut snakes: SnakeNest, max_size: usize) -> u64 {
        loop {
            if snakes.check_final_snake(max_size) {
                return self.get_print_time();
            }
            let mut solved_cells: HashMap<Point, U4> = HashMap::new();

            for (next, to_next_dir) in snakes.iter_snake_ends() {
                let filter = |_m, c| c == FREE;
                let connections_from_free_neighbors =
                    self.get_connections_from_neighbors(&next, filter);
                let mut probe_result: Vec<_> = Vec::new();
                let to_snake_dir = to_next_dir.rotate_left(2);
                for dir in [U4::new(UP), U4::new(DOWN), U4::new(RIGHT), U4::new(LEFT)]
                    .into_iter()
                    .filter(|d| *d & connections_from_free_neighbors == *d)
                {
                    let cell = dir | to_snake_dir;
                    assert_eq!(cell.count_ones(), 2);
                    let mut probe_challenge = self.clone();
                    probe_challenge
                        .main_board
                        .entry(next)
                        .and_modify(|v| *v = cell);
                    let mut probe_snakes = snakes.clone();
                    assert!(!probe_snakes.check_snake_ends(next, cell, max_size));
                    if let Some(visited) = probe_challenge.propagate_from_extended_snake(
                        &mut probe_snakes,
                        next,
                        max_size,
                    ) {
                        if probe_snakes.check_final_snake(max_size) {
                            return probe_challenge.get_print_time();
                        }
                        probe_result.push(visited);
                    }
                }
                // if invalid, propagate_from_extended_snake returns True
                if probe_result.is_empty() {
                    // no valid option at all --> no solution in current state possible
                    return 0;
                }
                let mut valid_cells: HashSet<_> = HashSet::new();
                for (i, visited) in probe_result.into_iter().enumerate() {
                    if i == 0 {
                        valid_cells = visited;
                    } else {
                        valid_cells = valid_cells.intersection(&visited).copied().collect();
                    }
                }
                for (pos, cell) in valid_cells {
                    if let Some(already_set) = solved_cells.insert(pos, cell) {
                        assert_eq!(already_set, cell);
                    }
                }
            }

            if !solved_cells.is_empty() {
                for (pos, cell) in solved_cells {
                    let pos_cell = *self.main_board.get(&pos).unwrap();
                    if pos_cell == cell {
                        continue;
                    }
                    self.main_board.entry(pos).and_modify(|v| *v = cell);
                    assert!(!snakes.check_snake_ends(pos, cell, max_size));
                    assert!(
                        self.propagate_from_extended_snake(&mut snakes, pos, max_size)
                            .is_some()
                    );
                }
                continue;
            }

            // if we return 0 here, we did not find a solution!
            return 0;
        }
    }
    fn propagate_from_extended_snake(
        &mut self,
        snakes: &mut SnakeNest,
        start: Point,
        max_size: usize,
    ) -> Option<HashSet<(Point, U4)>> {
        let mut queue: VecDeque<Point> = self.iter_free_neighbors(start).collect();
        let mut visited: HashSet<(Point, U4)> = HashSet::new();
        visited.insert((start, *self.main_board.get(&start).unwrap()));
        while let Some(pos) = queue.pop_front() {
            if self.main_board.get(&pos).unwrap().get() != FREE {
                continue;
            }
            match self.try_set_two_connections(pos) {
                ResultTrySetTwoConnections::Two(cell) => {
                    assert_eq!(cell.count_ones(), 2);
                    if snakes.check_snake_ends(pos, cell, max_size) {
                        // some error
                        return None;
                    }
                    visited.insert((pos, cell));
                    for next in self.iter_free_neighbors(pos) {
                        queue.push_back(next);
                    }
                }
                ResultTrySetTwoConnections::MayBeTwo => (),
                ResultTrySetTwoConnections::TooManyFixed
                | ResultTrySetTwoConnections::NotEnoughFree => {
                    // dead end
                    return None;
                }
            }
        }
        Some(visited)
    }
    fn iter_free_neighbors(&self, pos: Point) -> impl Iterator<Item = Point> {
        [U4::new(UP), U4::new(DOWN), U4::new(RIGHT), U4::new(LEFT)]
            .into_iter()
            .map(move |dir| pos.add(mask_to_dir(dir)))
            .filter(|p| {
                if let Some(cell) = self.main_board.get(p)
                    && cell.get() == FREE
                {
                    true
                } else {
                    false
                }
            })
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
    assert_eq!(result_part2, 8_785_514_260);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;
    use std::fmt::Display;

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
