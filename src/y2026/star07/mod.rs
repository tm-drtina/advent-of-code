pub mod part1;
// pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;
    use crate::utils::point::Point2D;

    aoc_test_suite!(
        super::part1::run,
        (
            part1_main,
            Point2D { x: 19811, y: 18879 },
            include_str!("input.txt")
        ),
        (
            part1_example1,
            Point2D { x: 10185, y: 13797 },
            include_str!("input.example1.txt")
        ),
    );

    /*aoc_test_suite!(
        super::part2::run,
        (part2_main, 369, include_str!("input.txt")),
        (part2_example1, 3, include_str!("input.example1.txt")),
        (part2_example2, 6, include_str!("input.example2.txt")),
    );*/
}
