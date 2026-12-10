use std::collections::VecDeque;

/// Fewest moves from the robot at (r, c) to a shelter. Panics if it meets another robot, since then
/// robots could block each other and summing independent paths would be wrong.
// shortcut: assumes each robot has its own walled-off maze (true for this input); needs a joint search otherwise.
fn moves_to_shelter(grid: &[&[u8]], start: (usize, usize)) -> usize {
    let mut dist = vec![vec![usize::MAX; grid[0].len()]; grid.len()];
    dist[start.0][start.1] = 0;
    let mut queue = VecDeque::from([start]);
    let mut nearest = None;
    while let Some((r, c)) = queue.pop_front() {
        match grid[r][c] {
            b'S' => nearest = nearest.or(Some(dist[r][c])),
            b'@' if (r, c) != start => panic!("robots at {start:?} and {:?} share a maze", (r, c)),
            _ => {}
        }
        for (nr, nc) in [(r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)] {
            // Regions are walled in, so neighbors of open tiles are always on the grid.
            if grid[nr][nc] != b'#' && dist[nr][nc] == usize::MAX {
                dist[nr][nc] = dist[r][c] + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    nearest.expect("robot has no reachable shelter")
}

fn region_moves(region: &str) -> usize {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &tile) in row.iter().enumerate() {
            if tile == b'@' {
                total += moves_to_shelter(&grid, (r, c));
            }
        }
    }
    total
}

fn part1(input: &str) -> u64 {
    input.trim().split("\n\n").map(|region| region_moves(region) as u64).product()
}

/// One robot's own maze, renumbered 0..n: `step[tile][dir]` is where an instruction takes it.
struct Maze {
    step: Vec<[usize; 4]>,
    shelter: Vec<bool>,
}

fn maze_for(grid: &[&[u8]], start: (usize, usize)) -> Maze {
    // Flood fill assigns local indices; the robot's start is index 0.
    let mut index = std::collections::HashMap::from([(start, 0)]);
    let mut tiles = vec![start];
    let mut i = 0;
    while i < tiles.len() {
        let (r, c) = tiles[i];
        assert!(grid[r][c] != b'@' || i == 0, "robots at {start:?} and {:?} share a maze", (r, c));
        for next in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)] {
            if grid[next.0][next.1] != b'#' && !index.contains_key(&next) {
                index.insert(next, tiles.len());
                tiles.push(next);
            }
        }
        i += 1;
    }
    let step = tiles
        .iter()
        .enumerate()
        .map(|(i, &(r, c))| [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)].map(|n| index.get(&n).copied().unwrap_or(i)))
        .collect();
    Maze { step, shelter: tiles.iter().map(|&(r, c)| grid[r][c] == b'S').collect() }
}

/// Fewest broadcast instructions until every robot sits in a shelter at once. Searches joint states,
/// packing each robot's local tile index into its own bit field of one u64.
fn broadcast_moves(region: &str) -> usize {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let mut mazes = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &tile) in row.iter().enumerate() {
            if tile == b'@' {
                mazes.push(maze_for(&grid, (r, c)));
            }
        }
    }
    let bits: Vec<u32> = mazes.iter().map(|m| usize::BITS - (m.step.len() - 1).leading_zeros()).collect();
    assert!(bits.iter().sum::<u32>() <= 64, "joint state does not fit in a u64");
    let offsets: Vec<u32> = bits.iter().scan(0, |acc, &b| Some(std::mem::replace(acc, *acc + b))).collect();
    let tile = |state: u64, k: usize| ((state >> offsets[k]) & ((1 << bits[k]) - 1)) as usize;
    let done = |state: u64| (0..mazes.len()).all(|k| mazes[k].shelter[tile(state, k)]);

    let mut seen = std::collections::HashSet::from([0u64]); // every robot starts at its index 0
    let mut frontier = vec![0u64];
    for depth in 0.. {
        if frontier.iter().any(|&s| done(s)) {
            return depth;
        }
        let mut next = Vec::new();
        for &state in &frontier {
            for dir in 0..4 {
                let moved = (0..mazes.len()).fold(0, |acc, k| acc | (mazes[k].step[tile(state, k)][dir] as u64) << offsets[k]);
                if seen.insert(moved) {
                    next.push(moved);
                }
            }
        }
        assert!(!next.is_empty(), "robots can never all reach shelters together");
        frontier = next;
    }
    unreachable!()
}

fn part2(input: &str) -> u64 {
    input.trim().split("\n\n").map(|region| broadcast_moves(region) as u64).product()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn regions() {
        let moves: Vec<usize> = EXAMPLE.trim().split("\n\n").map(region_moves).collect();
        assert_eq!(moves, [28, 36, 48]);
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    fn broadcast_regions() {
        let moves: Vec<usize> = EXAMPLE.trim().split("\n\n").map(broadcast_moves).collect();
        assert_eq!(moves, [21, 16, 34]);
    }
}
