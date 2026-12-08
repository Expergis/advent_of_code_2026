use std::fs::File;
use std::io::{BufRead, BufReader};

fn parse_usize(value: &str) -> std::io::Result<usize> {
    value
        .trim()
        .parse::<usize>()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

fn block_start(step: usize, seed_len: usize) -> usize {
    return seed_len + step * (step + 1) / 2;
}

pub fn main() -> std::io::Result<()> {
    let file = File::open("day8_input.txt")?;
    let reader = BufReader::new(file);

    let mut seed = String::new();
    let mut start: usize = 0;
    let mut len: usize = 0;

    for line in reader.lines() {
        let line = line?;

        if line.trim().is_empty() {
            continue;
        }

        if let Some((key, value)) = line.split_once(':') {
            match key.trim() {
                "Seed" => {
                    seed = value.trim().to_owned();
                    println!("Seed value: {seed}");
                }
                "Password start" => start = parse_usize(value)? + 100000000000000,
                "Password length" => len = parse_usize(value)?,
                key => panic!("Unexpected key: {key}"),
            }
        }
    }

    println!("INPUT = seed: {seed}, start: {start}, len: {len}");

    let mut pass = String::new();

    for pos in start - 1..start + len - 1 {
        let mut i = pos;

        let seed_len = seed.chars().count();

        while i >= seed_len {
            //index within the generated part of the seed
            let gen_index = i - seed_len;
            let step = binary_search(gen_index);
            let offset = i - block_start(step, seed_len);
            i = 2 * step - offset;
        }
        if let Some(character) = seed.chars().nth(i) {
            pass.push(character);
        }
    }
    println!("pass: {pass}");

    Ok(())
}

fn binary_search(k: usize) -> usize {
    let k = k as u128;
    let mut lo: u128 = 0;
    let mut hi: u128 = 1;
    while hi * (hi + 1) / 2 <= k {
        hi *= 2;
    }

    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if mid * (mid + 1) / 2 <= k {
            lo = mid; // mid still fits, try larger
        } else {
            hi = mid; // mid is too big, shrink upper bound
        }
    }

    lo as usize
}
