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

/// Step N copies the N letters starting at the Nth letter, reversed, onto the end.
fn password(input: &str) -> String {
    let (seed, start, len) = parse(input);
    let mut s: Vec<u8> = seed.bytes().collect();
    let mut n = 1;
    while s.len() < start - 1 + len {
        let chunk: Vec<u8> = s.get(n - 1..2 * n - 1).expect("string too short for step").iter().rev().copied().collect();
        s.extend(chunk);
        n += 1;
    }
    String::from_utf8(s[start - 1..start - 1 + len].to_vec()).expect("seed is ASCII")
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", password(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(password("Seed: abcde\nPassword start: 60\nPassword length: 8\n"), "dceacbed");
    }

    #[test]
    fn steps_match_example() {
        // After 11 steps the example string is exactly 71 letters; check the whole thing.
        let full = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        assert_eq!(password("Seed: abcde\nPassword start: 1\nPassword length: 71\n"), full);
    }
}
