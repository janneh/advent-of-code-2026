use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

const INF: u64 = u64::MAX / 4;
/// Door order within a room: up, down, left, right.
const U: usize = 0;
const D: usize = 1;
const L: usize = 2;
const R: usize = 3;
type Table = [[u64; 4]; 4];

/// Room name -> (recursive template, mundane layout); indexed by the name's byte.
fn parse(input: &str) -> Vec<Option<(Vec<&[u8]>, Vec<&[u8]>)>> {
    let mut rooms = vec![None; 128];
    for block in input.split("Room \"").skip(1) {
        let name = block.as_bytes()[0] as usize;
        let mut parts = block.split("\n\n").skip(1).map(|p| p.lines().map(str::as_bytes).collect::<Vec<_>>());
        let (template, mundane) = (parts.next().unwrap(), parts.next().unwrap());
        assert!(template.len() == mundane.len() && mundane.len() % 2 == 1);
        rooms[name] = Some((template, mundane));
    }
    rooms
}

fn doors(n: usize) -> [(usize, usize); 4] {
    let m = n / 2;
    [(0, m), (n - 1, m), (m, 0), (m, n - 1)]
}

/// Steps between the four doors of a mundane room.
fn mundane_table(grid: &[&[u8]]) -> Table {
    let n = grid.len();
    for (r, c) in doors(n) {
        assert_eq!(grid[r][c], b'.', "doors are expected at the middle of each wall");
    }
    doors(n).map(|start| {
        let mut dist = vec![vec![INF; n]; n];
        dist[start.0][start.1] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some((r, c)) = queue.pop_front() {
            for (nr, nc) in [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)] {
                if nr < n && nc < n && grid[nr][nc] == b'.' && dist[nr][nc] == INF {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        doors(n).map(|(r, c)| dist[r][c])
    })
}

/// Door table of a room whose template cells are rooms with tables `inner`: Dijkstra over the
/// children's doors, joined across neighbouring children by one step.
// shortcut: paths may only cross between sub-rooms through their middle doors; matches brute force
// on the example and on small levels of the input, revisit if a full answer is rejected.
fn expanded_table(template: &[&[u8]], inner: &[Table]) -> Table {
    let n = template.len();
    let node = |i: usize, j: usize, p: usize| (i * n + j) * 4 + p;
    let mut adj: Vec<Vec<(usize, u64)>> = vec![Vec::new(); n * n * 4];
    for i in 0..n {
        for j in 0..n {
            let t = &inner[template[i][j] as usize];
            for p in 0..4 {
                for q in 0..4 {
                    if p != q && t[p][q] < INF {
                        adj[node(i, j, p)].push((node(i, j, q), t[p][q]));
                    }
                }
            }
            if j + 1 < n {
                adj[node(i, j, R)].push((node(i, j + 1, L), 1));
                adj[node(i, j + 1, L)].push((node(i, j, R), 1));
            }
            if i + 1 < n {
                adj[node(i, j, D)].push((node(i + 1, j, U), 1));
                adj[node(i + 1, j, U)].push((node(i, j, D), 1));
            }
        }
    }
    let m = n / 2;
    let ports = [node(0, m, U), node(n - 1, m, D), node(m, 0, L), node(m, n - 1, R)];
    ports.map(|start| {
        let mut dist = vec![INF; adj.len()];
        dist[start] = 0;
        let mut heap = BinaryHeap::from([Reverse((0, start))]);
        while let Some(Reverse((d, v))) = heap.pop() {
            if d > dist[v] {
                continue;
            }
            for &(w, cost) in &adj[v] {
                if d + cost < dist[w] {
                    dist[w] = d + cost;
                    heap.push(Reverse((d + cost, w)));
                }
            }
        }
        ports.map(|p| dist[p])
    })
}

/// Fewest steps from the left edge to the right edge after `expansions` recursive expansions of T.
fn crossing(input: &str, expansions: usize) -> u64 {
    let rooms = parse(input);
    let mut tables: Vec<Table> = rooms.iter().map(|r| r.as_ref().map_or([[INF; 4]; 4], |(_, m)| mundane_table(m))).collect();
    // Level 0 is a mundane room; the start map (T's template, deployed mundane) is level 1.
    for _ in 0..=expansions {
        tables = rooms.iter().map(|r| r.as_ref().map_or([[INF; 4]; 4], |(t, _)| expanded_table(t, &tables))).collect();
    }
    tables[b'T' as usize][L][R]
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", crossing(&input, 8));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##

Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##

Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##

Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    /// Builds the whole map and BFSes from every open cell on the left edge.
    fn brute_force(input: &str, expansions: usize) -> u64 {
        let rooms = parse(input);
        let room = |c: u8| rooms[c as usize].as_ref().unwrap();
        let mut map: Vec<Vec<u8>> = room(b'T').0.iter().map(|r| r.to_vec()).collect();
        let deploy = |map: &[Vec<u8>], mundane: bool| {
            let pick = |c: u8| if mundane { &room(c).1 } else { &room(c).0 };
            let n = pick(b'T').len();
            (0..map.len() * n).map(|r| (0..map.len() * n).map(|c| pick(map[r / n][c / n])[r % n][c % n]).collect()).collect::<Vec<Vec<u8>>>()
        };
        for _ in 0..expansions {
            map = deploy(&map, false);
        }
        let grid = deploy(&map, true);
        let n = grid.len();
        let mut dist = vec![vec![INF; n]; n];
        let mut queue = VecDeque::new();
        for r in 0..n {
            if grid[r][0] == b'.' {
                dist[r][0] = 0;
                queue.push_back((r, 0));
            }
        }
        while let Some((r, c)) = queue.pop_front() {
            if c == n - 1 {
                return dist[r][c];
            }
            for (nr, nc) in [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)] {
                if nr < n && nc < n && grid[nr][nc] == b'.' && dist[nr][nc] == INF {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        INF
    }

    #[test]
    fn example_small_maps() {
        assert_eq!(brute_force(EXAMPLE, 0), 40);
        for k in 0..4 {
            assert_eq!(crossing(EXAMPLE, k), brute_force(EXAMPLE, k), "after {k} expansions");
        }
    }

    #[test]
    fn part1_example() {
        assert_eq!(crossing(EXAMPLE, 8), 19472200);
    }

    #[test]
    #[ignore] // needs input.txt; run with --ignored
    fn input_small_maps() {
        let input = std::fs::read_to_string("input.txt").unwrap();
        for k in 0..2 {
            assert_eq!(crossing(&input, k), brute_force(&input, k), "after {k} expansions");
        }
    }
}
