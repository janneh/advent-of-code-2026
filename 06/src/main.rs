use std::collections::{HashMap, VecDeque};

type Graph = HashMap<u32, Vec<u32>>;

fn parse(input: &str) -> Graph {
    let mut graph = Graph::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let (id, rest) = line.split_once('-').expect("line should be ID-list");
        let id: u32 = id.parse().expect("ID should be a number");
        for other in rest.split(',') {
            let other: u32 = other.parse().expect("ID should be a number");
            graph.entry(id).or_default().push(other);
            graph.entry(other).or_default().push(id);
        }
    }
    // A wire may be listed from both ends; dedupe so degree means neighbor count.
    for neighbors in graph.values_mut() {
        neighbors.sort_unstable();
        neighbors.dedup();
    }
    graph
}

fn distances(graph: &Graph, start: u32) -> HashMap<u32, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &next in &graph[&node] {
            dist.entry(next).or_insert_with(|| {
                queue.push_back(next);
                d + 1
            });
        }
    }
    dist
}

/// The middle of an odd-sized square grid is the only light equally far from all four corners.
fn part1(input: &str) -> u32 {
    let graph = parse(input);
    let corners: Vec<u32> = graph.iter().filter(|(_, n)| n.len() == 2).map(|(&id, _)| id).collect();
    assert_eq!(corners.len(), 4, "expected a square grid with four corners");
    let from_corners: Vec<_> = corners.iter().map(|&c| distances(&graph, c)).collect();
    let middle: Vec<u32> = graph
        .keys()
        .copied()
        .filter(|id| from_corners.iter().all(|d| d[id] == from_corners[0][id]))
        .collect();
    assert_eq!(middle.len(), 1, "expected exactly one middle light (odd-sized grid)");
    middle[0]
}

/// Places every light on the grid (in some arbitrary orientation), then finds the one rotation/flip
/// plus shift that puts the three anchor lights at their coordinates, and applies it to `target`.
fn part2(input: &str, anchors: [(u32, (i64, i64)); 3], target: u32) -> (i64, i64) {
    let graph = parse(input);
    let corners: Vec<u32> = graph.iter().filter(|(_, n)| n.len() == 2).map(|(&id, _)| id).collect();
    let from_a = distances(&graph, corners[0]);
    // A corner sharing an edge with A is n-1 away; the opposite corner is 2(n-1) away.
    let b = *corners[1..].iter().min_by_key(|c| from_a[c]).expect("four corners");
    let from_b = distances(&graph, b);
    let side = from_a[&b] as i64; // n - 1
    // With A at (0,0) and B at (0,n-1): dist_a = r + c, dist_b = r + (n-1-c).
    let local = |id: u32| {
        let (da, db) = (from_a[&id] as i64, from_b[&id] as i64);
        ((da + db - side) / 2, (da - db + side) / 2)
    };

    let mut found = Vec::new();
    for swap in [false, true] {
        for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let orient = |id: u32| {
                let (r, c) = local(id);
                let (u, v) = if swap { (c, r) } else { (r, c) };
                (sx * u, sy * v)
            };
            let (x0, y0) = orient(anchors[0].0);
            let shift = (anchors[0].1 .0 - x0, anchors[0].1 .1 - y0);
            let place = |id: u32| {
                let (x, y) = orient(id);
                (x + shift.0, y + shift.1)
            };
            if anchors.iter().all(|&(id, pos)| place(id) == pos) {
                found.push(place(target));
            }
        }
    }
    assert_eq!(found.len(), 1, "anchors should fix exactly one orientation");
    found[0]
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
    let (x, y) = part2(&input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7), (12, 22));
    }
}
