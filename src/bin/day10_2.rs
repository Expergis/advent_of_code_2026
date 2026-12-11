// Day 10, part 2: broadcast mode.
//
// Every robot in a region receives the same instruction. Each robot lives in
// its own isolated connected component together with exactly one shelter, so
// robots never interact. The state of a region is therefore the tuple of each
// robot's position inside its own component.
//
// A move sends a direction to every robot; a robot advances one cell inside
// its component if that cell is walkable, otherwise it stays. The answer is
// the shortest sequence of directions that puts every robot on its shelter.
//
// This is a shortest path problem in the product of all robots' small state
// graphs. A* with the admissible heuristic
//
//     h(state) = max over robots of shortest-distance-to-shelter
//
// works well: one instruction moves a robot at most one step, and all robots
// move in parallel, so the slowest robot gives a valid lower bound.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

// Order: Up, Down, Left, Right.
const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

struct Component {
    size: usize,
    start: usize,
    /// distance from each local cell to this uuuuucomponent's shelter
    dist: Vec<u32>,
    /// next[d][i] = local cell reached from i with direction d (or i if blocked)
    next: Vec<[u32; 4]>,
}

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

fn build_components(grid: &[Vec<char>]) -> Vec<Component> {
    let height = grid.len();
    let width = grid[0].len();

    let mut comp_id = vec![vec![usize::MAX; width]; height];
    let mut local = vec![vec![usize::MAX; width]; height];
    let mut comps = Vec::new();

    for r in 0..height {
        for c in 0..width {
            if grid[r][c] == '#' || comp_id[r][c] != usize::MAX {
                continue;
            }

            let id = comps.len();
            let mut cells: Vec<(usize, usize)> = Vec::new();
            let mut queue = VecDeque::new();

            comp_id[r][c] = id;
            queue.push_back((r, c));

            while let Some((r, c)) = queue.pop_front() {
                local[r][c] = cells.len();
                cells.push((r, c));

                for (dr, dc) in DIRS {
                    let nr = r as i32 + dr;
                    let nc = c as i32 + dc;
                    if nr < 0 || nc < 0 || nr >= height as i32 || nc >= width as i32 {
                        continue;
                    }
                    let (nr, nc) = (nr as usize, nc as usize);
                    if grid[nr][nc] != '#' && comp_id[nr][nc] == usize::MAX {
                        comp_id[nr][nc] = id;
                        queue.push_back((nr, nc));
                    }
                }
            }

            let mut start = usize::MAX;
            let mut goal = usize::MAX;
            for (i, &(r, c)) in cells.iter().enumerate() {
                match grid[r][c] {
                    '@' => {
                        assert!(start == usize::MAX, "two robots in one component");
                        start = i;
                    }
                    'S' => {
                        assert!(goal == usize::MAX, "two shelters in one component");
                        goal = i;
                    }
                    _ => {}
                }
            }
            assert!(
                start != usize::MAX && goal != usize::MAX,
                "a component must contain one robot and one shelter"
            );

            let size = cells.len();
            let mut next = vec![[0u32; 4]; size];
            for (i, &(r, c)) in cells.iter().enumerate() {
                for (d, (dr, dc)) in DIRS.iter().enumerate() {
                    let nr = r as i32 + dr;
                    let nc = c as i32 + dc;
                    let mut dest = i;
                    if nr >= 0 && nc >= 0 && nr < height as i32 && nc < width as i32 {
                        let (nr, nc) = (nr as usize, nc as usize);
                        if grid[nr][nc] != '#' {
                            dest = local[nr][nc];
                        }
                    }
                    next[i][d] = dest as u32;
                }
            }

            let mut dist = vec![u32::MAX; size];
            dist[goal] = 0;
            let mut queue = VecDeque::new();
            queue.push_back(goal);
            while let Some(u) = queue.pop_front() {
                for d in 0..4 {
                    let v = next[u][d] as usize;
                    if v != u && dist[v] == u32::MAX {
                        dist[v] = dist[u] + 1;
                        queue.push_back(v);
                    }
                }
            }

            comps.push(Component {
                size,
                start,
                dist,
                next,
            });
        }
    }

    comps
}

fn solve_region(grid: &[Vec<char>]) -> u64 {
    let comps = build_components(grid);
    let k = comps.len();
    if k == 0 {
        return 0;
    }

    // Mixed-radix encoding of the tuple of local positions.
    let mut mult = vec![1u64; k + 1];
    for i in 0..k {
        mult[i + 1] = mult[i] * comps[i].size as u64;
    }

    let encode = |pos: &[u32]| -> u64 {
        let mut code = 0u64;
        for i in 0..k {
            code += pos[i] as u64 * mult[i];
        }
        code
    };

    let decode = |mut code: u64, pos: &mut [u32]| {
        for i in 0..k {
            pos[i] = (code % comps[i].size as u64) as u32;
            code /= comps[i].size as u64;
        }
    };

    let starts: Vec<u32> = comps.iter().map(|c| c.start as u32).collect();
    let start_code = encode(&starts);

    let mut pos = vec![0u32; k];
    decode(start_code, &mut pos);

    let heuristic = |pos: &[u32]| -> u32 {
        let mut h = 0u32;
        for i in 0..k {
            let d = comps[i].dist[pos[i] as usize];
            if d > h {
                h = d;
            }
        }
        h
    };

    if heuristic(&pos) == 0 {
        return 0;
    }

    // g-values of the best known path to each state.
    let mut best: HashMap<u64, u32> = HashMap::new();
    best.insert(start_code, 0);

    // (f, -g, state): smallest f first, then deepest path on ties.
    let mut heap: BinaryHeap<(Reverse<u32>, Reverse<u32>, u64)> = BinaryHeap::new();
    heap.push((Reverse(heuristic(&pos)), Reverse(0), start_code));

    let mut expanded = 0u64;

    while let Some((Reverse(f), Reverse(g), code)) = heap.pop() {
        if best.get(&code) != Some(&g) {
            continue; // stale entry
        }

        decode(code, &mut pos);
        let h = heuristic(&pos);
        debug_assert_eq!(f, g + h);

        if h == 0 {
            eprintln!("part 2 region nodes: {expanded}");
            return g as u64;
        }

        expanded += 1;

        for dir in 0..4 {
            let mut next_code = 0u64;
            let mut next_h = 0u32;

            for i in 0..k {
                let v = comps[i].next[pos[i] as usize][dir];
                next_code += v as u64 * mult[i];
                let d = comps[i].dist[v as usize];
                if d > next_h {
                    next_h = d;
                }
            }

            let ng = g + 1;
            if best.get(&next_code).map_or(true, |&old| ng < old) {
                best.insert(next_code, ng);
                heap.push((Reverse(ng + next_h), Reverse(ng), next_code));
            }
        }
    }

    panic!("no broadcast solution exists for this region");
}

pub fn main() -> std::io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "day10_input.txt".to_string());
    let txt = fs::read_to_string(path)?;
    let regions = parse_regions(&txt);

    let mut product: u128 = 1;
    for (i, grid) in regions.iter().enumerate() {
        let answer = solve_region(grid);
        println!("region {}: {}", i + 1, answer);
        product *= answer as u128;
    }

    println!("Product = {product}");
    Ok(())
}
