pub mod part1;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (part1_main, 880280834374996, include_str!("input.txt"), 8),
        (part1_example1, 19472200, include_str!("input.example1.txt"), 8),
        (part1_example2, 40, include_str!("input.example1.txt"), 0),
    );
}
