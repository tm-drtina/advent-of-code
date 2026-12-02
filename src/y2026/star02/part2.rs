use super::part1::Waypoint;

pub fn run(input: &str) -> usize {
    let mut wp = input.trim().chars().map(Waypoint::from).collect::<Vec<_>>();
    wp.sort_unstable_by_key(|x| std::cmp::Reverse(*x));
    Waypoint::path_dist(wp.into_iter())
}
