// i128 because input lines are long enough to hold large constants.
type Num = i128;

enum Op {
    Add(Num),      // acc = acc + X
    SubFrom(Num),  // acc = X - acc
}

enum Cond {
    Always,
    Less(Num),
    Greater(Num),
}

fn num(s: &str) -> Num {
    s.trim().parse().unwrap_or_else(|_| panic!("bad number {s:?}"))
}

fn parse(input: &str) -> Vec<(Op, Cond)> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let expr = line.strip_prefix("acc = ").expect("line should start with 'acc = '");
            let (expr, cond) = match expr.split_once(" if acc ") {
                Some((e, c)) => {
                    let cond = if let Some(y) = c.strip_prefix("< ") {
                        Cond::Less(num(y))
                    } else {
                        Cond::Greater(num(c.strip_prefix("> ").expect("condition should be < or >")))
                    };
                    (e, cond)
                }
                None => (expr, Cond::Always),
            };
            let op = match expr.strip_prefix("acc + ") {
                Some(x) => Op::Add(num(x)),
                None => Op::SubFrom(num(expr.strip_suffix(" - acc").expect("expected 'acc + X' or 'X - acc'"))),
            };
            (op, cond)
        })
        .collect()
}

fn run(program: &[(Op, Cond)], mut acc: Num) -> Num {
    for (op, cond) in program {
        let applies = match *cond {
            Cond::Always => true,
            Cond::Less(y) => acc < y,
            Cond::Greater(y) => acc > y,
        };
        if applies {
            acc = match *op {
                Op::Add(x) => acc + x,
                Op::SubFrom(x) => x - acc,
            };
        }
    }
    acc
}

/// Start values x with run(x) == target, as sorted disjoint inclusive ranges. Walks the program
/// backwards from the target: going back through one instruction, a value either was skipped
/// (condition false there) or was produced from the inverse of the operation (condition true there).
/// Ranges are merged after every step, so the list stays short even when the answer is huge.
fn preimages(program: &[(Op, Cond)], target: Num) -> Vec<(Num, Num)> {
    const INF: Num = 1 << 100; // unbounded end; far beyond any input constant
    let mut ranges = vec![(target, target)];
    for (op, cond) in program.iter().rev() {
        // Values where the condition holds, as one range.
        let holds = match *cond {
            Cond::Always => (-INF, INF),
            Cond::Less(y) => (-INF, y - 1),
            Cond::Greater(y) => (y + 1, INF),
        };
        let fails: Vec<(Num, Num)> = match *cond {
            Cond::Always => vec![],
            Cond::Less(y) => vec![(y, INF)],
            Cond::Greater(y) => vec![(-INF, y)],
        };
        let clip = |(a, b): (Num, Num), (lo, hi): (Num, Num)| (a.max(lo), b.min(hi));
        let mut prev: Vec<(Num, Num)> = Vec::new();
        for &(a, b) in &ranges {
            prev.extend(fails.iter().map(|&f| clip((a, b), f)));
            let produced_from = match *op {
                Op::Add(x) => (a - x, b - x),
                Op::SubFrom(x) => (x - b, x - a),
            };
            prev.push(clip(produced_from, holds));
        }
        prev.retain(|&(a, b)| a <= b);
        prev.sort_unstable();
        ranges = Vec::new();
        for (a, b) in prev {
            match ranges.last_mut() {
                Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
                _ => ranges.push((a, b)),
            }
        }
    }
    ranges
}

fn count(ranges: &[(Num, Num)]) -> Num {
    ranges.iter().map(|(a, b)| b - a + 1).sum()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    let program = parse(&input);
    println!("Part 1: {}", run(&program, 2026));
    let ranges = preimages(&program, 2026);
    assert!(ranges.iter().all(|&(a, b)| run(&program, a) == 2026 && run(&program, b) == 2026));
    println!("Part 2: {} ({} ranges)", count(&ranges), ranges.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn instructions() {
        let program = parse("acc = acc + -3\nacc = 93 - acc\n");
        assert_eq!(run(&program, 11), 85);
        let program = parse("acc = acc + 10 if acc < 100\n");
        assert_eq!(run(&program, 90), 100);
        assert_eq!(run(&program, 100), 100);
    }

    #[test]
    fn part1_example() {
        assert_eq!(run(&parse(EXAMPLE), 2026), 3545);
    }

    #[test]
    fn part2_example() {
        let want = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455, 456, 459, 460,
            463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507,
        ];
        let program = parse(EXAMPLE);
        let ranges = preimages(&program, 2026);
        let listed: Vec<Num> = ranges.iter().flat_map(|&(a, b)| a..=b).collect();
        assert_eq!(listed, want);
        assert_eq!(count(&ranges), 40);
        // Brute-force cross-check over a wide window.
        let brute: Vec<Num> = (-100_000..100_000).filter(|&x| run(&program, x) == 2026).collect();
        assert_eq!(brute, want);
    }
}
