#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Any,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl From<u8> for Color {
    fn from(value: u8) -> Self {
        match value {
            b'?' => Self::Any,
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => unreachable!(),
        }
    }
}

pub(super) struct Barcode(Vec<Color>);
impl From<&str> for Barcode {
    fn from(s: &str) -> Self {
        Self(s.bytes().map(Color::from).collect())
    }
}

impl Barcode {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_repeating(&self, n: usize) -> bool {
        let mut pattern = Vec::new();
        pattern.resize(n, Color::Any);

        (0..self.len()).all(|i| match (&mut pattern[i % n], self.0[i]) {
            (_, Color::Any) => true,
            (p @ Color::Any, c) => {
                *p = c;
                true
            }
            (x, y) => *x == y,
        })
    }
}

pub fn run(input: &str) -> usize {
    input
        .lines()
        .map(|line| {
            let barcode = Barcode::from(line);
            (1..barcode.len())
                .find(|&n| barcode.is_repeating(n))
                .unwrap_or(barcode.len())
        })
        .sum()
}
