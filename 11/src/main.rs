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

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", run(&parse(&input), 2026));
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
}
