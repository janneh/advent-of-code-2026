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

/// All rules in input order; a name may have more than one (consistent) rule.
fn parse(input: &str) -> Vec<(&str, Rule<'_>)> {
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
    // Any one rule per name is enough here, since a name's rules agree.
    locate("SHOVEL", &parse(input).into_iter().collect(), &mut HashMap::new())
}

/// Solves one axis of all rules as a linear system (sparse Gauss-Jordan), so locations pinned down only
/// by cycles of rules are found too. Returns each location's value if fully determined.
// shortcut: f64 instead of exact rationals; fine while results round-trip to integers, switch to a Ratio type if not.
fn solve_axis(rules: &[(&str, Rule<'_>)], axis: usize) -> HashMap<String, f64> {
    let pick = |p: &Point| if axis == 0 { p.0 } else { p.1 } as f64;
    // Each pivot: var = constant + sum(coef * free var).
    let mut pivots: HashMap<&str, (HashMap<&str, f64>, f64)> = HashMap::new();
    for &(name, ref rule) in rules {
        let (terms, rhs): (Vec<(&str, f64)>, f64) = match rule {
            Rule::At(p) => (vec![(name, 1.0)], pick(p)),
            Rule::Offset(d, from) => (vec![(name, 1.0), (from, -1.0)], pick(d)),
            Rule::Between(a, b) => (vec![(name, 2.0), (a, -1.0), (b, -1.0)], 0.0),
        };
        let (mut expr, mut rhs) = (HashMap::new(), rhs);
        for (var, coef) in terms {
            match pivots.get(var) {
                Some((free, constant)) => {
                    rhs -= coef * constant;
                    for (&w, k) in free {
                        *expr.entry(w).or_insert(0.0) += coef * k;
                    }
                }
                None => *expr.entry(var).or_insert(0.0) += coef,
            }
        }
        expr.retain(|_, k| k.abs() > 1e-9);
        let Some((&var, &coef)) = expr.iter().next() else {
            assert!(rhs.abs() < 1e-6, "rules contradict each other");
            continue;
        };
        let free: HashMap<&str, f64> = expr.iter().filter(|(w, _)| **w != var).map(|(&w, k)| (w, -k / coef)).collect();
        let constant = rhs / coef;
        for (other, other_const) in pivots.values_mut() {
            if let Some(k) = other.remove(var) {
                *other_const += k * constant;
                for (&w, kw) in &free {
                    *other.entry(w).or_insert(0.0) += k * kw;
                }
                other.retain(|_, k| k.abs() > 1e-9);
            }
        }
        pivots.insert(var, (free, constant));
    }
    pivots.into_iter().filter(|(_, (free, _))| free.is_empty()).map(|(v, (_, c))| (v.to_string(), c)).collect()
}

fn part2(input: &str, target: &str) -> Point {
    let rules = parse(input);
    let coord = |axis| {
        let v = solve_axis(&rules, axis)[target];
        assert!((v - v.round()).abs() < 1e-6, "{target} is not on a whole coordinate");
        v.round() as i64
    };
    (coord(0), coord(1))
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    let (x, y) = part1(&input);
    println!("Part 1: {x},{y}");
    let (x, y) = part2(&input, "X");
    println!("Part 2: {x},{y}");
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

    #[test]
    fn solver_matches_part1_example() {
        assert_eq!(part2(EXAMPLE, "SHOVEL"), (10185, 13797));
    }

    #[test]
    fn solver_handles_cycles() {
        // B and C only make sense together: B = (C + A) / 2 and C = B + (4,2) give B = A + (4,2).
        let input = "A is at 1,1\nB is between C and A\nC is +4,+2 from B\nX is between B and A\n";
        assert_eq!(part2(input, "B"), (5, 3));
        assert_eq!(part2(input, "X"), (3, 2));
    }

    #[test]
    fn solver_uses_every_rule_for_a_name() {
        // B's second rule is the only thing that pins down Q.
        let input = "A is at 0,0\nB is +4,+6 from A\nB is between A and Q\n";
        assert_eq!(part2(input, "Q"), (8, 12));
    }
}
