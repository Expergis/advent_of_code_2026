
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

    for i in 0..height*width {
        let row = i / width;
        let column = i % height;

        let top_left = grid[row][column]; 

        if top_left == '.' {
            continue;
        } else if top_left == '#' {

            //seek top right
            for j in column+1..height{
                if grid[row][j] == '#'{//found top right
                    let side_length = j-column;
                    if row + side_length >=grid.len(){
                        continue;
                    }
                    if grid[row + side_length][column]=='#' && grid[row + side_length][j]=='#'{
                        square_count+=1;
                    }
                }
            }

        }
    }
    println!("Square count = {square_count}");
    Ok(())
}
