use std::collections::HashSet;

use anyhow::Result;

use super::part1::Button;

pub fn run(input: &str) -> Result<u32> {
    let buttons = input
        .split_ascii_whitespace()
        .map(str::parse::<Button>)
        .collect::<Result<Vec<_>>>()?;

    let mut nums = HashSet::new();
    nums.insert(0);
    loop {
        let prev = nums.len();
        for num in nums.clone() {
            for button in &buttons {
                let newval = button.apply(num);
                if newval < 10000 {
                    nums.insert(newval);
                }
            }
        }

        if nums.len() == prev {
            break;
        }
    }
    Ok(nums.into_iter().sum())
}
