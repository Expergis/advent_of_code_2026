use std::fs::File;
use std::io::{BufRead, BufReader};

fn parse_usize(value: &str) -> std::io::Result<usize> {
    value
        .trim()
        .parse::<usize>()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

pub fn main() -> std::io::Result<()> {
    let file = File::open("day8test.txt")?;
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

    let mut step = 0;

    while seed.chars().count() < start + len {
        //println!("step: {step}");
        //println!("seed before: {seed}");

        let slice: String = seed
            .get(step..step * 2 + 1)
            .unwrap_or_default()
            .chars()
            .rev()
            .collect();
        seed.push_str(&slice);
        step += 1;

        //println!("slice: {slice}");
        //println!("seed after: {seed}");
    }
    let pass = seed.get(start-1..start+len-1).unwrap_or_default();
    println!("pass: {pass}");

    Ok(())
}
