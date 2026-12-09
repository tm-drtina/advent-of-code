use super::part1::Puzzle;

pub fn run(input: &'static str) -> String {
    let puzzle = Puzzle::from(input);
    (puzzle.start + 100_000_000_000_000..)
        .take(puzzle.length)
        .map(|n| puzzle.char_at(n))
        .collect()
}
