/// Shortest repeating pattern that matches every known color; `?` matches anything.
fn min_instructions(barcode: &[u8]) -> usize {
    // O(n * answer): one pass per candidate period, remembering each slot's first known color.
    (1..=barcode.len())
        .find(|&p| {
            let mut slot = vec![b'?'; p];
            barcode.iter().enumerate().all(|(i, &c)| {
                let s = &mut slot[i % p];
                if *s == b'?' {
                    *s = c;
                }
                c == b'?' || *s == c
            })
        })
        .unwrap_or(1) // empty line; never happens in real input
}

fn part1(input: &str) -> usize {
    input.lines().filter(|l| !l.is_empty()).map(|l| min_instructions(l.as_bytes())).sum()
}

fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_instructions(&barcode)
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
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

    #[test]
    fn part2_example() {
        let doc = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part2(doc), 16);
    }
}
