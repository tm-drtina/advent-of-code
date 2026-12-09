pub mod part1;
pub mod part2;

#[cfg(test)]
mod tests {
    use crate::aoc_test_suite;

    aoc_test_suite!(
        super::part1::run,
        (
            part1_main,
            "jgbgqwfjgqnkfwbg".to_string(),
            include_str!("input.txt")
        ),
        (
            part1_example1,
            "dceacbed".to_string(),
            include_str!("input.example1.txt")
        ),
    );

    aoc_test_suite!(
        super::part2::run,
        (
            part2_main,
            "kfjqgbwnkffwqgbw".to_string(),
            include_str!("input.txt")
        ),
        (
            part2_example1,
            "edebcaac".to_string(),
            include_str!("input.example1.txt")
        ),
    );
}
