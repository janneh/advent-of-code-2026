/// Shortest repeating pattern that matches every known color; `?` matches anything.
fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&p| {
            (p..barcode.len()).all(|i| {
                // Each position must agree with the first known color in its residue class.
                let known = (i % p..i).step_by(p).map(|j| barcode[j]).find(|&c| c != b'?');
                barcode[i] == b'?' || known.is_none_or(|c| c == barcode[i])
            })
        })
        .unwrap_or(1) // empty line; never happens in real input
}

fn part1(input: &str) -> usize {
    input.lines().filter(|l| !l.is_empty()).map(|l| min_instructions(l.as_bytes())).sum()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let cases = [("rgbrgbrgbr", 3), ("?rv", 2), ("o??v???y", 5), ("??bg?v??", 4), ("??b?????", 1), ("???", 1)];
        for (barcode, want) in cases {
            assert_eq!(min_instructions(barcode.as_bytes()), want, "{barcode}");
        }
        assert_eq!(part1("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n"), 16);
    }
}
