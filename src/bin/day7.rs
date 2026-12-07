use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Clone, Copy)]
pub struct Coordinates {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone)]
pub enum Instruction {
    At(Coordinates),
    Offset { dx: i64, dy: i64, from: String },
    Between { first: String, second: String },
}

fn invalid(line: &str) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("invalid location instruction: {line}"),
    )
}

fn parse_coordinates(value: &str) -> std::io::Result<Coordinates> {
    let (x, y) = value.split_once(',').ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("invalid coordinates: {value}"),
        )
    })?;

    Ok(Coordinates {
        x: x.trim()
            .parse::<i64>()
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?,
        y: y.trim()
            .parse::<i64>()
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?,
    })
}

fn parse_i64(value: &str) -> std::io::Result<i64> {
    value
        .trim()
        .parse::<i64>()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

pub fn parse_instruction(line: &str) -> std::io::Result<(String, Instruction)> {
    let (name, description) = line
        .trim()
        .split_once(" is ")
        .ok_or_else(|| invalid(line))?;

    let instruction = if let Some(coordinates) = description.strip_prefix("at ") {
        Instruction::At(parse_coordinates(coordinates)?)
    } else if let Some((offset, from)) = description.split_once(" from ") {
        let (dx, dy) = offset.split_once(',').ok_or_else(|| invalid(line))?;
        Instruction::Offset {
            dx: parse_i64(dx)?,
            dy: parse_i64(dy)?,
            from: from.trim().to_string(),
        }
    } else if let Some(locations) = description.strip_prefix("between ") {
        let (first, second) = locations.split_once(" and ").ok_or_else(|| invalid(line))?;
        Instruction::Between {
            first: first.trim().to_string(),
            second: second.trim().to_string(),
        }
    } else {
        return Err(invalid(line));
    };
    Ok((name.to_string(), instruction))
}

fn solve(var: &str, locations: &HashMap<String, Vec<Instruction>>) -> std::io::Result<Coordinates> {
    let instructions = locations.get(var).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("location not found: {var}"),
        )
    })?;

    for instruction in instructions.iter() {
        match instruction {
            Instruction::At(coordinates) => return Ok(*coordinates),
            Instruction::Offset { dx, dy, from } => {
                let coordinates = solve(from, locations)?;
                return Ok(Coordinates {
                    x: coordinates.x + dx,
                    y: coordinates.y + dy,
                });
            }
            Instruction::Between { first, second } => {
                let first = solve(first, locations)?;
                let second = solve(second, locations)?;
                return Ok(Coordinates {
                    x: (first.x + second.x) / 2,
                    y: (first.y + second.y) / 2,
                });
            }
        }
    }

    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "location could not be resolved",
    ))
}

pub fn main() -> std::io::Result<()> {
    let file = File::open("day7_input.txt")?;
    let reader = BufReader::new(file);

    let mut locations: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let (name, instruction) = parse_instruction(&line)?;
        locations.entry(name).or_default().push(instruction);
    }

    let coords = solve("SHOVEL", &locations)?;
    println!("SHOVEL = {coords:?}");

    // THIS DOES NOT WORK
    /*let coords = solve("X", &locations)?;
    println!("X = {coords:?}");*/
    
    Ok(())
}
