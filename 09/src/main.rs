// Directions as bits; DIRS[i] pairs with its opposite at (i + 2) % 4.
const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;
const DIRS: [(u8, i64, i64); 4] = [(N, -1, 0), (E, 0, 1), (S, 1, 0), (W, 0, -1)];

/// (symbol, connections, base print time)
const SHAPES: [(u8, u8, u64); 6] =
    [(b'|', N | S, 2), (b'-', E | W, 3), (b'F', S | E, 5), (b'7', S | W, 7), (b'L', N | E, 11), (b'J', N | W, 13)];
const ALL: u8 = 0b11_1111;

/// Each trace tile gets a bitmask of shapes it could still be; obstructions get 0.
/// Shapes are pruned until every remaining shape agrees with some option for each neighbor
/// (a tile connects toward a neighbor exactly when the neighbor connects back).
fn deduce(input: &str) -> Vec<Vec<u8>> {
    let mut grid: Vec<Vec<u8>> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.bytes()
                .map(|c| match c {
                    b'#' => 0,
                    b'.' => ALL,
                    _ => 1 << SHAPES.iter().position(|s| s.0 == c).expect("unknown tile"),
                })
                .collect()
        })
        .collect();
    let (h, w) = (grid.len() as i64, grid[0].len() as i64);
    let connects = |options: u8, dir: u8| -> [bool; 2] {
        // Which of "doesn't connect" / "connects" toward `dir` some option allows.
        let mut can = [false; 2];
        for (i, s) in SHAPES.iter().enumerate() {
            if options & (1 << i) != 0 {
                can[(s.1 & dir != 0) as usize] = true;
            }
        }
        can
    };
    // shortcut: full sweeps until stable rather than a work queue; fast enough for 140x140.
    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..h {
            for c in 0..w {
                let options = grid[r as usize][c as usize];
                if options == 0 {
                    continue;
                }
                let mut keep = options;
                for (d, &(dir, dr, dc)) in DIRS.iter().enumerate() {
                    let (nr, nc) = (r + dr, c + dc);
                    let back = DIRS[(d + 2) % 4].0;
                    // Off the board or an obstruction can only "not connect".
                    let neighbor = if nr < 0 || nc < 0 || nr >= h || nc >= w { [true, false] } else {
                        let n = grid[nr as usize][nc as usize];
                        if n == 0 { [true, false] } else { connects(n, back) }
                    };
                    for (i, s) in SHAPES.iter().enumerate() {
                        if keep & (1 << i) != 0 && !neighbor[(s.1 & dir != 0) as usize] {
                            keep &= !(1 << i);
                        }
                    }
                }
                assert!(keep != 0, "no shape fits at {r},{c}");
                if keep != options {
                    grid[r as usize][c as usize] = keep;
                    changed = true;
                }
            }
        }
    }
    grid
}

fn print_time(input: &str) -> u64 {
    let grid = deduce(input);
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &options) in row.iter().enumerate() {
            if options.count_ones() == 1 {
                let base = SHAPES[options.trailing_zeros() as usize].2;
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", print_time(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(input: &str) -> String {
        deduce(input)
            .iter()
            .map(|row| {
                row.iter()
                    .map(|&o| match o {
                        0 => '#',
                        o if o.count_ones() == 1 => SHAPES[o.trailing_zeros() as usize].0 as char,
                        _ => '.',
                    })
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    const SMALL: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
    const LARGE: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";

    #[test]
    fn small_example() {
        assert_eq!(render(SMALL), "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n");
        assert_eq!(print_time(SMALL), 290521);
    }

    #[test]
    fn tiny_example() {
        assert_eq!(print_time("F-7\n|#|\nL-J\n"), 50104);
    }

    #[test]
    fn large_example() {
        let want = "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J\n";
        assert_eq!(render(LARGE), want);
        assert_eq!(print_time(LARGE), 1853455);
    }
}
