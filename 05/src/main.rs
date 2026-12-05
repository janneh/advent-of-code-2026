use std::collections::HashSet;

/// Applies one button to the displayed value; buttons are written as in the input, without brackets.
fn press(value: u64, button: &str) -> u64 {
    let digits = value.to_string();
    let parse = |s: &str| s.parse().unwrap_or(0); // empty string (after bksp) shows as 0
    if let Some(a) = button.strip_prefix('*') {
        value * parse(a)
    } else if let Some(a) = button.strip_prefix('/') {
        value / parse(a)
    } else if let Some((a, b)) = button.split_once("->") {
        parse(&digits.replace(a, b))
    } else if button == "oct" {
        parse(&format!("{value:o}"))
    } else if button == "bksp" {
        parse(&digits[..digits.len() - 1])
    } else if value == 0 {
        parse(button)
    } else {
        parse(&(digits + button))
    }
}

/// Sum of distinct values reachable in at most `presses` presses. A press whose result would
/// exceed `max_value` does nothing, so the search ends once no new values appear.
fn reachable_sum(input: &str, presses: usize, max_value: u64) -> u64 {
    let buttons: Vec<&str> = input.split_whitespace().map(|b| b.trim_matches(['[', ']'])).collect();
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().map(move |b| press(v, b)))
            .filter(|&v| v <= max_value && seen.insert(v))
            .collect();
        if frontier.is_empty() {
            break;
        }
    }
    seen.iter().sum()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", reachable_sum(&input, 3, u64::MAX));
    println!("Part 2: {}", reachable_sum(&input, usize::MAX, 9999));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons() {
        assert_eq!(press(3, "3"), 33);
        assert_eq!(press(0, "*11"), 0);
        assert_eq!(press(123, "*11"), 1353);
        assert_eq!(press(118, "/7"), 16);
        assert_eq!(press(101, "1->8"), 808);
        assert_eq!(press(0, "0->8"), 8);
        assert_eq!(press(123, "oct"), 173);
        assert_eq!(press(173, "oct"), 255);
        assert_eq!(press(26, "bksp"), 2);
        assert_eq!(press(2, "bksp"), 0);
        assert_eq!(press(0, "bksp"), 0);
    }

    #[test]
    fn part1_example() {
        assert_eq!(reachable_sum("[9] [*9] [/2] [1->9] [oct] [bksp]", 3, u64::MAX), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(reachable_sum("[9] [*9] [/2] [1->9] [oct] [bksp]", usize::MAX, 9999), 35332647);
    }
}
