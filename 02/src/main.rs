const COLORS: &str = "roygbv";

fn part1(input: &str) -> usize {
    let mut pos = 0; // index into COLORS; robot starts on red
    let mut total = 0;
    for c in input.trim().chars() {
        let target = COLORS.find(c).expect("unknown color");
        total += distance(pos, target);
        pos = target;
    }
    total
}

fn part2(input: &str) -> usize {
    let mut left = [0usize; 6];
    for c in input.trim().chars() {
        left[COLORS.find(c).expect("unknown color")] += 1;
    }
    let (mut pos, mut total) = (0, 0);
    while let Some(target) = (0..6).filter(|&t| left[t] > 0).max_by_key(|&t| distance(pos, t)) {
        left[target] -= 1;
        total += distance(pos, target);
        pos = target;
    }
    total
}

/// Steps forward to the next waypoint of `target`; always at least 1, so the same color costs a full lap of 6.
fn distance(pos: usize, target: usize) -> usize {
    (target + 5 - pos) % 6 + 1
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1_examples() {
        assert_eq!(super::part1("obbvb"), 16);
        assert_eq!(super::part1("roygbv"), 11);
        assert_eq!(super::part1("vbgyor"), 30);
        assert_eq!(super::part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(super::part2("rybryb"), 32);
        assert_eq!(super::part2("vrvbvg"), 33);
        assert_eq!(super::part2("groovyyoyo"), 55);
        assert_eq!(super::part2("roygbvroygbvroygbv"), 103);
    }
}
