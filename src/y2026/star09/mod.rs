pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 7949369805, include_str!("input.txt")),
        (part1_example1, 290521, include_str!("input.example1.txt")),
        (part1_example2, 1853455, include_str!("input.example2.txt")),
    );

    aoc_test_suite!(
        super::part2::run,
        (part2_main, 8699156735, include_str!("input.txt")),
        (part2_example1, 662985, include_str!("input.example1.txt")),
        (part2_example2, 2663193, include_str!("input.example2.txt")),
    );
}
