use std::collections::HashSet;

pub fn run(input: &str) -> usize {
    let mut mem: Vec<HashSet<(usize, usize)>> = Vec::new();
    let mut total = 0;

    for (y, line) in input.lines().enumerate() {
        let mut indices = Vec::new();
        let mut pairs = HashSet::new();
        for (x, _) in line.chars().enumerate().filter(|(_, ch)| *ch == '#') {
            for &x2 in &indices {
                let pair = (x2, x);
                if let Some(y2) = y.checked_sub(x - x2)
                    && mem[y2].contains(&pair)
                {
                    total += 1;
                }
                pairs.insert(pair);
            }
            indices.push(x);
        }
        mem.push(pairs);
    }
    total
}
