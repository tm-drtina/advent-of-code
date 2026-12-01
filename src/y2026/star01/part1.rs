use anyhow::Result;

pub fn run(input: &str) -> Result<u32> {
    let mut ids = input
        .lines()
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()?;
    ids.sort_unstable();
    let mut counts = ids
        .iter()
        .fold(Vec::<(u32, usize)>::new(), |mut acc, &val| {
            match acc.last_mut() {
                Some((last, count)) if *last == val => *count += 1,
                _ => acc.push((val, 1)),
            }
            acc
        });
    counts.sort_unstable_by_key(|v| std::cmp::Reverse(v.1));

    Ok(counts[0].0 * counts[1].0 * counts[2].0)
}
