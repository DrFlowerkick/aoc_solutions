//!day_08.rs

use anyhow::Result;

struct ChallengeInput {
    seed: String,
    seed_length: u128,
    start: u128,
    length: u128,
}

impl From<&str> for ChallengeInput {
    fn from(value: &str) -> Self {
        let lines: Vec<_> = value
            .lines()
            .filter_map(|l| l.split_once(": "))
            .map(|(_, r)| r)
            .collect();

        ChallengeInput {
            seed: lines[0].to_string(),
            seed_length: lines[0].len() as u128,
            start: lines[1].parse::<u128>().unwrap() - 1, // index starts at 0, not 1
            length: lines[2].parse().unwrap(),
        }
    }
}

impl ChallengeInput {
    fn solution_part_1(&self) -> String {
        self.find_password(0)
    }
    fn solution_part_2(&self) -> String {
        let offset: u128 = 100_000_000_000_000;
        self.find_password(offset)
    }
    fn find_password(&self, offset: u128) -> String {
        let mut out = String::new();
        for index in 0..self.length {
            let seed_index = self.find_index_in_seed(offset + self.start + index) as usize;
            out += &self.seed[seed_index..seed_index + 1];
        }
        out
    }
    fn find_index_in_seed(&self, index: u128) -> u128 {
        // if index is in seed, return it
        if index < self.seed_length {
            return index;
        }
        // find number of iteration N, which contains index
        // added chars per iteration: T(N) = N*(N+1) / 2 = q
        let chars_per_iteration = |n| n * (n + 1) / 2;
        // Approximation of N: N^2 + N -2q = 0  -> N = -1/2 +/- WURZEL(1/4 + 2q)
        // Since N must be > 0: N = -1/2 + WURZEL(1/4 + 2q) = (WURZEL(1 + 8q) - 1) / 2
        // borders for index: T(N - 1) + len of seed <= index < T(N) + len of seed
        let mut n = ((1 + 8 * index).isqrt() - 1) / 2;
        // increase n, if index >= T(N) + seed of length
        while index >= chars_per_iteration(n) + self.seed_length {
            n += 1;
        }
        // reduce n, if index < T(N - 1) + len of seed
        while index < chars_per_iteration(n - 1) + self.seed_length {
            n -= 1;
        }

        // k: index of element in iteration. Ranges from 0 to N - 1.
        let k = index - (chars_per_iteration(n - 1) + self.seed_length);

        // Chars of iteration N are taken from seed + all previous attached chars
        // starting at index (N - 1) with len N. Index of last taken char is
        // therefore (N - 1) + (N - 1) = 2 * (N - 1).
        // Since chars are added in reverse order to iteration N, the first added
        // char is the last from the char range at index 2 * (N - 1) and the
        // last char of iteration is the first from char range at index (N - 1).
        // With k being the index in the iteration, k converts to index of char
        // with char_index = 2 * (N - 1) - k
        let char_index = 2 * (n - 1) - k;

        // use newly found char_index in recursive call to find index in seed
        self.find_index_in_seed(char_index)
    }
}

pub fn solution() -> Result<()> {
    let input = include_str!("../../../../aoc_input/aoc-2026/day_08.txt");
    let challenge = ChallengeInput::from(input);

    let result_part1 = challenge.solution_part_1();
    println!("result day_08 part 1: {result_part1}");
    assert_eq!(result_part1, "ktwbdknvwtcdktwb");

    let result_part2 = challenge.solution_part_2();
    println!("result day_08 part 2: {result_part2}");
    assert_eq!(result_part2, "dctnvwwtkdctnvdb");

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_example_day_08() -> Result<()> {
        let input = include_str!("../../../../aoc_input/aoc-2026/day_08_example.txt");
        let example = ChallengeInput::from(input);

        let result_part1 = example.solution_part_1();
        println!("result day_08 part 1: {result_part1}");
        assert_eq!(result_part1, "dceacbed");

        let result_part2 = example.solution_part_2();
        println!("result day_08 part 2: {result_part2}");
        assert_eq!(result_part2, "edebcaac");

        Ok(())
    }
}
