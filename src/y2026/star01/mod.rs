pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 125968030, include_str!("input.txt")),
        (part1_example1, 186276, include_str!("input.example1.txt")),
    );

    aoc_test_suite!(
        super::part2::run,
        (part2_main, 40129375, include_str!("input.txt")),
        (part2_example1, 193050, include_str!("input.example1.txt")),
    );
}
