use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::utils::map::Map;
use crate::utils::point::{Dir, Point2D};

struct Room {
    name: char,
    recursive: Map<char>,
    mundane: Map<bool>,
}

impl From<&str> for Room {
    fn from(value: &str) -> Self {
        let (name, value) = value.split_once("\":\n\n").unwrap();
        let name = name.strip_prefix("Room \"").unwrap();
        let name = name.chars().next().unwrap();
        let (recursive, mundane) = value.split_once("\n\n").unwrap();
        let recursive = Map::from_str(recursive, |c, _, _| c);
        let mundane = Map::from_str(mundane, |c, _, _| c == '.');
        Self {
            name,
            recursive,
            mundane,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Merge {
    Horizontal,
    Vertical,
}
impl Merge {
    fn dir_prev(self) -> Dir {
        match self {
            Merge::Horizontal => Dir::Right,
            Merge::Vertical => Dir::Bottom,
        }
    }
    fn dir_next(self) -> Dir {
        match self {
            Merge::Horizontal => Dir::Left,
            Merge::Vertical => Dir::Top,
        }
    }
}

struct Puzzle {
    rooms: BTreeMap<char, Room>,
    memory: Vec<BTreeMap<char, BTreeMap<Path, usize>>>,
}
impl From<&str> for Puzzle {
    fn from(value: &str) -> Self {
        let rooms: BTreeMap<char, Room> = value
            .split("\n\n\n")
            .map(Room::from)
            .map(|r| (r.name, r))
            .collect();
        let memory = vec![
            rooms
                .iter()
                .map(|(k, c)| (*k, Self::mundane_to_paths(&c.mundane)))
                .collect(),
        ];
        Self { rooms, memory }
    }
}
impl Puzzle {
    fn mundane_to_paths(map: &Map<bool>) -> BTreeMap<Path, usize> {
        let mut paths = BTreeMap::new();

        for (start_dir, start) in [
            (
                Dir::Left,
                Point2D {
                    x: 0,
                    y: map.height() / 2,
                },
            ),
            (
                Dir::Right,
                Point2D {
                    x: map.width() - 1,
                    y: map.height() / 2,
                },
            ),
            (
                Dir::Top,
                Point2D {
                    x: map.width() / 2,
                    y: 0,
                },
            ),
            (
                Dir::Bottom,
                Point2D {
                    x: map.width() / 2,
                    y: map.height() - 1,
                },
            ),
        ] {
            map.bfs(start, 0, |_from, from_meta, val, to| {
                if !val {
                    None
                } else {
                    if to.x == 0 {
                        paths.insert(Path::new((start_dir, 0), (Dir::Left, 0)), *from_meta + 1);
                    }
                    if to.x == map.width() - 1 {
                        paths.insert(Path::new((start_dir, 0), (Dir::Right, 0)), *from_meta + 1);
                    }
                    if to.y == 0 {
                        paths.insert(Path::new((start_dir, 0), (Dir::Top, 0)), *from_meta + 1);
                    }
                    if to.y == map.height() - 1 {
                        paths.insert(Path::new((start_dir, 0), (Dir::Bottom, 0)), *from_meta + 1);
                    }
                    Some(*from_meta + 1)
                }
            });
        }

        paths
    }

    fn populate_cache(&mut self, depth: usize) {
        let keys = self.rooms.keys().copied().collect::<Vec<_>>();
        for i in 1..=depth {
            for key in &keys {
                self.compute_step(i, *key);
            }
        }
    }

    fn merge(
        acc: &mut BTreeMap<Path, usize>,
        p2: &BTreeMap<Path, usize>,
        kind: Merge,
        offset: usize,
    ) {
        let dir1 = kind.dir_prev();
        let dir2 = kind.dir_next();

        let mut connecting = Vec::new();
        acc.retain(|path1, len| {
            if path1.start.0 == dir1 || path1.end.0 == dir1 {
                connecting.push((*path1, *len));
                false
            } else {
                true
            }
        });
        for (path1, len) in connecting {
            let starts: Vec<((Dir, usize), usize)> = if path1.start.0 == dir1 {
                p2.iter()
                    .filter_map(|(path2, len2)| {
                        // todo len + 1
                        if path2.start == (dir2, path1.start.1) {
                            Some((path2.end, *len2))
                        } else if path2.end == (dir2, path1.start.1) {
                            Some((path2.start, *len2))
                        } else {
                            None
                        }
                    })
                    .map(|((dir, index), len)| {
                        if dir == dir1 || dir == dir2 {
                            ((dir, index), len)
                        } else {
                            ((dir, index + offset), len)
                        }
                    })
                    .collect()
            } else {
                vec![(path1.start, 0)]
            };
            let ends: Vec<((Dir, usize), usize)> = if path1.end.0 == dir1 {
                p2.iter()
                    .filter_map(|(path2, len2)| {
                        // todo len + 1
                        if path2.start == (dir2, path1.end.1) {
                            Some((path2.end, *len2))
                        } else if path2.end == (dir2, path1.end.1) {
                            Some((path2.start, *len2))
                        } else {
                            None
                        }
                    })
                    .map(|((dir, index), len)| {
                        if dir == dir1 || dir == dir2 {
                            ((dir, index), len)
                        } else {
                            ((dir, index + offset), len)
                        }
                    })
                    .collect()
            } else {
                vec![(path1.end, 0)]
            };
            for (start, l1) in starts {
                for (end, l2) in ends.iter().copied() {
                    let path = Path::new(start, end);
                    let total = l1 + l2 + len;
                    match acc.entry(path) {
                        Entry::Vacant(e) => {
                            e.insert(total);
                        }
                        Entry::Occupied(mut e) => {
                            if *e.get() > total {
                                e.insert(total);
                            }
                        }
                    };
                }
            }
        }
        acc.extend(p2.iter().filter_map(|(path2, &len2)| {
            let start = match path2.start.0 {
                x if x == dir2 => return None,
                x if x == dir1 => path2.start,
                x => (x, path2.start.1 + offset),
            };
            let end = match path2.end.0 {
                x if x == dir2 => return None,
                x if x == dir1 => path2.end,
                x => (x, path2.end.1 + offset),
            };
            Some((Path::new(start, end), len2))
        }));
    }

    fn merge_row(&self, c: char, y: usize, i: usize) -> BTreeMap<Path, usize> {
        eprintln!("merge_row: {c} {y} {i}");
        let prev = &self.memory[i - 1];
        let map = &self.rooms[&c].recursive;
        let mut acc = prev[map.at(Point2D { x: 0, y })].clone();
        for x in 1..map.width() {
            eprintln!("mid row: {acc:?}");
            Self::merge(
                &mut acc,
                &prev[map.at(Point2D { x, y })],
                Merge::Horizontal,
                map.width().pow(i as u32 - 1) * x,
            );
        }
        acc
    }

    fn compute_step(&mut self, i: usize, c: char) {
        if self.memory.len() <= i {
            self.memory.resize(i + 1, BTreeMap::new());
        }
        let map = &self.rooms[&c].recursive;

        let mut acc = self.merge_row(c, 0, i);
        eprintln!("row: {acc:?}");
        for y in 1..map.height() {
            let row = self.merge_row(c, y, i);
            Self::merge(&mut acc, &row, Merge::Vertical, map.height().pow(i as u32 - 1) * y);
        }

        self.memory[i].insert(c, acc);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Path {
    start: (Dir, usize),
    end: (Dir, usize),
}
impl Path {
    fn new(mut start: (Dir, usize), mut end: (Dir, usize)) -> Self {
        if end > start {
            std::mem::swap(&mut start, &mut end);
        }
        Self { start, end }
    }
}

pub fn run(input: &str, recurse: usize) -> usize {
    let mut puzzle = Puzzle::from(input);
    puzzle.populate_cache(recurse);
    puzzle.compute_step(recurse + 1, 'T');

    for (i, r) in puzzle.memory.iter().enumerate() {
        eprintln!("{i}: {r:?}");
    }

    0
}
