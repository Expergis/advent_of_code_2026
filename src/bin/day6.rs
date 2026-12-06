use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn parse_to_i64(s: &str) -> std::io::Result<i64> {
    s.trim()
        .parse::<i64>()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

/// Computes the maximum shortest-path distance (eccentricity) from `start`
/// to all other reachable nodes using BFS.
fn max_shortest_distance(start: i64, links: &HashMap<i64, HashSet<i64>>) -> usize {
    let mut visited: HashSet<i64> = HashSet::new();
    let mut queue: VecDeque<(i64, usize)> = VecDeque::new();
    let mut max_dist = 0;

    visited.insert(start);
    queue.push_back((start, 0));

    while let Some((node, dist)) = queue.pop_front() {
        if dist > max_dist {
            max_dist = dist;
        }

        if let Some(neighbors) = links.get(&node) {
            for &next in neighbors {
                if visited.insert(next) {
                    queue.push_back((next, dist + 1));
                }
            }
        }
    }

    max_dist
}

pub fn main() -> std::io::Result<()> {
    let file = File::open("day6_input.txt")?;
    let reader = BufReader::new(file);

    let mut links: HashMap<i64, HashSet<i64>> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let (left, right) = line.split_once('-').ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "expected a line containing '-'",
            )
        })?;

        let left = parse_to_i64(left)?;

        for value in right.split(',') {
            let neighbor = parse_to_i64(value)?;
            links.entry(left).or_default().insert(neighbor);
            links.entry(neighbor).or_default().insert(left);
        }
    }

    let mut best_max_dist = usize::MAX;
    let mut centers: Vec<i64> = Vec::new();

    for &node in links.keys() {
        let eccentricity = max_shortest_distance(node, &links);

        if eccentricity < best_max_dist {
            best_max_dist = eccentricity;
            centers.clear();
            centers.push(node);
        } else if eccentricity == best_max_dist {
            centers.push(node);
        }
    }

    centers.sort_unstable();
    println!("Minimum maximum distance (radius): {best_max_dist}");
    println!("Center node(s): {centers:?}");

    Ok(())
}
