pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 3926, include_str!("input.txt")),
        (part1_example1, 16, "obbvb"),
        (part1_example2, 11, "roygbv"),
        (part1_example3, 30, "vbgyor"),
        (part1_example4, 35, "vvvvvv"),
    );

    aoc_test_suite!(
        super::part2::run,
        (part2_main, 6259, include_str!("input.txt")),
        (part2_example1, 32, "rybryb"),
        (part2_example2, 33, "vrvbvg"),
        (part2_example3, 55, "groovyyoyo"),
        (part2_example4, 103, "roygbvroygbvroygbv"),
    );
}
