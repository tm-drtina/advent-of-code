pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 285, include_str!("input.txt")),
        (part1_example1, 5, include_str!("input.example1.txt")),
        (part1_example2, 30, include_str!("input.example2.txt")),
    );

    aoc_test_suite!(
        super::part2::run,
        (part2_main, 912, include_str!("input.txt")),
        (part2_example3, 6, include_str!("input.example3.txt")),
        (part2_example4, 5, include_str!("input.example4.txt")),
        (part2_example5, 196, include_str!("input.example5.txt")),
    );
}
