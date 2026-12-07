use std::collections::HashMap;

type Point = (i64, i64);

enum Rule<'a> {
    At(Point),
    Offset(Point, &'a str),
    Between(&'a str, &'a str),
}

fn point(s: &str) -> Point {
    let (x, y) = s.split_once(',').expect("coordinates should be x,y");
    // i64's FromStr accepts a leading '+'.
    (x.parse().expect("x should be a number"), y.parse().expect("y should be a number"))
}

fn parse(input: &str) -> HashMap<&str, Rule<'_>> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (name, rest) = line.split_once(" is ").expect("line should contain ' is '");
            let rule = if let Some(p) = rest.strip_prefix("at ") {
                Rule::At(point(p))
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").expect("between X and Y");
                Rule::Between(a, b)
            } else {
                let (delta, from) = rest.split_once(" from ").expect("dx,dy from X");
                Rule::Offset(point(delta), from)
            };
            (name, rule)
        })
        .collect()
}

/// Resolves a location lazily, so unrelated (or undefined) locations are never touched.
fn locate<'a>(name: &'a str, rules: &HashMap<&'a str, Rule<'a>>, known: &mut HashMap<&'a str, Point>) -> Point {
    if let Some(&p) = known.get(name) {
        return p;
    }
    let p = match rules.get(name).unwrap_or_else(|| panic!("no rule for {name}")) {
        Rule::At(p) => *p,
        Rule::Offset((dx, dy), from) => {
            let (x, y) = locate(from, rules, known);
            (x + dx, y + dy)
        }
        Rule::Between(a, b) => {
            let (ax, ay) = locate(a, rules, known);
            let (bx, by) = locate(b, rules, known);
            assert!((ax + bx) % 2 == 0 && (ay + by) % 2 == 0, "{name} is not on a whole coordinate");
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };
    known.insert(name, p);
    p
}

fn part1(input: &str) -> Point {
    locate("SHOVEL", &parse(input), &mut HashMap::new())
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    let (x, y) = part1(&input);
    println!("Part 1: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), (10185, 13797));
    }
}
