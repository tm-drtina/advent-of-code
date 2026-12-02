#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[repr(u8)]
pub(super) enum Waypoint {
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Red = 6,
}
impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!("Invalid char"),
        }
    }
}
impl Waypoint {
    fn dist(self, next: Self) -> usize {
        if next > self {
            (next as u8 - self as u8) as usize
        } else {
            (6 + next as u8 - self as u8) as usize
        }
    }

    pub(super) fn path_dist(iter: impl Iterator<Item = Self>) -> usize {
        iter.fold((0, Waypoint::Red), |(dist, curr), next| {
            (dist + curr.dist(next), next)
        })
        .0
    }
}

pub fn run(input: &str) -> usize {
    Waypoint::path_dist(input.trim().chars().map(Waypoint::from))
}
