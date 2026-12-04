
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::fs::{self};


pub fn main() -> std::io::Result<()> {
    let file = File::open("day4_input.txt")?;
    let reader = BufReader::new(file);
    let mut total = 0;
    for line in reader.lines() {
        let barcode = line?;
        for pattern_len in 1..=barcode.len() {
            let mut pattern: Vec<Option<char>> = vec![None; pattern_len];
            let mut valid = true;
            for (i, c) in barcode.chars().enumerate() {
                if c == '?' {
                    continue;
                }

                let slot = i % pattern_len;
                match pattern[slot] {
                    None => pattern[slot] = Some(c),
                    Some(existing) if existing == c => {}
                    _ => {
                        valid = false;
                        break;
                    }
                }
            }
            if valid {
                total += pattern_len;
                break;
            }
        }
    }
    println!("Total instructions = {total}");

    // part 2 
    let barcode = fs::read_to_string("day4_input.txt")?
    .replace(['\r', '\n'], "");
    let mut total = 0;
    for pattern_len in 1..=barcode.len() {
        let mut pattern: Vec<Option<char>> = vec![None; pattern_len];
        let mut valid = true;
        for (i, c) in barcode.chars().enumerate() {
            if c == '?' {
                continue;
            }

            let slot = i % pattern_len;
            match pattern[slot] {
                None => pattern[slot] = Some(c),
                Some(existing) if existing == c => {}
                _ => {
                    valid = false;
                    break;
                }
            }
        }
        if valid {
            total = pattern_len;
            break;
        }
    }

    println!("Part 2 Total instructions = {total}");
    Ok(())
}
