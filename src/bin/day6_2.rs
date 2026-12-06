use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn parse_to_i64(s: &str) -> std::io::Result<i64> {
    s.trim()
        .parse::<i64>()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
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

    let (&corner, neighbors) = links.iter().find(|(_, nb)| nb.len() == 2).unwrap();
    let mut it = neighbors.iter().copied();
    let right = it.next().unwrap();
    let down = it.next().unwrap();

    let mut visited = HashSet::from([corner, right, down]);

    let mut walk_edge = |first: i64| -> Vec<i64> {
        let mut edge = vec![corner, first];
        let mut cur = first;
        while links[&cur].len() > 2 {
            let next = *links[&cur]
                .iter()
                .find(|&&nb| !visited.contains(&nb) && links[&nb].len() <= 3)
                .unwrap();
            visited.insert(next);
            edge.push(next);
            cur = next;
        }
        edge
    };

    let row0 = walk_edge(right);
    let col0 = walk_edge(down);

    let height = col0.len();
    let width = row0.len();
    let mut grid = vec![vec![0; width]; height];

    grid[0] = row0;
    for r in 0..height {
        grid[r][0] = col0[r];
    }

    for r in 1..height {
        for c in 1..width {
            let next = *links[&grid[r - 1][c]]
                .iter()
                .find(|&&nb| !visited.contains(&nb) && links[&grid[r][c - 1]].contains(&nb))
                .unwrap();
            visited.insert(next);
            grid[r][c] = next;
        }
    }

    let mut pos = HashMap::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            pos.insert(id, (r as i64, c as i64));
        }
    }

    let p1 = pos[&1];
    let p2 = pos[&2];
    let p3 = pos[&3];
    let p2026 = pos[&2026];

    let t1 = (47_i128, 30_i128);
    let t2 = (29_i128, 59_i128);
    let t3 = (56_i128, 35_i128);

    let dr2 = (p2.0 - p1.0) as i128;
    let dc2 = (p2.1 - p1.1) as i128;
    let dr3 = (p3.0 - p1.0) as i128;
    let dc3 = (p3.1 - p1.1) as i128;

    let det = dr2 * dc3 - dc2 * dr3;
    assert!(det != 0, "Reference points 1, 2, 3 are collinear");

    let dx2 = t2.0 - t1.0;
    let dy2 = t2.1 - t1.1;
    let dx3 = t3.0 - t1.0;
    let dy3 = t3.1 - t1.1;

    let ux_det = dx2 * dc3 - dc2 * dx3;
    let vx_det = dr2 * dx3 - dx2 * dr3;
    let uy_det = dy2 * dc3 - dc2 * dy3;
    let vy_det = dr2 * dy3 - dy2 * dr3;

    let dr = (p2026.0 - p1.0) as i128;
    let dc = (p2026.1 - p1.1) as i128;

    let x = t1.0 + (dr * ux_det + dc * vx_det) / det;
    let y = t1.1 + (dr * uy_det + dc * vy_det) / det;

    println!("{x},{y}");

    Ok(())
}