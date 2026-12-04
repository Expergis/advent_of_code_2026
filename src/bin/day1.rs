use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn main() -> std::io::Result<()> {
    let file = File::open("day1_input.txt")?;
    let reader = BufReader::new(file);

    let mut counts: HashMap<u64, u64> = HashMap::new();

    let mut top1 = 0;
    let mut top2 = 0;
    let mut top3 = 0;

    for line in reader.lines() {
        let number: u64 = line?
        .parse()
        .map_err(|error| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, error)
        })?;

        *counts.entry(number).or_insert(0) += 1;

        let mut candidates = vec![top1, top2, top3, number];

        candidates.sort_unstable_by(|id_a, id_b| {
            let count_a = counts.get(id_a).copied().unwrap_or(0);
            let count_b = counts.get(id_b).copied().unwrap_or(0);

            count_b.cmp(&count_a).then_with(|| id_b.cmp(id_a))
        });

        candidates.dedup();

        top1 = candidates.first().copied().unwrap_or(0);
        top2 = candidates.get(1).copied().unwrap_or(0);
        top3 = candidates.get(2).copied().unwrap_or(0);
    }

    println!("{top1} {top2} {top3}");
    let final_answer = top1 * top2 * top3;
    println!("{final_answer}");
    Ok(())
}