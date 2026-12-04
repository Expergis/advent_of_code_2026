use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn main() -> std::io::Result<()> {
    let file = File::open("day1_input.txt")?;
    let reader = BufReader::new(file);

    let mut counts: HashMap<u64, u64> = HashMap::new();

    for line in reader.lines() {
        let number: u64 = line?
        .parse()
        .map_err(|error| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, error)
        })?;

        *counts.entry(number).or_insert(0) += 1;
    }

    let mut entries: Vec<(u64, u64)> = counts.into_iter().collect();
    entries.sort_unstable_by(|(id_a, count_a), (id_b, count_b)| {
        count_a.cmp(count_b).then_with(|| id_a.cmp(id_b))
    });

    let bottom1 = entries.first().map(|&(id, _)| id).unwrap_or(0);
    let bottom2 = entries.get(1).map(|&(id, _)| id).unwrap_or(0);
    let bottom3 = entries.get(2).map(|&(id, _)| id).unwrap_or(0);

    println!("{bottom1} {bottom2} {bottom3}");
    let final_answer = bottom1 * bottom2 * bottom3;
    println!("{final_answer}");
    Ok(())
}