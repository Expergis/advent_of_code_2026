use std::fs;

fn get_cost(c: char, row: usize, col: usize) -> usize {
    let base = match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        '#' | '.' => 0,
        other => panic!("Unexpected char: {other}"),
    };
    base * (1 + row + col * 1000)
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

// Which sides does a known tile open? Order matches DIRS.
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

// The six legal trace shapes, expressed as sets of open sides.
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

// Can `mask` be placed at (row, col) without contradicting any known neighbor?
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
            // Off the board: no trace can leave the grid.
            None => {
                if mine {
                    return false;
                }
            }
            Some((nr, nc)) => match grid[nr][nc] {
                // Obstruction: same as off the board.
                '#' => {
                    if mine {
                        return false;
                    }
                }
                // Unknown: it may or may not connect to us, so it constrains nothing.
                '.' => {}
                // Known trace: our opening must exactly match theirs.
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

// If exactly one legal shape fits, return it. Otherwise the tile is not yet deduced.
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
                // More than one shape survives: ambiguous.
                return None;
            }
            found = shape_for(mask);
        }
    }
    found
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

    // Deduce tiles until no further tile can be determined.
    loop {
        let mut changed = false;
        for row in 0..height {
            for col in 0..width {
                if grid[row][col] == '.' {
                    if let Some(c) = solve_trace(&grid, row, col) {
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

    if show {
        for row in &grid {
            println!("{}", row.iter().collect::<String>());
        }
    }

    let mut total: usize = 0;
    for row in 0..height {
        for col in 0..width {
            total += get_cost(grid[row][col], row, col);
        }
    }

    println!("Rows: {height}, columns: {width}");
    println!("Total = {total}");
    Ok(())
}
