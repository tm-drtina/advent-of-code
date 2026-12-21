use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use crate::utils::map::Map;
use crate::utils::point::{Dir, Point2D};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Piece {
    Acc,
    Next,
}
type Node = (Piece, (Dir, usize));
type Graph = BTreeMap<Node, Vec<(Node, usize)>>;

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
        const SEAM_STEP: usize = 1;
        let dir1 = kind.dir_prev();
        let dir2 = kind.dir_next();

        fn add_edge(graph: &mut Graph, a: Node, b: Node, len: usize) {
            graph.entry(a).or_default().push((b, len));
            graph.entry(b).or_default().push((a, len));
        }

        let mut graph = Graph::new();
        for (path, &len) in acc.iter() {
            add_edge(
                &mut graph,
                (Piece::Acc, path.start),
                (Piece::Acc, path.end),
                len,
            );
        }
        for (path, &len) in p2 {
            add_edge(
                &mut graph,
                (Piece::Next, path.start),
                (Piece::Next, path.end),
                len,
            );
        }
        let seam: Vec<usize> = graph
            .keys()
            .filter(|(piece, (dir, _))| *piece == Piece::Acc && *dir == dir1)
            .map(|(_, (_, index))| *index)
            .filter(|index| graph.contains_key(&(Piece::Next, (dir2, *index))))
            .collect();
        for index in seam {
            add_edge(
                &mut graph,
                (Piece::Acc, (dir1, index)),
                (Piece::Next, (dir2, index)),
                SEAM_STEP,
            );
        }

        // Label on the merged piece's outer edge; None for openings on the seam.
        let outer = |(piece, (dir, index)): Node| -> Option<(Dir, usize)> {
            match piece {
                Piece::Acc if dir == dir1 => None,
                Piece::Acc => Some((dir, index)),
                Piece::Next if dir == dir2 => None,
                Piece::Next if dir == dir1 => Some((dir, index)),
                Piece::Next => Some((dir, index + offset)),
            }
        };

        let mut result = BTreeMap::new();
        for &source in graph.keys() {
            let Some(from) = outer(source) else { continue };
            let mut dist = BTreeMap::<Node, usize>::new();
            let mut queue = BinaryHeap::from([Reverse((0usize, source))]);
            while let Some(Reverse((d, node))) = queue.pop() {
                if dist.contains_key(&node) {
                    continue;
                }
                dist.insert(node, d);
                for &(next, len) in &graph[&node] {
                    if !dist.contains_key(&next) {
                        queue.push(Reverse((d + len, next)));
                    }
                }
            }
            for (node, d) in dist {
                if node == source {
                    continue;
                }
                if let Some(to) = outer(node) {
                    result.insert(Path::new(from, to), d);
                }
            }
        }
        *acc = result;
    }

    fn merge_row(&self, c: char, y: usize, i: usize) -> BTreeMap<Path, usize> {
        let prev = &self.memory[i - 1];
        let map = &self.rooms[&c].recursive;
        let mut acc = prev[map.at(Point2D { x: 0, y })].clone();
        for x in 1..map.width() {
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
        for y in 1..map.height() {
            let row = self.merge_row(c, y, i);
            Self::merge(
                &mut acc,
                &row,
                Merge::Vertical,
                map.height().pow(i as u32 - 1) * y,
            );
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

    *puzzle.memory[recurse + 1][&'T']
        .iter()
        .filter(|(path, _len)| match (path.start.0, path.end.0) {
            (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => true,
            _ => false,
        })
        .min_by_key(|(_path, len)| **len)
        .unwrap()
        .1
}
