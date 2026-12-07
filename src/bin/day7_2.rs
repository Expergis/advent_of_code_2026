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
    let mut index = HashMap::<String, usize>::new();

    for (name, instructions) in locations {
        if !index.contains_key(name) {
            let new_index = index.len();
            index.insert(name.clone(), new_index);
        }

        for instruction in instructions {
            match instruction {
                Instruction::At(_) => {}
                Instruction::Offset { from, .. } => {
                    if !index.contains_key(from) {
                        let new_index = index.len();
                        index.insert(from.clone(), new_index);
                    }
                }
                Instruction::Between { first, second } => {
                    if !index.contains_key(first) {
                        let new_index = index.len();
                        index.insert(first.clone(), new_index);
                    }
                    if !index.contains_key(second) {
                        let new_index = index.len();
                        index.insert(second.clone(), new_index);
                    }
                }
            }
        }
    }

    let target = *index.get(var).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("location not found: {var}"),
        )
    })?;

    fn solve_axis(
        locations: &HashMap<String, Vec<Instruction>>,
        index: &HashMap<String, usize>,
        target: usize,
        var: &str,
        y_axis: bool,
    ) -> std::io::Result<f64> {
        let n = index.len();
        let mut matrix = Vec::<Vec<f64>>::new();

        for (name, instructions) in locations {
            let name_index = index[name];

            for instruction in instructions {
                let mut row = vec![0.0_f64; n + 1];

                match instruction {
                    Instruction::At(coordinates) => {
                        row[name_index] = 1.0;
                        row[n] = if y_axis {
                            coordinates.y as f64
                        } else {
                            coordinates.x as f64
                        };
                    }
                    Instruction::Offset { dx, dy, from } => {
                        row[name_index] = 1.0;
                        row[index[from]] -= 1.0;
                        row[n] = if y_axis { *dy as f64 } else { *dx as f64 };
                    }
                    Instruction::Between { first, second } => {
                        row[name_index] = 2.0;
                        row[index[first]] -= 1.0;
                        row[index[second]] -= 1.0;
                    }
                }

                matrix.push(row);
            }
        }

        let epsilon = 1e-9_f64;
        let mut pivot_columns = Vec::<usize>::new();
        let mut pivot_row = 0;

        for column in 0..n {
            let mut best_row = pivot_row;
            let mut best_value = 0.0_f64;

            for row in pivot_row..matrix.len() {
                let value = matrix[row][column].abs();
                if value > best_value {
                    best_value = value;
                    best_row = row;
                }
            }

            if best_value < epsilon {
                continue;
            }

            matrix.swap(pivot_row, best_row);
            let pivot = matrix[pivot_row][column];
            for value in &mut matrix[pivot_row] {
                *value /= pivot;
            }

            for row in 0..matrix.len() {
                if row == pivot_row {
                    continue;
                }

                let factor = matrix[row][column];
                if factor.abs() < epsilon {
                    continue;
                }

                for column_index in column..=n {
                    matrix[row][column_index] -= factor * matrix[pivot_row][column_index];
                }
            }

            pivot_columns.push(column);
            pivot_row += 1;
            if pivot_row == n {
                break;
            }
        }

        for row in &matrix {
            let coefficients_zero = row[..n].iter().all(|value| value.abs() < epsilon);
            if coefficients_zero && row[n].abs() > epsilon {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "location instructions are inconsistent",
                ));
            }
        }

        if !pivot_columns.contains(&target) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("coordinates for {var} are underdetermined"),
            ));
        }

        for row in &matrix {
            let pivot = row[..n].iter().position(|value| value.abs() > epsilon);

            if pivot == Some(target) {
                return Ok(row[n]);
            }
        }

        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("could not isolate coordinates for {var}"),
        ))
    }

    let x = solve_axis(locations, &index, target, var, false)?;
    let y = solve_axis(locations, &index, target, var, true)?;

    let rounded_x = x.round();
    let rounded_y = y.round();

    if (x - rounded_x).abs() > 1e-6 || (y - rounded_y).abs() > 1e-6 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("coordinates for {var} are not integers: x={x}, y={y}"),
        ));
    }

    Ok(Coordinates {
        x: rounded_x as i64,
        y: rounded_y as i64,
    })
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

    let coords = solve("X", &locations)?;
    println!("X = {coords:?}");

    Ok(())
}
