fn part1(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(str::as_bytes).collect();
    let tree = |r: usize, c: usize| grid[r].get(c) == Some(&b'#');
    let mut count = 0;
    // O(n^3) over top-left corner and side length; ~2.8M checks for a 141x141 grid.
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if !tree(r, c) {
                continue;
            }
            for k in 1..grid.len() - r {
                if tree(r, c + k) && tree(r + k, c) && tree(r + k, c + k) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
}

#[cfg(test)]
mod tests {
    use super::part1;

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
}
