//! Day 2: Fulminating Farmland
//! <https://adventofcode.com/2026/day/2>

use std::{error::Error, fs};

/// The repeating waypoint pattern from the puzzle description.
///
/// It's part of the puzzle text, not the downloaded input, so it lives here.
/// `traverse` takes the pattern as a parameter, so the tests use their own.
const PATTERN: &str = "roygbv";

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day02.txt")?;
    let program = input.trim();

    println!("Part 1: {}", part1(program)?);
    // println!("Part 2: {}", part2(program));

    Ok(())
}

/// Part 1 - Find the distance the robot travels for this program
fn part1(program: &str) -> Result<usize, String> {
    traverse(PATTERN, program)
}

/// Part 2 - Not implemented yet!
#[expect(dead_code)]
fn part2(_program: &str) -> usize {
    todo!()
}

/// Returns the distance travelled when following `program` along the repeating
/// `pattern`.
///
/// # Errors
///
/// Returns an error if `pattern` is empty, or if `program` contains a
/// character that isn't in `pattern`.
fn traverse(pattern: &str, program: &str) -> Result<usize, String> {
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

#[cfg(test)]
mod test {
    use super::*;

    // A made-up pattern, so the tests don't depend on the puzzle text.
    // Waypoints and their distances: a=0 b=1 c=2 a=3 b=4 c=5 a=6 ...
    const ABC: &str = "abc";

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
}
