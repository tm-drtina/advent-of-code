use anyhow::{Result, anyhow};

use super::part1::Puzzle;

pub fn run(input: &str) -> Result<u64> {
    let puzzle: Puzzle = input.parse()?;
    puzzle
        .initial_seeds
        .as_chunks::<2>()
        .0
        .iter()
        .map(|a| a[0]..a[0] + a[1])
        .map(|s| puzzle.min_by_map(s))
        .min()
        .ok_or(anyhow!("No initial seeds"))
}
