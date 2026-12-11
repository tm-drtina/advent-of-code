pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 46953553920, include_str!("input.txt")),
        (part1_example1, 48384, include_str!("input.example1.txt")),
    );

    aoc_test_suite!(
        super::part2::run,
        // SLOOOOOOOOOOOW ~160s
        (part2_main, 1083440000, include_str!("input.txt")),
        (
            part2_example1,
            21 * 16 * 34,
            include_str!("input.example1.txt")
        ),
    );
}
