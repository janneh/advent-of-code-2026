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

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("missing input.txt");
    println!("Part 1: {}", part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }
}
