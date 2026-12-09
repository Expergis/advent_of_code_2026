// Day 9, part 2: deduce every damaged trace so that all traces form one
// single closed loop.
//
// Strategy:
//  1. Run the part-1 deduction (anything forced locally).
//  2. The remaining dots are connected to known traces by "forced" edges.
//     Contract those forced paths into components. Every component has
//     exactly two free connection points (endpoints), except an isolated
//     dot, which has two free sides on the same dot.
//  3. Walk the loop from one component, jumping through forced paths and
//     choosing dot-to-dot connections. A depth-first search with a strong
//     feasibility check (all remaining components still reachable and every
//     remaining port still usable) finds the unique loop quickly.

use std::fs;

// ---------------------------------------------------------------------------
// Shared part-1 machinery
// ---------------------------------------------------------------------------

fn base_cost(c: char) -> usize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        '#' | '.' => 0,
        other => panic!("Unexpected char: {other}"),
    }
}

fn get_cost(c: char, row: usize, col: usize) -> usize {
    base_cost(c) * (1 + row + col * 1000)
}

fn is_inside_bounds(row: i32, col: i32, height: i32, width: i32) -> bool {
    row >= 0 && row < height && col >= 0 && col < width
}

#[derive(Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

fn dir_index(d: Dir) -> usize {
    match d {
        Dir::Up => 0,
        Dir::Down => 1,
        Dir::Left => 2,
        Dir::Right => 3,
    }
}

// Order matches DIRS: Up, Down, Left, Right.
fn openings(c: char) -> [bool; 4] {
    match c {
        '|' => [true, true, false, false],
        '-' => [false, false, true, true],
        'F' => [false, true, false, true],
        '7' => [false, true, true, false],
        'L' => [true, false, false, true],
        'J' => [true, false, true, false],
        _ => [false, false, false, false],
    }
}

fn neighbor(row: usize, col: usize, d: Dir, height: usize, width: usize) -> Option<(usize, usize)> {
    let (r, c) = (row as i32, col as i32);
    let (nr, nc) = match d {
        Dir::Up => (r - 1, c),
        Dir::Down => (r + 1, c),
        Dir::Left => (r, c - 1),
        Dir::Right => (r, c + 1),
    };

    if is_inside_bounds(nr, nc, height as i32, width as i32) {
        Some((nr as usize, nc as usize))
    } else {
        None
    }
}

fn opposite(d: Dir) -> Dir {
    match d {
        Dir::Up => Dir::Down,
        Dir::Down => Dir::Up,
        Dir::Left => Dir::Right,
        Dir::Right => Dir::Left,
    }
}

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

const SHAPE_MASKS: [u8; 6] = [
    UP | DOWN,
    LEFT | RIGHT,
    DOWN | RIGHT,
    DOWN | LEFT,
    UP | RIGHT,
    UP | LEFT,
];

fn bit(d: Dir) -> u8 {
    match d {
        Dir::Up => UP,
        Dir::Down => DOWN,
        Dir::Left => LEFT,
        Dir::Right => RIGHT,
    }
}

fn shape_for(mask: u8) -> Option<char> {
    Some(match mask {
        m if m == UP | DOWN => '|',
        m if m == LEFT | RIGHT => '-',
        m if m == DOWN | RIGHT => 'F',
        m if m == DOWN | LEFT => '7',
        m if m == UP | RIGHT => 'L',
        m if m == UP | LEFT => 'J',
        _ => return None,
    })
}

fn mask_fits(
    grid: &[Vec<char>],
    row: usize,
    col: usize,
    mask: u8,
    height: usize,
    width: usize,
) -> bool {
    for d in DIRS {
        let mine = mask & bit(d) != 0;
        match neighbor(row, col, d, height, width) {
            None => {
                if mine {
                    return false;
                }
            }
            Some((nr, nc)) => match grid[nr][nc] {
                '#' => {
                    if mine {
                        return false;
                    }
                }
                '.' => {}
                _ => {
                    let theirs = openings(grid[nr][nc])[dir_index(opposite(d))];
                    if mine != theirs {
                        return false;
                    }
                }
            },
        }
    }
    true
}

fn solve_trace(grid: &[Vec<char>], row: usize, col: usize) -> Option<char> {
    if grid[row][col] != '.' {
        return None;
    }

    let height = grid.len();
    let width = grid[0].len();

    let mut found = None;
    for mask in SHAPE_MASKS {
        if mask_fits(grid, row, col, mask, height, width) {
            if found.is_some() {
                return None;
            }
            found = shape_for(mask);
        }
    }
    found
}

