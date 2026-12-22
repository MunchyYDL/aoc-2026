//! Day 01: Dusty Shed
//! <https://adventofcode.com/2026/day/1>

use std::{collections::HashMap, fs};

/// Follow the standard structure for the Advent of Code puzzles
///
/// Two separate parts to be solved from the same input. The input is read from
/// a file, and the output is printed to the console.
fn main() {
    println!("Day 01 - Dusty Shed");
    println!("===================");

    let input = fs::read_to_string("inputs/day01.txt").unwrap();
    let numbers = parse_input(&input);

    // This isn't the most efficient way to do this, as we are counting and
    // sorting the list twice, but we're not going for an optimal solution here,
    // we're just trying to solve the puzzle in a clear and instructive way.
    println!("Part 1: {}", part1(&numbers));
    println!("Part 2: {}", part2(&numbers));
}

/// Part 1 - Find the three most frequent numbers and multiply them together
fn part1(numbers: &[i32]) -> i32 {
    let frequencies = count_frequencies(numbers);

    // Sort by frequency in descending order
    let mut sorted = frequencies.into_iter().collect::<Vec<_>>();
    sorted.sort_by_key(|a| std::cmp::Reverse(a.1));

    // Take the first three (most frequent) and multiply them
    sorted.iter().take(3).map(|(number, _)| number).product()
}

/// Part 2 - Find the three least frequent numbers and multiply them together
fn part2(numbers: &[i32]) -> i32 {
    let frequencies = count_frequencies(numbers);

    // Sort by frequency in ascending order
    let mut sorted = frequencies.into_iter().collect::<Vec<_>>();
    sorted.sort_by_key(|a| a.1);

    // Take the first three (least frequent) and multiply them
    sorted.iter().take(3).map(|(number, _)| number).product()
}

/// Parses the input and returns a vector of integers
fn parse_input(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

/// Finds the frequencies of the numbers in the input and returns a `HashMap`
/// where the keys are the numbers and the values are their frequencies
fn count_frequencies(numbers: &[i32]) -> HashMap<i32, usize> {
    let mut frequencies = HashMap::new();
    for number in numbers {
        *frequencies.entry(*number).or_insert(0) += 1;
    }
    frequencies
}

// This is how you can write tests for your functions, in Rust it's common to
// use the built-in test framework, and to place them close to your code. These
// are only included when you run `cargo test`, and not when you build your
// binary. You can run them with `cargo test --bin day01` or
// `cargo nextest run --bin day01`.
#[cfg(test)]
mod tests {

    // Instead of reading the input from a file during runtime, we can include
    // it directly in the test using `include_str!`, which will embed the
    // contents of the file as a string literal and will check that the file
    // exists at compile time. 🥰
    // const INPUT: &str = include_str!("../../inputs/day01ex.txt");
    const INPUT: &str = "\
      12\n\
      3\n\
      20\n\
      7\n\
      12\n\
      3\n\
      9\n\
      12\n\
      7\n\
      3\n\
      12\n";
    const EXPECTED_PART1: i32 = 252;
    const EXPECTED_PART2: i32 = 1260;

    // The `super::*` import brings all the items from the parent module into
    // scope, so we can use them in our tests.
    use super::*;

    #[test]
    fn test_parse_input() {
        let result = parse_input(INPUT);

        assert_eq!(result.len(), 11);
    }

    #[test]
    fn test_count_frequencies() {
        let numbers = parse_input(INPUT);
        let result = count_frequencies(&numbers);

        assert_eq!(result.get(&12), Some(&4));
        assert_eq!(result.get(&3), Some(&3));
        assert_eq!(result.get(&7), Some(&2));
    }

    #[test]
    fn test_part1() {
        let numbers = parse_input(INPUT);
        let result = part1(&numbers);

        assert_eq!(result, EXPECTED_PART1);
    }

    #[test]
    fn test_part2() {
        let numbers = parse_input(INPUT);
        let result = part2(&numbers);

        assert_eq!(result, EXPECTED_PART2);
    }
}
