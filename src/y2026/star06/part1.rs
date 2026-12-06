use std::collections::{HashMap, HashSet};

use num::integer::Roots;

pub(super) struct Map {
    pub(super) size: usize,
    pub(super) values: Vec<Vec<u32>>,
}
impl Map {
    pub(super) fn new(input: &str) -> Self {
        Self::from_edges(&Self::parse_edges(input))
    }

    fn parse_edges(input: &str) -> HashMap<u32, Vec<u32>> {
        let mut edges: HashMap<u32, Vec<u32>> = HashMap::new();
        for line in input.lines() {
            let (src, pts) = line.split_once('-').unwrap();
            let src = src.parse().unwrap();
            for dst in pts.split(',') {
                let dst = dst.parse().unwrap();
                edges.entry(src).or_default().push(dst);
                edges.entry(dst).or_default().push(src);
            }
        }
        edges
    }

    fn from_edges(edges: &HashMap<u32, Vec<u32>>) -> Self {
        let size = edges.len().sqrt();
        debug_assert_eq!(size * size, edges.len());

        let mut values: Vec<Vec<u32>> = Vec::with_capacity(size);
        let mut used = HashSet::new();
        {
            // TOP line compute
            let mut topline = Vec::with_capacity(size);
            let corner = *edges.iter().find(|(_, e)| e.len() == 2).unwrap().0;
            topline.push(corner);
            used.insert(corner);
            let corner_plus_one = edges[&corner][0];
            topline.push(corner_plus_one);
            used.insert(corner_plus_one);
            for i in 2..size {
                let next = *edges[&topline[i - 1]]
                    .iter()
                    .find(|n| **n != topline[i - 2] && edges[*n].len() <= 3)
                    .unwrap();
                topline.push(next);
                used.insert(next);
            }
            values.push(topline);
        }

        for i in 1..size {
            let mut line = Vec::with_capacity(size);
            for j in 0..size {
                let up = values[i - 1][j];
                let next = *edges[&up].iter().find(|n| !used.contains(*n)).unwrap();
                line.push(next);
                used.insert(next);
            }
            values.push(line);
        }

        Self { size, values }
    }

    fn mid(&self) -> u32 {
        self.values[self.size / 2][self.size / 2]
    }
}

pub fn run(input: &str) -> u32 {
    Map::new(input).mid()
}
