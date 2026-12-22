//! Day 2: Fulminating Farmland
//! <https://adventofcode.com/2026/day/2>

use std::{collections::HashMap, error::Error, fs};

/// The repeating waypoint pattern from the puzzle description.
///
/// It's part of the puzzle text, not the downloaded input, so it lives here.
/// `traverse` takes the pattern as a parameter, so the tests use their own.
const PATTERN: &str = "roygbv";

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day02.txt")?;
    let program = input.trim();

    println!("Part 1: {}", part1(program)?);
    println!("Part 2: {}", part2(program)?);

    Ok(())
}

/// Part 1 - Find the distance the robot travels for this program
fn part1(program: &str) -> Result<usize, String> {
    traverse(PATTERN, program)
}

/// Part 2 - Find the distance for the rearranged program
fn part2(program: &str) -> Result<usize, String> {
    let rearranged = rearrange(PATTERN, program)?;
    traverse(PATTERN, &rearranged)
}

/// Checks the `pattern` and `program` inputs for invalid data.
///
/// # Errors
///
/// Returns an error if `pattern` is empty, or if `program` contains a
/// character that isn't in `pattern`.
fn validate(pattern: &str, program: &str) -> Result<(), String> {
    // Validate pattern
    if pattern.is_empty() {
        return Err("the pattern is empty".to_string());
    }

    // Validate program
    if let Some(bad) = program.chars().find(|&c| !pattern.contains(c)) {
        return Err(format!(
            "the program contains a character that isn't in the pattern: {bad:?}"
        ));
    }

    Ok(())
}

/// Returns the distance travelled when following `program` along the repeating
/// `pattern`.
///
/// # Errors
///
/// See [`validate`].
fn traverse(pattern: &str, program: &str) -> Result<usize, String> {
    validate(pattern, program)?;

    // cycle() makes the pattern infinitely iterable
    let mut waypoints = pattern.chars().cycle();

    // Just include this debug output if we are running the tests
    if cfg!(test) {
        let total_length = pattern.len() * 3;
        let output: String = pattern.chars().cycle().take(total_length).collect();
        println!("{output}");
    }

    // We always start at the first waypoint, which is at distance 0
    waypoints.next();
    let mut distance = 0;

    for program_step in program.chars() {
        loop {
            // Get next waypoint and increase the distance
            distance += 1;
            if let Some(waypoint) = waypoints.next()
                // If we found the correct waypoint
                && waypoint == program_step
            {
                // Only for tests
                if cfg!(test) {
                    println!("{}^ '{program_step}' at: {distance}", " ".repeat(distance));
                }

                // Break out of this loop, and get the next step from
                // the program
                break;
            }
        }
    }

    Ok(distance)
}

/// Returns a program that is rearranged to cover the longest distance possible,
/// based on the distances in the pattern.
///
/// # Errors
///
/// See [`validate`].
fn rearrange(pattern: &str, program: &str) -> Result<String, String> {
    validate(pattern, program)?;

    let optimal_order = get_optimal_order(pattern);
    let frequencies = count_frequencies(program);

    // Create the string with same length as program
    let mut rearranged = String::with_capacity(program.len());

    for char in optimal_order.chars() {
        if let Some(amount) = frequencies.get(&char) {
            let repeated = str::repeat(&char.to_string(), *amount);
            rearranged.push_str(&repeated);
        }
    }

    Ok(rearranged)
}

/// Finds the optimal order of the waypoints in the pattern, to create the
/// longest possible distance from any program
///
/// We don't need to calculate any individual distances between any of the chars
/// in the pattern, as we know that it's only repeating, and the longest
/// distance is between two identical chars. So we can just reverse the whole
/// pattern and put the last char first, as we start on that.
fn get_optimal_order(pattern: &str) -> String {
    let reversed: String = pattern.chars().rev().collect();
    let optimal_order = [&pattern[0..1], &reversed[0..pattern.len() - 1]].concat();
    optimal_order
}

