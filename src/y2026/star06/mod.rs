pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;
    use crate::utils::point::Point2D;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 1024, include_str!("input.txt")),
        (part1_example1, 6, include_str!("input.example1.txt")),
    );

    aoc_test_suite!(
        super::part2::run,
        (
            part2_main,
            Point2D { x: 34, y: 52 },
            include_str!("input.txt"),
            2026,
            [
                Point2D { x: 47, y: 30 },
                Point2D { x: 29, y: 59 },
                Point2D { x: 56, y: 35 },
            ]
        ),
        (
            part2_example1,
            Point2D { x: 12, y: 22 },
            include_str!("input.example1.txt"),
            7,
            [
                Point2D { x: 11, y: 20 },
                Point2D { x: 10, y: 22 },
                Point2D { x: 12, y: 20 },
            ]
        ),
    );
}
