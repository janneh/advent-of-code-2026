use std::collections::HashMap;

/// IDs sorted from least to most common.
fn ids_by_count(input: &str) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in input.lines().filter(|l| !l.trim().is_empty()) {
        *counts.entry(id.trim().parse().expect("ID should be a number")).or_default() += 1;
    }
    let mut by_count: Vec<(u64, usize)> = counts.into_iter().collect();
    // shortcut: ties at the 3rd-place boundary are broken arbitrarily; puzzle implies a unique top/bottom 3.
    by_count.sort_by_key(|&(_, count)| count);
    by_count.into_iter().map(|(id, _)| id).collect()
}

fn part1(input: &str) -> u64 {
    ids_by_count(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> u64 {
    ids_by_count(input).iter().take(3).product()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn part1_example() {
        assert_eq!(super::part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(super::part2(EXAMPLE), 193050);
    }
}
