//! Day 1: Dusty Shed
//! https://adventofcode.com/2026/day/1

/// Follow the standard structure for the AOC puzzles
///
/// 2 separate parts to be solved from the same input. The input is read from a
/// file, and the output is printed to the console.
fn main() {
    let input = std::fs::read_to_string("inputs/day01ex.txt").unwrap();

    println!("Part 1: {}", part1(&input));
    // println!("Part 2: {}", part2(&input));
}

/// Solve part 1
///
/// Finds the three most frequent numbers and multiplies them together
fn part1(input: &str) -> i32 {
    let occurrences = find_occurrences(input);
    let result: i32 = calculate_result(&occurrences);
    result
}

/// Parses the input and return a vector of integers
fn parse_input(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

/// Finds the occurrences of the numbers in the input, and return them in a list
/// from most to least frequent
fn find_occurrences(input: &str) -> Vec<(i32, usize)> {
    let mut occurrences = std::collections::HashMap::new();
    for number in parse_input(input) {
        *occurrences.entry(number).or_insert(0) += 1;
    }
    let mut occurrences_vec: Vec<(i32, usize)> = occurrences.into_iter().collect();
    occurrences_vec.sort_by_key(|a| std::cmp::Reverse(a.1));
    occurrences_vec
}

/// Calculates the result by multiplying the three most frequent numbers
/// together
fn calculate_result(occurrences: &[(i32, usize)]) -> i32 {
    occurrences
        .iter()
        .take(3)
        .map(|(number, _)| number)
        .product()
}

// This is how you can write tests for your functions, in Rust it's common to
// use the built-in test framework, and to place them close to your code. These
// are only included when you run `cargo test`, and not when you build your
// binary. You can run them with `cargo test --bin day01` or `cargo nextest run
// --bin day01`.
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
    const EXPECTED: i32 = 252;

    // The `super::*` import brings all the items from the parent module into
    // scope, so we can use them in our tests.
    use super::*;

    #[test]
    fn test_parse_input() {
        let result = parse_input(INPUT);
        assert_eq!(result.len(), 11);
    }

    #[test]
    fn test_find_occurrences() {
        let result = find_occurrences(INPUT);
        assert_eq!(result[0], (12, 4));
        assert_eq!(result[1], (3, 3));
        assert_eq!(result[2], (7, 2));
    }

    #[test]
    fn test_calculate_result() {
        let occurrences = find_occurrences(INPUT);
        let result: i32 = calculate_result(&occurrences);
        assert_eq!(result, EXPECTED);
    }
}
