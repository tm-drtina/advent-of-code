use super::part1::Map;
use crate::utils::point::Point2D;

type Coord = isize;
type Point = Point2D<isize>;

impl Map {
    fn rot90(&self, pt: Point) -> Point {
        let x = self.size as Coord - 1 - pt.y;
        let y = pt.x;
        Point2D { x, y }
    }
    fn flip_x(&self, pt: Point) -> Point {
        let x = pt.x;
        let y = self.size as Coord - 1 - pt.y;
        Point2D { x, y }
    }
    fn flip_y(&self, pt: Point) -> Point {
        let x = self.size as isize - 1 - pt.x;
        let y = pt.y;
        Point2D { x, y }
    }

    fn find_value(&self, value: u32) -> Point {
        self.values
            .iter()
            .enumerate()
            .find_map(|(y, row)| {
                let y = y as Coord;
                let x = row.iter().enumerate().find(|(_x, v)| **v == value)?.0 as Coord;
                Some(Point { x, y })
            })
            .unwrap()
    }
}

fn find_translation(pts: &[Point; 3], target: &[Point; 3]) -> Option<(Coord, Coord)> {
    let res = (target[0].x - pts[0].x, target[0].y - pts[0].y);
    if target[1].x - pts[1].x == res.0
        && target[1].y - pts[1].y == res.1
        && target[2].x - pts[2].x == res.0
        && target[2].y - pts[2].y == res.1
    {
        Some(res)
    } else {
        None
    }
}

pub fn run(input: &str, target_value: u32, target_coords: [Point; 3]) -> Point {
    let map = Map::new(input);

    let mut coords = [map.find_value(1), map.find_value(2), map.find_value(3)];
    let mut target = map.find_value(target_value);

    for _ in 0..4 {
        if let Some((tx, ty)) = find_translation(&coords, &target_coords) {
            return Point2D {
                x: target.x + tx,
                y: target.y + ty,
            };
        }
        let flip_x = coords.map(|pt| map.flip_x(pt));
        if let Some((tx, ty)) = find_translation(&flip_x, &target_coords) {
            let target = map.flip_x(target);
            return Point2D {
                x: target.x + tx,
                y: target.y + ty,
            };
        }
        let flip_y = coords.map(|pt| map.flip_y(pt));
        if let Some((tx, ty)) = find_translation(&flip_y, &target_coords) {
            let target = map.flip_y(target);
            return Point2D {
                x: target.x + tx,
                y: target.y + ty,
            };
        }
        let flip_xy = coords.map(|pt| map.flip_x(map.flip_y(pt)));
        if let Some((tx, ty)) = find_translation(&flip_xy, &target_coords) {
            let target = map.flip_x(map.flip_y(target));
            return Point2D {
                x: target.x + tx,
                y: target.y + ty,
            };
        }

        coords = coords.map(|pt| map.rot90(pt));
        target = map.rot90(target);
    }
    unreachable!()
}