/// Finds the frequencies of the chars in the input and returns a `HashMap`
/// where the keys are the chars and the values are their frequencies
///
/// This is the same algorithm as in the `count_frequencies` function in
/// day01.rs, except from the datatypes used.
fn count_frequencies(program: &str) -> HashMap<char, usize> {
    let mut frequencies = HashMap::new();
    for step in program.chars() {
        *frequencies.entry(step).or_insert(0) += 1;
    }
    frequencies
}

#[cfg(test)]
mod test {
    use super::*;

    // A made-up pattern, so the tests don't depend on the puzzle text.
    // Waypoints and their distances: a=0 b=1 c=2 a=3 b=4 c=5 a=6 ...
    const ABC: &str = "abc";

    // --- Part 1 ---

    #[test]
    fn empty_pattern_is_an_error() {
        assert_eq!(traverse("", "a"), Err("the pattern is empty".to_string()));
    }

    #[test]
    fn unknown_character_is_an_error() {
        assert_eq!(
            traverse(ABC, "abx"),
            Err("the program contains a character that isn't in the pattern: 'x'".to_string())
        );
    }

    #[test]
    fn empty_program_goes_nowhere() {
        assert_eq!(traverse(ABC, ""), Ok(0));
    }

    #[test]
    fn next_waypoint_is_one_step() {
        assert_eq!(traverse(ABC, "b"), Ok(1));
    }

    #[test]
    fn starting_waypoint_needs_a_full_lap() {
        assert_eq!(traverse(ABC, "a"), Ok(3));
    }

    #[test]
    fn same_waypoint_twice() {
        assert_eq!(traverse(ABC, "cc"), Ok(5));
    }

    #[test]
    fn backwards_through_the_pattern() {
        assert_eq!(traverse(ABC, "cba"), Ok(6));
    }

    // --- Part 2 ---

    #[test]
    fn rearrange_rejects_empty_pattern() {
        assert_eq!(rearrange("", "a"), Err("the pattern is empty".to_string()));
    }

    #[test]
    fn rearrange_rejects_unknown_characters() {
        assert_eq!(
            rearrange(ABC, "ax"),
            Err("the program contains a character that isn't in the pattern: 'x'".to_string())
        );
    }

    // You can test several inputs either by generating a separate test for each
    // case with the test_case crate, or by looping through cases in a single
    // standard #[test].
    //
    // Here I opted for the `simpler` way, which doesn't require any extra
    // crates to be added to the project.
    #[test]
    fn rearrange_program() {
        // (program, distance, rearranged, rearranged distance), using the
        // waypoint distances for `ABC` above.
        let cases = [
            ("", 0, "", 0),
            ("abc", 5, "acb", 7),
            ("bca", 3, "acb", 7),
            ("cbcb", 7, "ccbb", 10),
            ("aabbc", 11, "aacbb", 13),
        ];

        for (program, distance, rearranged, rearranged_distance) in cases {
            assert_eq!(traverse(ABC, program), Ok(distance));
            assert_eq!(rearrange(ABC, program).as_deref(), Ok(rearranged));
            assert_eq!(traverse(ABC, rearranged), Ok(rearranged_distance));
        }
    }

    #[test]
    fn find_optimal_order() {
        let pattern = PATTERN;
        let reversed: String = pattern.chars().rev().collect();
        let optimal_order = get_optimal_order(pattern);

        assert_eq!(pattern, "roygbv");
        assert_eq!(reversed, "vbgyor");
        assert_eq!(optimal_order, "rvbgyo");
    }

    #[test]
    fn count_frequencies_of_steps_in_program() {
        let program = "abacaba";
        let frequencies = count_frequencies(program);

        // Rust uses value semantics when comparing objects, so the order of
        // each item in the HashMap doesn't matter.
        assert_eq!(frequencies, HashMap::from([('a', 4), ('b', 2), ('c', 1)]));
    }
}
