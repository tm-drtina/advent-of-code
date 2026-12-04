use super::part1::Barcode;

pub fn run(input: &str) -> usize {
    let barcode = Barcode::from(input.lines().collect::<String>().as_str());
    (1..barcode.len())
        .find(|&n| barcode.is_repeating(n))
        .unwrap_or(barcode.len())
}
