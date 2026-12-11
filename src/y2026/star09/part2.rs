use std::collections::HashSet;

use super::part1::{Board, DIRS, Tile};

impl Board {
    fn is_resolved(&self) -> bool {
        !self
            .0
            .iter_values()
            .any(|(_, t)| matches!(t, Tile::Damaged))
    }

    fn has_cycle(&self) -> bool {
        let unobstructed = self
            .0
            .iter_values()
            .filter(|(_, t)| !matches!(t, Tile::Obstruction))
            .count();

        let start_candidates = self
            .0
            .iter_values()
            .filter(|(_, t)| !matches!(t, Tile::Obstruction | Tile::Damaged));
        let mut visited = HashSet::new();

        'outer: for (start, t) in start_candidates {
            if visited.contains(&start) {
                continue;
            }

            let mut prev = start;
            let mut curr = prev
                .try_step_dir(DIRS[t.connects().iter().position(|x| *x).unwrap()])
                .unwrap();
            visited.insert(prev);
            visited.insert(curr);

            let mut i = 1;
            while curr != start {
                let t = self.0.at(curr);
                if matches!(t, Tile::Damaged) {
                    continue 'outer;
                }

                let next = t
                    .connects()
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| **d)
                    .map(|(i, _)| curr.try_step_dir(DIRS[i]).unwrap())
                    .find(|pt| *pt != prev)
                    .unwrap();

                visited.insert(next);
                prev = curr;
                curr = next;
                i += 1;
            }
            if unobstructed != i {
                return true;
            }
        }
        false
    }

    fn resolve_full(self) -> Option<Self> {
        if self.has_cycle() {
            return None;
        }
        if self.is_resolved() {
            return Some(self);
        }
        let point = self
            .0
            .iter_values()
            .find(|(_, t)| matches!(t, Tile::Damaged))
            .unwrap()
            .0;
        for t in self.valid_values(point) {
            let mut clone = self.clone();
            clone.0.set(point, t);
            clone.resolve_simple();
            if let Some(board) = clone.resolve_full() {
                return Some(board);
            }
        }
        None
    }
}
impl std::fmt::Debug for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (pt, t) in self.0.iter_values() {
            if pt.x == 0 {
                f.write_str("\n")?;
            }
            f.write_fmt(format_args!("{t:?}"))?;
        }
        f.write_str("\n")
    }
}

pub fn run(input: &str) -> u64 {
    let mut board = Board::from(input);
    board.resolve_simple();
    let board = board.resolve_full().unwrap();
    board.total_time()
}
