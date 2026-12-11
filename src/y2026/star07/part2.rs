use std::collections::{HashMap, HashSet};
use std::iter::once;

use itertools::Itertools;

use super::part1::{Located, Locations};
use crate::utils::point::Point2D;
use crate::utils::{Fraction, LinearSystem};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point {
    x: Fraction,
    y: Fraction,
}
impl From<Point2D<isize>> for Point {
    fn from(value: Point2D<isize>) -> Self {
        Self {
            x: value.x.into(),
            y: value.y.into(),
        }
    }
}
impl std::ops::Neg for Point {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}
impl std::ops::Mul<isize> for Point {
    type Output = Self;

    fn mul(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}
impl std::ops::Div<isize> for Point {
    type Output = Self;

    fn div(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}
impl std::ops::Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

fn construct_linear_system(
    value: HashMap<&str, HashSet<Located>>,
) -> LinearSystem<'_, isize, Point> {
    let mut vars: Vec<&str> = value
        .iter()
        .flat_map(|(key, locations)| {
            locations
                .iter()
                .flat_map(|loc| match loc {
                    Located::At(_) => Vec::new(),
                    Located::Next(s, _) => vec![*s],
                    Located::Between(a, b) => vec![*a, *b],
                })
                .chain(once(*key))
        })
        .unique()
        .collect();
    let pos = vars.iter().position(|x| *x == "X").unwrap();
    vars.swap(0, pos);

    let mut ls = LinearSystem::new(vars);
    for (key, locations) in value {
        for loc in locations {
            match loc {
                Located::At(point) => {
                    ls.add_row([(key, 1)].into_iter(), point.into());
                }
                Located::Next(next, point) => {
                    ls.add_row([(key, 1), (next, -1)].into_iter(), point.into());
                }
                Located::Between(a, b) => {
                    ls.add_row(
                        [(key, -2), (a, 1), (b, 1)].into_iter(),
                        Point {
                            x: 0.into(),
                            y: 0.into(),
                        },
                    );
                }
            }
        }
    }

    ls
}

pub fn run(input: &'static str) -> Point2D<isize> {
    let mut ls = construct_linear_system(Locations::from(input).0);
    ls.solve();
    let pt = ls.get_value("X");
    Point2D {
        x: pt.x.try_to_int().unwrap(),
        y: pt.y.try_to_int().unwrap(),
    }
}
