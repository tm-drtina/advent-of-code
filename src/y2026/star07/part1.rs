use std::collections::{HashMap, HashSet};
use std::iter::once;

pub(super) type Point = crate::utils::point::Point2D<isize>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Located {
    At(Point),
    Next(&'static str, Point),
    Between(&'static str, &'static str),
}

pub(super) struct Locations(pub(super) HashMap<&'static str, HashSet<Located>>);

impl From<&'static str> for Locations {
    fn from(value: &'static str) -> Self {
        let mut locations: HashMap<&str, HashSet<Located>> = HashMap::new();
        for line in value.lines() {
            let (key, line) = line.split_once(" is ").unwrap();
            match line {
                x if let Some(pt) = x.strip_prefix("at ") => {
                    let (x, y) = pt.split_once(',').unwrap();
                    let x = x.parse().unwrap();
                    let y = y.parse().unwrap();
                    locations
                        .entry(key)
                        .or_default()
                        .insert(Located::At(Point { x, y }));
                }
                x if let Some(pt) = x.strip_prefix("between ") => {
                    let (x, y) = pt.split_once(" and ").unwrap();
                    locations
                        .entry(key)
                        .or_default()
                        .insert(Located::Between(x, y));
                }
                _ => {
                    let (pt, k) = line.split_once(" from ").unwrap();
                    let (x, y) = pt.split_once(',').unwrap();

                    let x = x.parse().unwrap();
                    let y = y.parse().unwrap();
                    locations
                        .entry(key)
                        .or_default()
                        .insert(Located::Next(k, Point { x, y }));
                }
            }
        }
        Self(locations)
    }
}

impl Locations {
    fn resolve(&mut self, key: &'static str) -> Point {
        // TODO: the last [0] is wrong, but works
        match *self.0[key].iter().next().unwrap() {
            Located::At(pt) => pt,
            Located::Next(n, diff) => {
                let n = self.resolve(n);
                let res = Point {
                    x: n.x + diff.x,
                    y: n.y + diff.y,
                };
                self.0.insert(key, once(Located::At(res)).collect());
                res
            }
            Located::Between(a, b) => {
                let a = self.resolve(a);
                let b = self.resolve(b);
                let res = Point {
                    x: a.x.midpoint(b.x),
                    y: a.y.midpoint(b.y),
                };
                self.0.insert(key, once(Located::At(res)).collect());
                res
            }
        }
    }
}

pub fn run(input: &'static str) -> Point {
    Locations::from(input).resolve("SHOVEL")
}
