use std::collections::HashSet;

use crate::utils::map::Map;
use crate::utils::point::Point2D;

pub(super) type Point = Point2D<usize>;

pub(super) enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}
impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => unreachable!(),
        }
    }
}

pub(super) struct Puzzle {
    pub(super) map: Map<Tile>,
    pub(super) robots: Vec<Point>,
}
impl From<&str> for Puzzle {
    fn from(value: &str) -> Self {
        let mut robots = Vec::new();
        let map = Map::from_str(value, |ch, x, y| {
            let tile = Tile::from(ch);
            if matches!(tile, Tile::Robot) {
                robots.push(Point { x, y });
            }
            tile
        });
        Self { map, robots }
    }
}
impl Puzzle {
    fn steps_to_shelter(&self, start: Point) -> usize {
        let mut visited = HashSet::new();
        visited.insert(start);
        let mut curr = HashSet::new();
        curr.insert(start);
        for i in 1.. {
            let mut next = HashSet::new();
            for pt in curr {
                for n in self.map.four_neighborhood(pt) {
                    if visited.contains(&n) {
                        continue;
                    }
                    match self.map.at(n) {
                        Tile::Path => {
                            next.insert(n);
                            visited.insert(n);
                        }
                        Tile::Shelter => {
                            return i;
                        }
                        Tile::Crystal | Tile::Robot => {}
                    }
                }
            }
            curr = next;
        }
        unreachable!()
    }
}

pub fn run(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|puzzle| {
            let puzzle = Puzzle::from(puzzle);
            puzzle
                .robots
                .iter()
                .map(|r| puzzle.steps_to_shelter(*r))
                .sum::<usize>()
        })
        .product()
}
