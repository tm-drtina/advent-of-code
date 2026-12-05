use crate::utils::point::Point2D;

fn is_valid(points: &[Point2D<usize>], p1: Point2D<usize>, p2: Point2D<usize>) -> bool {
    debug_assert!(p1.y <= p2.y);
    debug_assert!(p1.x < p2.x);

    let x_diff = p2.x - p1.x;
    let y_diff = p2.y - p1.y;

    let Some(p3x) = p2.x.checked_sub(y_diff) else {
        return false;
    };
    let p3y = p2.y + x_diff;
    if !points.contains(&Point2D { x: p3x, y: p3y }) {
        return false;
    }

    let Some(p4x) = p1.x.checked_sub(y_diff) else {
        return false;
    };
    let p4y = p1.y + x_diff;
    points.contains(&Point2D { x: p4x, y: p4y })
}

pub fn run(input: &str) -> usize {
    let points = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.bytes().enumerate().filter_map(move |(x, b)| match b {
                b'.' => None,
                b'#' => Some(Point2D { x, y }),
                _ => unreachable!(),
            })
        })
        .collect::<Vec<_>>();

    points
        .iter()
        .enumerate()
        .map(|(i, p1)| {
            points[i..]
                .iter()
                .skip(1)
                .filter(|p| p.x > p1.x)
                .filter(|p2| is_valid(&points, *p1, **p2))
                .count()
        })
        .sum()
}
