use std::fs::{self};

pub fn main() -> std::io::Result<()> {
    let txt = fs::read_to_string("day3_input.txt")?;

    let grid: Vec<Vec<char>> = txt.lines().map(|line| line.chars().collect()).collect();

    let height = grid.len();
    let width = grid[0].len();

    println!("Rows: {height}, columns: {width}");

    // Access a cell
    if let Some(cell) = grid.get(0).and_then(|row| row.get(0)) {
        println!("Top-left cell: {cell}");
    }

    let mut square_count = 0;

    for i in 0..height * width {
        let row = i / width;
        let column = i % width;

        let top_left = grid[row][column];

        if top_left == '#' {
            for c in row..height {
                for r in column + 1..width {
                    if grid[c][r] == '#' {
                        let vx = (c - row) as isize;
                        let vy = (r - column) as isize;

                        let c_row = row as isize + vy;
                        let c_col = column as isize - vx;
                        let d_row = c as isize + vy;
                        let d_col = r as isize - vx;

                        let in_bounds = |rr: isize, cc: isize| -> bool {
                            rr >= 0 && cc >= 0 && (rr as usize) < height && (cc as usize) < width
                        };

                        if in_bounds(c_row, c_col)
                            && in_bounds(d_row, d_col)
                            && grid[c_row as usize][c_col as usize] == '#'
                            && grid[d_row as usize][d_col as usize] == '#'
                        {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }
    println!("Square count = {square_count}");
    Ok(())
}
