//! Day 03: Foggy Forest
//! <https://adventofcode.com/2026/day/3>

use std::{
    error::Error,
    fmt::{self, Display},
    fs,
    str::FromStr,
};

/// Follow the standard structure for the Advent of Code puzzles
///
/// Two separate parts to be solved from the same input. The input is read from
/// a file, and the output is printed to the console.
fn main() -> Result<(), Box<dyn Error>> {
    println!("Day 03 - Foggy Forest");
    println!("=====================");

    let input = fs::read_to_string("inputs/day03.txt")?;

    println!("Part 1: {}", part1(&input)?);
    // println!("Part 2: {}", part2(&input)?);

    Ok(())
}

/// Part 1 - Find the number of squares in the input
fn part1(input: &str) -> Result<usize, String> {
    let grid: Grid = input.parse()?;
    Ok(grid.find_squares())
}

/// Part 2 -
#[expect(dead_code)]
fn part2(_input: &str) -> Result<usize, String> {
    todo!()
}

#[derive(Debug, PartialEq)]
struct Grid {
    width: usize,
    height: usize,
    content: String,
}

impl Grid {
    /// Return the &str at (x, y)
    fn at(&self, x: usize, y: usize) -> Option<&str> {
        if x < self.width && y < self.height {
            let start = y * self.width + x;
            Some(&self.content[start..=start])
        } else {
            None
        }
    }

    fn find_squares(&self) -> usize {
        if cfg!(test) {
            println!("{self}");
        }

        let mut count: usize = 0;

        // Here is all the trees
        let trees = self.find_trees();
        if cfg!(test) {
            println!("Trees: {trees:?}");
        }

        for row in trees.chunk_by(|a, b| a.1 == b.1) {
            if cfg!(test) {
                println!("\n  row: {row:?}");
            }

            for (first, second) in pairs(row) {
                if cfg!(test) {
                    println!("    pair: {first:?}, {second:?}");
                }
                let distance = second.0 - first.0;

                if self.check_possible_square(*first, distance) {
                    count += 1;
                    if cfg!(test) {
                        println!("      found square: {count}");
                    }
                }
            }
        }

        count
    }

    fn check_possible_square(&self, start: (usize, usize), distance: usize) -> bool {
        // Construct the coordinates
        let (x, y) = start;
        let d = distance;

        let c1 = (x, y);
        let c2 = (x + d, y);
        let c3 = (x + d, y + d);
        let c4 = (x, y + d);

        let result = [c1, c2, c3, c4]
            .iter()
            .all(|&(x, y)| self.at(x, y) == Some("#"));

        if cfg!(test) {
            println!("      {:?} {:?} {:?} {:?}: {}", c1, c2, c3, c4, result);
        }

        result
    }

    fn find_trees(&self) -> Vec<(usize, usize)> {
        let mut results: Vec<(usize, usize)> = Vec::new();

        // Scan grid for all trees
        for y in 0..self.height {
            for x in 0..self.width {
                if self.at(x, y) == Some("#") {
                    results.push((x, y));
                }
            }
        }

        results
    }
}

impl FromStr for Grid {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();

        if input.is_empty() {
            return Err("input is empty".to_string());
        }

        let rows: Vec<&str> = input.lines().map(str::trim).collect();
        let height = rows.len();
        let width = rows[0].len();

        if let Some(y) = rows.iter().position(|row| row.len() != width) {
            return Err(format!("row {y} has a different width"));
        }

        // Pack everything in a single string
        let content = rows.concat();

        Ok(Self {
            width,
            height,
            content,
        })
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid ({},{})", self.width, self.height)?;
        for y in 0..self.height {
            let start = y * self.width;
            let end = start + self.width - 1;
            writeln!(f, "| {} |", &self.content[start..=end])?;
        }
        Ok(())
    }
}

/// Returns every pair of items, in order and without repeats.
///
/// For example, `[1, 2, 3]` gives `(1, 2)`, `(1, 3)` and `(2, 3)`.
fn pairs<T>(items: &[T]) -> Vec<(&T, &T)> {
    items
        .iter()
        .enumerate()
        .flat_map(|(i, a)| items[i + 1..].iter().map(move |b| (a, b)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_can_be_parsed() {
        let input = "
            #..
            .#.
        ";

        let grid = input.parse::<Grid>();

        assert!(grid.is_ok());
    }

    #[test]
    fn empty_string_is_not_a_grid() {
        let input = "";

        let grid = input.parse::<Grid>();

        assert!(grid.is_err());
    }

    #[test]
    fn rows_of_different_width_are_not_valid() {
        let input = "
            #.#
            ..
            #.#
        ";

        let grid = input.parse::<Grid>();

        assert_eq!(grid, Err("row 1 has a different width".to_string()));
    }

    #[test]
    fn get_grid_at() {
        let input = "
            01234
            56789
            ###..
            ####.
            #####
        ";

        let grid: Grid = input.parse().unwrap();

        assert_eq!(grid.at(0, 0), Some("0"));
        assert_eq!(grid.at(1, 0), Some("1"));
        assert_eq!(grid.at(0, 1), Some("5"));
        assert_eq!(grid.at(4, 1), Some("9"));

        assert_eq!(grid.at(0, 3), Some("#"));
        assert_eq!(grid.at(4, 3), Some("."));

        assert_eq!(grid.at(0, 5), None);
    }

    #[test]
    fn finds_one_square() {
        // Corners at (1, 0), (4, 0), (4, 3) and (1, 3)
        let input = "
            .#..#.
            #.#...
            ......
            .##.#.
        ";
        let grid: Grid = input.parse().unwrap();

        assert_eq!(grid.find_squares(), 1);
    }

    #[test]
    fn finds_multiple_squares() {
        // Two small squares side by side in the top left corner, and a larger
        // one that shares the tree at (2, 1)
        let input = "
            ###....
            ###..#.
            .......
            #...#..
            ..#..#.
        ";
        let grid: Grid = input.parse().unwrap();

        assert_eq!(grid.find_squares(), 3);
    }

    #[test]
    fn pairs_of_three_items() {
        let items = [(1, 1), (1, 2), (1, 3)];

        let result = pairs(&items);

        assert_eq!(
            result,
            vec![(&(1, 1), &(1, 2)), (&(1, 1), &(1, 3)), (&(1, 2), &(1, 3))]
        );
    }
}
