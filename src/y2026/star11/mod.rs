pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 5083369, include_str!("input.txt")),
        (part1_example1, 3545, include_str!("input.example1.txt")),
    );

    aoc_test_suite!(
        super::part2::run,
        (part2_main, 175503000579814, include_str!("input.txt")),
        (part2_example1, 40, include_str!("input.example1.txt")),
    );
}