fn deduce_locally(grid: &mut [Vec<char>]) {
    let height = grid.len();
    let width = grid[0].len();

    loop {
        let mut changed = false;
        for row in 0..height {
            for col in 0..width {
                if grid[row][col] == '.' {
                    if let Some(c) = solve_trace(grid, row, col) {
                        grid[row][col] = c;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// Part-2 solver
// ---------------------------------------------------------------------------

struct Dsu {
    parent: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Dsu {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cur = x;
        while self.parent[cur] != cur {
            let next = self.parent[cur];
            self.parent[cur] = root;
            cur = next;
        }
        root
    }

    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.parent[ra] = rb;
        }
    }
}

fn find_with(parent: &mut [usize], x: usize) -> usize {
    let mut root = x;
    while parent[root] != root {
        root = parent[root];
    }
    let mut cur = x;
    while parent[cur] != cur {
        let next = parent[cur];
        parent[cur] = root;
        cur = next;
    }
    root
}

fn union_with(parent: &mut [usize], a: usize, b: usize) {
    let ra = find_with(parent, a);
    let rb = find_with(parent, b);
    if ra != rb {
        parent[ra] = rb;
    }
}

struct Solver {
    dots: Vec<(usize, usize)>,
    nb: Vec<Vec<usize>>,
    dot_edges: Vec<(usize, usize)>,
    dot_comp: Vec<usize>,
    comp_dots: Vec<Vec<usize>>,
    is_path: Vec<bool>,
    forced_dir: Vec<u8>,
    c: usize,
    s_comp: usize,
    s_entry: usize,
    visited: Vec<bool>,
    unvisited: usize,
    edges: Vec<(usize, usize)>,
    solution: Option<Vec<(usize, usize)>>,
    nodes: u64,
}

impl Solver {
    fn options(&self, dot: usize, from: Option<usize>) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        for &q in &self.nb[dot] {
            if Some(q) == from {
                continue;
            }
            let cq = self.dot_comp[q];
            if !self.visited[cq] {
                result.push((cq, q));
            }
        }
        result
    }

    fn score(&self, comp: usize, dot: usize, entry: usize) -> usize {
        if self.is_path[comp] {
            let ds = &self.comp_dots[comp];
            let exit = if ds[1] == dot { ds[0] } else { ds[1] };
            self.options(exit, None).len()
        } else {
            self.nb[dot]
                .iter()
                .filter(|&&x| x != entry && !self.visited[self.dot_comp[x]])
                .count()
        }
    }

    fn ordered_options(&self, dot: usize, from: Option<usize>) -> Vec<(usize, usize)> {
        let mut opts = self.options(dot, from);
        let mut scored: Vec<(usize, usize, usize)> = opts
            .drain(..)
            .map(|(comp, q)| (self.score(comp, q, dot), comp, q))
            .collect();
        scored.sort_by_key(|&(s, _, _)| s);
        scored.into_iter().map(|(_, comp, q)| (comp, q)).collect()
    }

    // Strong necessary condition: the unvisited components, together with the
    // current exit dot and the start entry dot, must still look like one path
    // covering every unvisited component.
    fn feasible(&self, cur: usize) -> bool {
        let mut first = usize::MAX;
        for comp in 0..self.c {
            if !self.visited[comp] {
                first = comp;
                break;
            }
        }

        if first == usize::MAX {
            return self.nb[cur].contains(&self.s_entry);
        }

        let boundary_cur = self.c;
        let boundary_entry = self.c + 1;
        let mut parent: Vec<usize> = (0..self.c + 2).collect();

        for &(a, b) in &self.dot_edges {
            let ca = self.dot_comp[a];
            let cb = self.dot_comp[b];
            if !self.visited[ca] && !self.visited[cb] {
                union_with(&mut parent, ca, cb);
            }
        }

        for &q in &self.nb[cur] {
            let cq = self.dot_comp[q];
            if !self.visited[cq] {
                union_with(&mut parent, boundary_cur, cq);
            }
        }

        for &q in &self.nb[self.s_entry] {
            let cq = self.dot_comp[q];
            if !self.visited[cq] {
                union_with(&mut parent, boundary_entry, cq);
            }
        }

        let root = find_with(&mut parent, first);

        for comp in 0..self.c {
            if !self.visited[comp] && find_with(&mut parent, comp) != root {
                return false;
            }
        }

        if find_with(&mut parent, boundary_cur) != root
            || find_with(&mut parent, boundary_entry) != root
        {
            return false;
        }

        for comp in 0..self.c {
            if self.visited[comp] {
                continue;
            }
            if self.is_path[comp] {
                for &d in &self.comp_dots[comp] {
                    let mut count = 0;
                    for &q in &self.nb[d] {
                        if !self.visited[self.dot_comp[q]] || q == cur || q == self.s_entry {
                            count += 1;
                        }
                    }
                    if count == 0 {
                        return false;
                    }
                }
            } else {
                let d = self.comp_dots[comp][0];
                let mut count = 0;
                for &q in &self.nb[d] {
                    if !self.visited[self.dot_comp[q]] || q == cur || q == self.s_entry {
                        count += 1;
                    }
                }
                if count < 2 {
                    return false;
                }
            }
        }

        true
    }

    fn enter(&mut self, comp: usize, entry_dot: usize, from_dot: usize) -> bool {
        if self.solution.is_some() {
            return true;
        }

        self.edges.push((from_dot, entry_dot));
        self.visited[comp] = true;
        self.unvisited -= 1;

        let mut ok = false;

        if self.is_path[comp] {
            let ds = &self.comp_dots[comp];
            let exit = if ds[1] == entry_dot { ds[0] } else { ds[1] };
            ok = self.dfs(exit);
        } else {
            // Isolated dot: the entry edge is one of its two chosen edges.
            // Pick the other one now.
            let opts = self.ordered_options(entry_dot, Some(from_dot));
            for (next_comp, next_dot) in opts {
                if next_comp == self.s_comp {
                    continue;
                }
                if self.enter(next_comp, next_dot, entry_dot) {
                    ok = true;
                    break;
                }
            }
        }

        self.visited[comp] = false;
        self.unvisited += 1;
        self.edges.pop();
        ok
    }

    fn dfs(&mut self, exit_dot: usize) -> bool {
        if self.solution.is_some() {
            return true;
        }
        self.nodes += 1;

        if !self.feasible(exit_dot) {
            return false;
        }

        if self.unvisited == 0 {
            if self.nb[exit_dot].contains(&self.s_entry) {
                let mut sol = self.edges.clone();
                sol.push((exit_dot, self.s_entry));
                self.solution = Some(sol);
                return true;
            }
            return false;
        }

        for (comp, dot) in self.ordered_options(exit_dot, None) {
            if comp == self.s_comp {
                continue;
            }
            if self.enter(comp, dot, exit_dot) {
                return true;
            }
        }

        false
    }
}

fn tile_mask(c: char) -> Option<u8> {
    let o = openings(c);
    let mut mask = 0u8;
    for i in 0..4 {
        if o[i] {
            mask |= 1 << i;
        }
    }
    Some(mask)
}

fn between_bits(a: (usize, usize), b: (usize, usize)) -> (u8, u8) {
    if b.0 + 1 == a.0 {
        (UP, DOWN)
    } else if a.0 + 1 == b.0 {
        (DOWN, UP)
    } else if b.1 + 1 == a.1 {
        (LEFT, RIGHT)
    } else if a.1 + 1 == b.1 {
        (RIGHT, LEFT)
    } else {
        panic!("dots are not adjacent: {a:?} {b:?}");
    }
}

fn solve_part2(grid: &mut [Vec<char>]) -> Option<usize> {
    deduce_locally(grid);

    let height = grid.len();
    let width = grid[0].len();

    // Dot ids.
    let mut dot_id = vec![vec![usize::MAX; width]; height];
    let mut dots: Vec<(usize, usize)> = Vec::new();
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] == '.' {
                dot_id[r][c] = dots.len();
                dots.push((r, c));
            }
        }
    }

    let mut forced_dir = vec![0u8; dots.len()];

    // With no damaged traces there is nothing to search: just total the board.
    if dots.is_empty() {
        return Some(
            (0..height)
                .flat_map(|r| (0..width).map(move |c| (r, c)))
                .map(|(r, c)| get_cost(grid[r][c], r, c))
                .sum(),
        );
    }

    // Contract forced edges (every edge incident to a known trace tile).
    let mut dsu = Dsu::new(height * width);
    for r in 0..height {
        for c in 0..width {
            let ch = grid[r][c];
            if let Some(mask) = tile_mask(ch) {
                for d in 0..4 {
                    if mask & (1 << d) != 0 {
                        let (nr, nc) = neighbor(r, c, DIRS[d], height, width)
                            .unwrap_or_else(|| panic!("known trace leaves board at ({r},{c})"));
                        dsu.union(r * width + c, nr * width + nc);
                        if grid[nr][nc] == '.' {
                            // The dot opens back toward the known tile.
                            forced_dir[dot_id[nr][nc]] |= bit(opposite(DIRS[d]));
                        }
                    }
                }
            }
        }
    }

    // Give components contiguous ids.
    let mut root_to_comp = vec![usize::MAX; height * width];
    let mut comp_of_cell = vec![vec![usize::MAX; width]; height];
    let mut comp_count = 0usize;
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] == '#' {
                continue;
            }
            let root = dsu.find(r * width + c);
            if root_to_comp[root] == usize::MAX {
                root_to_comp[root] = comp_count;
                comp_count += 1;
            }
            comp_of_cell[r][c] = root_to_comp[root];
        }
    }

    let dot_comp: Vec<usize> = dots
        .iter()
        .map(|&(r, c)| comp_of_cell[r][c])
        .collect();

    let mut comp_dots: Vec<Vec<usize>> = vec![Vec::new(); comp_count];
    for (d, &comp) in dot_comp.iter().enumerate() {
        comp_dots[comp].push(d);
    }

    let k: Vec<u8> = forced_dir
        .iter()
        .map(|&m| 2 - m.count_ones() as u8)
        .collect();

    // Every component must have exactly two free ports.
    let mut is_path = vec![false; comp_count];
    for comp in 0..comp_count {
        let ds = &comp_dots[comp];
        match ds.len() {
            0 => panic!("a component with no damaged tile cannot be part of the loop"),
            1 => {
                if k[ds[0]] != 2 {
                    panic!("isolated component with k != 2");
                }
                is_path[comp] = false;
            }
            2 => {
                if k[ds[0]] != 1 || k[ds[1]] != 1 {
                    panic!("path component with a non-endpoint dot");
                }
                is_path[comp] = true;
            }
            _ => panic!("component with {} damaged tiles", ds.len()),
        }
    }

    // Dot-to-dot adjacency.
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); dots.len()];
    let mut dot_edges: Vec<(usize, usize)> = Vec::new();
    for (r, c) in dots.iter().copied() {
        let a = dot_id[r][c];
        for d in DIRS {
            if let Some((nr, nc)) = neighbor(r, c, d, height, width) {
                if grid[nr][nc] == '.' {
                    let b = dot_id[nr][nc];
                    if a < b {
                        dot_edges.push((a, b));
                        nb[a].push(b);
                        nb[b].push(a);
                    }
                }
            }
        }
    }

    // Start at any path component.
    let start_comp = (0..comp_count)
        .find(|&comp| is_path[comp])
        .unwrap_or_else(|| panic!("no path component to start from"));

    let s_entry = comp_dots[start_comp][0];
    let s_exit = comp_dots[start_comp][1];

    let mut visited = vec![false; comp_count];
    visited[start_comp] = true;

    let mut solver = Solver {
        dots,
        nb,
        dot_edges,
        dot_comp,
        comp_dots,
        is_path,
        forced_dir,
        c: comp_count,
        s_comp: start_comp,
        s_entry,
        visited,
        unvisited: comp_count - 1,
        edges: Vec::new(),
        solution: None,
        nodes: 0,
    };

    let found = solver.dfs(s_exit);
    eprintln!("part 2 search nodes: {}", solver.nodes);
    if !found {
        return None;
    }

    let solution = solver.solution.take().unwrap();

    if std::env::var("DAY9_DEBUG").is_ok() {
        for (d, &p) in solver.dots.iter().enumerate() {
            eprintln!(
                "dot {d} {p:?} comp {} forced {:04b}",
                solver.dot_comp[d], solver.forced_dir[d]
            );
        }
        for &(a, b) in &solution {
            eprintln!("edge {a} {:?} -- {b} {:?}", solver.dots[a], solver.dots[b]);
        }
    }

    // Assemble the final board.
    let mut dot_mask = solver.forced_dir.clone();
    for &(a, b) in &solution {
        let (ma, mb) = between_bits(solver.dots[a], solver.dots[b]);
        dot_mask[a] |= ma;
        dot_mask[b] |= mb;
    }

    for (d, &(r, c)) in solver.dots.iter().enumerate() {
        grid[r][c] = shape_for(dot_mask[d])
            .unwrap_or_else(|| panic!("invalid dot shape at ({r},{c}): mask {}", dot_mask[d]));
    }

    let mut total = 0usize;
    for r in 0..height {
        for c in 0..width {
            total += get_cost(grid[r][c], r, c);
        }
    }
    Some(total)
}

pub fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let path = args
        .iter()
        .skip(1)
        .find(|a| !a.starts_with("--"))
        .cloned()
        .unwrap_or_else(|| "day9_input.txt".to_string());
    let show = args.iter().any(|a| a == "--show");

    let txt = fs::read_to_string(path)?;
    let mut grid: Vec<Vec<char>> = txt.lines().map(|line| line.chars().collect()).collect();

    let height = grid.len();
    let width = grid[0].len();

    let total = solve_part2(&mut grid)
        .unwrap_or_else(|| panic!("no single-loop repair exists for this board"));

    if show {
        for row in &grid {
            println!("{}", row.iter().collect::<String>());
        }
    }

    println!("Rows: {height}, columns: {width}");
    println!("Total = {total}");
    Ok(())
}
