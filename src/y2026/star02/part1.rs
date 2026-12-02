#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[repr(u8)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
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

pub fn run(input: &str) -> usize {
    input.trim().chars().map(Waypoint::from).fold((0, Waypoint::Red), |(dist, curr), next| {
        if next > curr {
            (dist + (next as u8 - curr as u8) as usize, next)
        } else {
            (dist + (6 + next as u8 - curr as u8) as usize, next)
        }
    }).0
}
