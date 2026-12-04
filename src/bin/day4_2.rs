use std::fs::{self};

pub fn main() -> std::io::Result<()> {
    let barcode = fs::read_to_string("day4_input.txt")?
    .replace(['\r', '\n'], "");
    println!("{barcode}");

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

    println!("Total instructions = {total}");
    Ok(())
}
