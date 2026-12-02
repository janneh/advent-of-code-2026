const COLORS: &str = "roygbv";

fn part1(input: &str) -> usize {
    let mut pos = 0; // index into COLORS; robot starts on red
    let mut total = 0;
    for c in input.trim().chars() {
        let target = COLORS.find(c).expect("unknown color");
        // Always move forward at least 1, so the same color costs a full lap of 6.
        total += (target + 5 - pos) % 6 + 1;
        pos = target;
    }
    total
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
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
}
