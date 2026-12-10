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

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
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
}
