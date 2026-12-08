/// Returns (seed, 1-based password start, password length).
fn parse(input: &str) -> (&str, usize, usize) {
    let value = |prefix: &str| {
        input
            .lines()
            .find_map(|l| l.strip_prefix(prefix))
            .unwrap_or_else(|| panic!("missing '{prefix}' line"))
            .trim()
    };
    let num = |prefix: &str| value(prefix).parse().expect("parameter should be a number");
    (value("Seed:"), num("Password start:"), num("Password length:"))
}

/// Letter at 0-based position `p` without building the string. Step N appends the N letters starting
/// at the Nth (0-based N-1..2N-1) in reverse, so a letter from step N traces back to an earlier position.
fn letter_at(seed: &[u8], mut p: u64) -> u8 {
    let l0 = seed.len() as u64;
    while p >= l0 {
        // Smallest N with l0 + N(N+1)/2 > p, i.e. the step that wrote position p.
        let (mut lo, mut hi) = (1u64, 1 << 32);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if l0 + mid * (mid + 1) / 2 > p { hi = mid } else { lo = mid + 1 }
        }
        let n = lo;
        let j = p - (l0 + (n - 1) * n / 2); // offset within step N's block
        p = 2 * n - 2 - j;
    }
    seed[p as usize]
}

fn password(input: &str, extra_start: u64) -> String {
    let (seed, start, len) = parse(input);
    let first = start as u64 - 1 + extra_start;
    (first..first + len as u64).map(|p| letter_at(seed.as_bytes(), p) as char).collect()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", password(&input, 0));
    println!("Part 2: {}", password(&input, 100_000_000_000_000));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    #[test]
    fn part1_example() {
        assert_eq!(password(EXAMPLE, 0), "dceacbed");
    }

    #[test]
    fn steps_match_example() {
        // After 11 steps the example string is exactly 71 letters; check the whole thing.
        let full = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        assert_eq!(password("Seed: abcde\nPassword start: 1\nPassword length: 71\n", 0), full);
    }

    #[test]
    fn part2_example() {
        assert_eq!(password(EXAMPLE, 100_000_000_000_000), "edebcaac");
    }
}
