use std::collections::HashSet;

use super::part1::{Point, Puzzle, Tile};
use crate::utils::point::Dir;

impl Puzzle {
    fn step(&self, robots: &[Point], dir: Dir) -> Option<Vec<Point>> {
        let mut res = Vec::with_capacity(robots.len());
        for r in robots {
            let n = r.try_step_dir(dir)?;
            match self.map.at(n) {
                Tile::Path | Tile::Robot | Tile::Shelter => res.push(n),
                Tile::Crystal => res.push(*r),
            }
        }
        Some(res)
    }

    fn all_steps_to_shelter(&self) -> usize {
        let mut visited = HashSet::new();
        visited.insert(self.robots.clone());
        let mut curr = HashSet::new();
        curr.insert(self.robots.clone());
        for i in 1.. {
            let mut next = HashSet::new();
            for robots in curr {
                for dir in [Dir::Top, Dir::Right, Dir::Bottom, Dir::Left] {
                    if let Some(n) = self.step(&robots, dir) {
                        if visited.contains(&n) {
                            continue;
                        }
                        if n.iter().all(|pt| matches!(self.map.at(*pt), Tile::Shelter)) {
                            return i;
                        }
                        next.insert(n.clone());
                        visited.insert(n);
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
            puzzle.all_steps_to_shelter()
        })
        .product()
}
