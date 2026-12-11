use crate::utils::map::Map;
use crate::utils::point::{Dir, Point2D};

type Point = Point2D<usize>;

pub(super) static DIRS: [Dir; 4] = [Dir::Top, Dir::Right, Dir::Bottom, Dir::Left];
static TILES: [Tile; 6] = [
    Tile::Vertical,
    Tile::Horizontal,
    Tile::DownRight,
    Tile::DownLeft,
    Tile::UpRight,
    Tile::UpLeft,
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}
impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::DownRight,
            '7' => Self::DownLeft,
            'L' => Self::UpRight,
            'J' => Self::UpLeft,
            _ => unreachable!(),
        }
    }
}
impl std::fmt::Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstruction => write!(f, "#"),
            Self::Damaged => write!(f, "."),
            Self::Vertical => write!(f, "|"),
            Self::Horizontal => write!(f, "-"),
            Self::DownRight => write!(f, "F"),
            Self::DownLeft => write!(f, "7"),
            Self::UpRight => write!(f, "L"),
            Self::UpLeft => write!(f, "J"),
        }
    }
}
impl Tile {
    fn print_time(self) -> u64 {
        match self {
            Tile::Obstruction | Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
        }
    }

    pub(super) fn connects(self) -> [bool; 4] {
        match self {
            Tile::Obstruction => [false, false, false, false],
            Tile::Damaged => [true, true, true, true],
            Tile::Vertical => [true, false, true, false],
            Tile::Horizontal => [false, true, false, true],
            Tile::DownRight => [false, true, true, false],
            Tile::DownLeft => [false, false, true, true],
            Tile::UpRight => [true, true, false, false],
            Tile::UpLeft => [true, false, false, true],
        }
    }

    fn is_damaged(self) -> bool {
        matches!(self, Self::Damaged)
    }
}

#[derive(Clone)]
pub(super) struct Board(pub(super) Map<Tile>);
impl From<&str> for Board {
    fn from(value: &str) -> Self {
        Self(Map::from_str(value, |ch, _, _| Tile::from(ch)))
    }
}
impl Board {
    pub(super) fn valid_values(&self, pt: Point) -> Vec<Tile> {
        TILES
            .iter()
            .copied()
            .filter(|t| {
                for (i, dir) in DIRS.iter().copied().enumerate() {
                    if t.connects()[i] {
                        let Some(step) = pt.try_step_dir(dir) else {
                            return false;
                        };
                        let Some(t2) = self.0.try_at(step) else {
                            return false;
                        };
                        if !t2.connects()[(i + 2) % 4] {
                            return false;
                        }
                    } else {
                        let Some(step) = pt.try_step_dir(dir) else {
                            continue;
                        };
                        let Some(t2) = self.0.try_at(step) else {
                            continue;
                        };
                        if t2.is_damaged() {
                            continue;
                        }
                        if t2.connects()[(i + 2) % 4] {
                            return false;
                        }
                    }
                }
                true
            })
            .collect()
    }

    pub(super) fn resolve_simple(&mut self) -> bool {
        let mut has_changed = false;
        loop {
            let updates: Vec<(Point, Tile)> = self
                .0
                .iter_values()
                .filter_map(|(loc, val)| {
                    if !matches!(val, Tile::Damaged) {
                        return None;
                    }

                    let valid = self.valid_values(loc);

                    if valid.len() == 1 {
                        Some((loc, valid[0]))
                    } else {
                        None
                    }
                })
                .collect();
            if updates.is_empty() {
                break;
            }
            has_changed = true;

            for (point, value) in updates {
                self.0.set(point, value);
            }
        }
        has_changed
    }

    pub(super) fn total_time(&self) -> u64 {
        self.0
            .iter_values()
            .map(|(pt, tile)| tile.print_time() * (1 + pt.y as u64 + 1000 * pt.x as u64))
            .sum()
    }
}

pub fn run(input: &str) -> u64 {
    let mut board = Board::from(input);
    board.resolve_simple();
    board.total_time()
}
