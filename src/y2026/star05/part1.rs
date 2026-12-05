use std::collections::HashSet;
use std::str::FromStr;

use anyhow::{Result, anyhow};

#[derive(Debug, Clone, Copy)]
pub(super) enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}
impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let s = s
            .strip_circumfix("[", "]")
            .ok_or(anyhow!("Missing square brackets around"))?;
        match s {
            "bksp" => Ok(Self::Backspace),
            "oct" => Ok(Self::Octal),
            _ if let Some(s) = s.strip_prefix("*") => Ok(Self::Multiply(s.parse()?)),
            _ if let Some(s) = s.strip_prefix("/") => Ok(Self::Divide(s.parse()?)),
            _ if let Some((a, b)) = s.split_once("->") => Ok(Self::Replace(a.parse()?, b.parse()?)),
            _ => Ok(Self::Append(s.parse()?)),
        }
    }
}
impl Button {
    pub(super) fn apply(self, val: u32) -> u32 {
        match self {
            Button::Append(i) => val * 10 + i,
            Button::Multiply(i) => val * i,
            Button::Divide(i) => val / i,
            Button::Replace(a, b) => val
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<u32>()
                .unwrap(),
            Button::Octal => format!("{val:o}").parse().unwrap(),
            Button::Backspace => val / 10,
        }
    }
}

pub fn run(input: &str) -> Result<u32> {
    let buttons = input
        .split_ascii_whitespace()
        .map(str::parse::<Button>)
        .collect::<Result<Vec<_>>>()?;

    let mut nums = HashSet::new();
    nums.insert(0);
    for _ in 0..3 {
        for num in nums.clone() {
            for button in &buttons {
                nums.insert(button.apply(num));
            }
        }
    }
    Ok(nums.into_iter().sum())
}
