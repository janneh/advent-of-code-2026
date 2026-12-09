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

/// Board state for the full repair: per tile, which directions are known on / known off.
/// Partial paths are tracked by their two ends, so closing a loop too early is an O(1) check.
#[derive(Clone)]
struct Loop {
    w: usize,
    total: usize, // number of trace tiles; only a loop through all of them may close
    trace: Vec<bool>,
    on: Vec<u8>,
    off: Vec<u8>,
    end: Vec<usize>,   // for a path end (or a lone tile): the other end of its path
    len: Vec<usize>,   // for a path end: number of tiles in its path
    queue: Vec<usize>, // tiles to recheck after a change
}

impl Loop {
    fn new(input: &str) -> Result<Loop, ()> {
        let rows: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(str::as_bytes).collect();
        let tiles: Vec<u8> = rows.concat();
        let n = tiles.len();
        let trace: Vec<bool> = tiles.iter().map(|&t| t != b'#').collect();
        let mut board = Loop {
            w: rows[0].len(),
            total: trace.iter().filter(|&&t| t).count(),
            trace,
            on: vec![0; n],
            off: vec![0; n],
            end: (0..n).collect(),
            len: vec![1; n],
            queue: Vec::new(),
        };
        for (i, &t) in tiles.iter().enumerate() {
            if t == b'#' {
                continue;
            }
            let given = SHAPES.iter().find(|s| s.0 == t).map(|s| s.1);
            for d in 0..4 {
                if board.neighbor(i, d).is_none() {
                    board.set(i, d, false)?;
                } else if let Some(dirs) = given {
                    board.set(i, d, dirs & DIRS[d].0 != 0)?;
                }
            }
            board.queue.push(i);
        }
        board.process()?;
        Ok(board)
    }

    fn neighbor(&self, i: usize, d: usize) -> Option<usize> {
        let (r, c) = ((i / self.w) as i64 + DIRS[d].1, (i % self.w) as i64 + DIRS[d].2);
        let h = (self.trace.len() / self.w) as i64;
        let j = (r * self.w as i64 + c) as usize;
        (r >= 0 && c >= 0 && r < h && c < self.w as i64 && self.trace[j]).then_some(j)
    }

    fn unknown(&self, i: usize, d: usize) -> bool {
        (self.on[i] | self.off[i]) & DIRS[d].0 == 0
    }

    /// Sets the edge from tile i toward direction d (both sides); Err on contradiction.
    fn set(&mut self, i: usize, d: usize, on: bool) -> Result<(), ()> {
        let (bit, back) = (DIRS[d].0, DIRS[(d + 2) % 4].0);
        if !self.unknown(i, d) {
            return if (self.on[i] & bit != 0) == on { Ok(()) } else { Err(()) };
        }
        let Some(j) = self.neighbor(i, d) else {
            // Edge of the board or an obstruction: can only be off.
            if on {
                return Err(());
            }
            self.off[i] |= bit;
            self.queue.push(i);
            return Ok(());
        };
        self.queue.extend([i, j]);
        if !on {
            self.off[i] |= bit;
            self.off[j] |= back;
            return Ok(());
        }
        let (a, b) = (self.end[i], self.end[j]);
        if a == j && self.len[i] != self.total {
            return Err(()); // i and j end the same path: this would close a loop too early
        }
        self.on[i] |= bit;
        self.on[j] |= back;
        if a != j {
            let len = self.len[i] + self.len[j];
            (self.end[a], self.end[b], self.len[a], self.len[b]) = (b, a, len, len);
            // The new ends must not be joined directly unless that completes the whole loop.
            if len != self.total {
                if let Some(d2) = (0..4).find(|&d2| self.neighbor(a, d2) == Some(b) && self.unknown(a, d2)) {
                    self.set(a, d2, false)?;
                }
            }
        }
        Ok(())
    }

    /// Degree-2 rule for every queued tile: two on means the rest are off; two possible means both on.
    fn process(&mut self) -> Result<(), ()> {
        while let Some(i) = self.queue.pop() {
            let on = self.on[i].count_ones();
            let unknown = 4 - (self.on[i] | self.off[i]).count_ones();
            if on > 2 || on + unknown < 2 {
                return Err(());
            }
            if unknown > 0 && (on == 2 || on + unknown == 2) {
                for d in 0..4 {
                    if self.unknown(i, d) {
                        self.set(i, d, on < 2)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn try_set(&self, i: usize, d: usize, on: bool) -> Option<Loop> {
        let mut next = self.clone();
        next.set(i, d, on).and_then(|_| next.process()).ok().map(|_| next)
    }

    /// Probes every open edge: if one value leads to a contradiction, the edge takes the other.
    /// Only guesses (with backtracking) when probing makes no more progress.
    fn solve(mut self) -> Option<Loop> {
        loop {
            let mut progress = false;
            for i in 0..self.trace.len() {
                for d in [1, 2] {
                    if !self.trace[i] || !self.unknown(i, d) || self.neighbor(i, d).is_none() {
                        continue;
                    }
                    match (self.try_set(i, d, true), self.try_set(i, d, false)) {
                        (None, None) => return None,
                        (Some(next), None) | (None, Some(next)) => {
                            self = next;
                            progress = true;
                        }
                        (Some(_), Some(_)) => {}
                    }
                }
            }
            if !progress {
                break;
            }
        }
        let guess = (0..self.trace.len()).find_map(|i| {
            (0..4).find(|&d| self.trace[i] && self.unknown(i, d) && self.neighbor(i, d).is_some()).map(|d| (i, d))
        });
        let Some((i, d)) = guess else { return Some(self) };
        [true, false].into_iter().find_map(|on| self.try_set(i, d, on)?.solve())
    }
}

fn repair(input: &str) -> Loop {
    let board = Loop::new(input).expect("given traces contradict each other");
    board.solve().expect("no single loop fits the board")
}

fn full_print_time(input: &str) -> u64 {
    let board = repair(input);
    (0..board.trace.len())
        .filter(|&i| board.trace[i])
        .map(|i| {
            let base = SHAPES.iter().find(|s| s.1 == board.on[i]).expect("every tile has two connections").2;
            base * (1 + (i / board.w) as u64 + 1000 * (i % board.w) as u64)
        })
        .sum()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", print_time(&input));
    println!("Part 2: {}", full_print_time(&input));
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

    fn render_loop(input: &str) -> String {
        let board = repair(input);
        board
            .on
            .iter()
            .enumerate()
            .map(|(i, &on)| {
                let ch = if board.trace[i] { SHAPES.iter().find(|s| s.1 == on).unwrap().0 as char } else { '#' };
                if (i + 1) % board.w == 0 { format!("{ch}\n") } else { ch.to_string() }
            })
            .collect()
    }

    #[test]
    fn part2_small_example() {
        assert_eq!(render_loop(SMALL), "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ\n");
        assert_eq!(full_print_time(SMALL), 662985);
    }

    #[test]
    fn part2_large_example() {
        let want = "F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J\n";
        assert_eq!(render_loop(LARGE), want);
        assert_eq!(full_print_time(LARGE), 2663193);
    }
}

