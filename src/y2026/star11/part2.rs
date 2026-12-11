use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::part1::Condition;
use crate::y2026::star11::part1::{Instruction, Operation};

#[allow(non_camel_case_types)]
type int = isize;

impl Operation {
    fn apply_range(self, range: Range) -> Range {
        match self {
            Operation::Add(n) => {
                let n = n as int;
                Range(range.0.saturating_add(n), range.1.saturating_add(n))
            }
            Operation::SubFrom(n) => {
                let n = n as int;
                Range(
                    n.saturating_sub(range.1).saturating_add(1),
                    n.saturating_sub(range.0).saturating_add(1),
                )
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct Range(int, int);
impl Range {
    fn conflicts(self, other: Self) -> bool {
        self.contains(other)
            || other.contains(self)
            || other.contains_i(self.0)
            || self.contains_i(other.0)
    }
    fn contains_i(self, other: int) -> bool {
        self.0 <= other && self.1 > other
    }
    fn contains(self, other: Self) -> bool {
        self.0 <= other.0 && self.1 >= other.1
    }
}

#[derive(Debug)]
struct RangeMerger(BTreeMap<Range, usize>);
impl RangeMerger {
    fn new() -> Self {
        Self(BTreeMap::new())
    }

    fn add_range(&mut self, range: Range, v1: usize) {
        let conflicting = self
            .0
            .extract_if(.., |k, _| range.conflicts(*k))
            .collect::<Vec<_>>();

        let Range(mut r1_min, r1_max) = range;
        for (Range(r2_min, r2_max), v2) in conflicting {
            let min = match r1_min.cmp(&r2_min) {
                Ordering::Less => {
                    self.0.insert(Range(r1_min, r2_min), v1);
                    r2_min
                }
                Ordering::Equal => r1_min,
                Ordering::Greater => {
                    self.0.insert(Range(r2_min, r1_min), v2);
                    r1_min
                }
            };
            let max = match r1_max.cmp(&r2_max) {
                Ordering::Less => {
                    self.0.insert(Range(r1_max, r2_max), v2);
                    r1_max
                }
                Ordering::Equal => r1_max,
                Ordering::Greater => r2_max,
            };
            r1_min = max;
            self.0.insert(Range(min, max), v1 + v2);
        }
        if r1_min < r1_max {
            self.0.insert(Range(r1_min, r1_max), v1);
        }
    }
}

pub fn run(input: &str) -> usize {
    let mut init = RangeMerger::new();
    init.add_range(Range(int::MIN, int::MAX), 1);

    let res = input.lines().map(Instruction::from).fold(init, |prev, i| {
        let mut res = RangeMerger::new();
        for (range, value) in prev.0 {
            match i.condition {
                Condition::GT(n) => {
                    let n = n as int;
                    if n >= range.1 - 1 {
                        res.add_range(range, value);
                    } else if n < range.0 {
                        res.add_range(i.op.apply_range(range), value);
                    } else {
                        res.add_range(Range(range.0, n + 1), value);
                        res.add_range(i.op.apply_range(Range(n + 1, range.1)), value);
                    }
                }
                Condition::LT(n) => {
                    let n = n as int;
                    if n <= range.0 {
                        res.add_range(range, value);
                    } else if n >= range.1 {
                        res.add_range(i.op.apply_range(range), value);
                    } else {
                        res.add_range(i.op.apply_range(Range(range.0, n)), value);
                        res.add_range(Range(n, range.1), value);
                    }
                }
                Condition::Any => {
                    res.add_range(i.op.apply_range(range), value);
                }
            }
        }
        res
    });

    for (r, val) in res.0 {
        if r.contains_i(2026) {
            return val;
        }
    }
    unreachable!("no matching interval found")
}
