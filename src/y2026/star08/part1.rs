pub(super) struct Puzzle {
    seed: &'static str,
    pub(super) start: usize,
    pub(super) length: usize,
}
impl From<&'static str> for Puzzle {
    fn from(value: &'static str) -> Self {
        let mut lines = value.lines();

        let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
        let start = lines
            .next()
            .unwrap()
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap();
        let length = lines
            .next()
            .unwrap()
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap();
        Self {
            seed,
            start,
            length,
        }
    }
}
impl Puzzle {
    pub(super) fn char_at(&self, n: usize) -> char {
        if n <= self.seed.len() {
            return self.seed.chars().nth(n - 1).unwrap();
        }
        for i in 1.. {
            let len = i * (1 + i) / 2;
            if n <= self.seed.len() + len {
                let k = self.seed.len() + len - n;
                return self.char_at(i + k);
            }
        }
        unreachable!();
    }
}

pub fn run(input: &'static str) -> String {
    let puzzle = Puzzle::from(input);
    (puzzle.start..)
        .take(puzzle.length)
        .map(|n| puzzle.char_at(n))
        .collect()
}
