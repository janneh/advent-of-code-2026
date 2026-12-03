/// Counts squares whose four corners are trees. Each square is counted once via its unique
/// edge vector (dr, dc) with dr > 0, dc >= 0; the other corners follow by rotating it 90°.
fn count_squares(input: &str, rotated: bool) -> usize {
    let grid: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(str::as_bytes).collect();
    let n = grid.len() as i64;
    let tree = |r: i64, c: i64| {
        r >= 0 && c >= 0 && r < n && grid[r as usize].get(c as usize) == Some(&b'#')
    };
    let max_dc = if rotated { n } else { 0 };
    let mut count = 0;
    // O(trees * n^2); ~100M checks for a 141x141 grid, so run with --release.
    for r in 0..n {
        for c in 0..grid[r as usize].len() as i64 {
            if !tree(r, c) {
                continue;
            }
            for dr in 1..n {
                for dc in 0..=max_dc {
                    if tree(r + dr, c + dc) && tree(r + dr - dc, c + dc + dr) && tree(r - dc, c + dr) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", count_squares(&input, false));
    println!("Part 2: {}", count_squares(&input, true));
}

#[cfg(test)]
mod tests {
    use super::count_squares;

    fn part1(input: &str) -> usize {
        count_squares(input, false)
    }

    fn part2(input: &str) -> usize {
        count_squares(input, true)
    }

    #[test]
    fn part1_examples() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#\n"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n.....\n"), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n.....\n"), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 1);
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#\n"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#\n"), 2);
        assert_eq!(part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n"), 2);
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##.\n"), 2);
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####\n"), 30);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#\n"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#.\n"), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#..\n"), 1);
        assert_eq!(part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n"), 1);
        assert_eq!(part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n"), 6);
        assert_eq!(part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n"), 6);
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 5);
        assert_eq!(part2(&"#######\n".repeat(7)), 196);
    }
}
