use std::collections::VecDeque;
use std::fs;

const INF: i64 = 1_000_000_000;

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn parse_regions(txt: &str) -> Vec<Vec<Vec<char>>> {
    let mut regions = Vec::new();
    let mut current: Vec<Vec<char>> = Vec::new();

    for line in txt.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                regions.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line.chars().collect());
        }
    }
    if !current.is_empty() {
        regions.push(current);
    }

    regions
}

/// Shortest distances from `start` to every cell (-1 means unreachable).
fn bfs(grid: &[Vec<char>], start: (usize, usize)) -> Vec<Vec<i64>> {
    let height = grid.len();
    let width = grid[0].len();
    let mut dist = vec![vec![-1i64; width]; height];

    let (sr, sc) = start;
    dist[sr][sc] = 0;
    let mut queue = VecDeque::new();
    queue.push_back((sr, sc));

    while let Some((r, c)) = queue.pop_front() {
        let next = dist[r][c] + 1;
        for (dr, dc) in DIRS {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if nr < 0 || nc < 0 || nr >= height as i32 || nc >= width as i32 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if dist[nr][nc] == -1 && grid[nr][nc] != '#' {
                dist[nr][nc] = next;
                queue.push_back((nr, nc));
            }
        }
    }

    dist
}

/// Minimum-cost assignment (Hungarian / Kuhn-Munkres), `n <= m`.
/// Returns the sum of the chosen costs.
fn hungarian(cost: &[Vec<i64>]) -> i64 {
    let n = cost.len();
    if n == 0 {
        return 0;
    }
    let m = cost[0].len();
    assert!(n <= m, "Hungarian expects rows <= columns");

    let mut u = vec![0i64; n + 1];
    let mut v = vec![0i64; m + 1];
    let mut p = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];

    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0usize;
        let mut minv = vec![INF; m + 1];
        let mut used = vec![false; m + 1];

        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = INF;
            let mut j1 = 0usize;

            for j in 1..=m {
                if used[j] {
                    continue;
                }
                let cur = cost[i0 - 1][j - 1] - u[i0] - v[j];
                if cur < minv[j] {
                    minv[j] = cur;
                    way[j] = j0;
                }
                if minv[j] < delta {
                    delta = minv[j];
                    j1 = j;
                }
            }

            for j in 0..=m {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }

            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }

        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }

    let mut result = 0i64;
    for j in 1..=m {
        if p[j] != 0 {
            result += cost[p[j] - 1][j - 1];
        }
    }
    result
}

fn solve_region(grid: &[Vec<char>]) -> i64 {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                '@' => robots.push((r, c)),
                'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }

    if robots.is_empty() {
        return 0;
    }
    assert_eq!(
        robots.len(),
        shelters.len(),
        "every region must have as many robots as shelters"
    );

    let mut cost = vec![vec![INF; shelters.len()]; robots.len()];
    for (i, &start) in robots.iter().enumerate() {
        let dist = bfs(grid, start);
        for (j, &(r, c)) in shelters.iter().enumerate() {
            if dist[r][c] >= 0 {
                cost[i][j] = dist[r][c];
            }
        }
    }

    hungarian(&cost)
}

pub fn main() -> std::io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "day10_input.txt".to_string());
    let txt = fs::read_to_string(path)?;
    let regions = parse_regions(&txt);

    let mut product: i128 = 1;
    for (i, grid) in regions.iter().enumerate() {
        let answer = solve_region(grid);
        println!("region {}: {}", i + 1, answer);
        product *= answer as i128;
    }

    println!("Product = {product}");
    Ok(())
}
