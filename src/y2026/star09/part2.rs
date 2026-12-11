use crate::y2026::star09::part1::{Board, DIRS, Tile};

impl Board {
    fn is_resolved(&self) -> bool {
        !self
            .0
            .iter_values()
            .any(|(_, t)| matches!(t, Tile::Damaged))
    }

    fn has_cycle(&self) -> bool {
        let (start, t) = self
            .0
            .iter_values()
            .find(|(_, t)| !matches!(t, Tile::Obstruction))
            .unwrap();
        let steps = self
            .0
            .iter_values()
            .filter(|(_, t)| !matches!(t, Tile::Obstruction))
            .count();
        let mut prev = start;
        let mut curr = prev
            .try_step_dir(DIRS[t.connects().iter().position(|x| *x).unwrap()])
            .unwrap();
        let mut i = 1;
        while curr != start {
            let t = self.0.at(curr);

            let next = t
                .connects()
                .iter()
                .enumerate()
                .filter(|(_, d)| **d)
                .map(|(i, _)| curr.try_step_dir(DIRS[i]).unwrap())
                .filter(|pt| *pt != prev)
                .next()
                .unwrap();

            prev = curr;
            curr = next;
            i += 1;
        }
        steps != i
    }

    fn resolve_full(self) -> Option<Self> {
        if self.is_resolved() {
            if self.has_cycle() {
                return None
            } else {
                return Some(self);
            }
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
            match clone.resolve_full() {
                Some(board) => return Some(board),
                None => continue,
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
    eprintln!("{board:?}");
    board.total_time()
}
