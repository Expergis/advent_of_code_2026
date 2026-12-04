use std::collections::HashMap;
use std::fs;
use std::cmp::max;

pub fn main() -> std::io::Result<()> {
    let program = fs::read_to_string("day2_input.txt")?;
    println!("Program = {program}");

    //not fancy
    /*let mut waypoint_counts = HashMap::new();

    for c in program.trim().chars() {
        *waypoint_counts.entry(c).or_insert(0) += 1;
    }*/

    //same but fancy 
    let waypoint_counts: HashMap<char, usize> =
    program.trim().chars().fold(HashMap::new(), |mut counts, c| {
        *counts.entry(c).or_insert(0) += 1;
        counts
    });

    let waypoints = "roygbv";

    // maps waypoint chars to their indexes
    let waypoint_index: HashMap<char, usize> = waypoints
        .chars()
        .enumerate()
        .map(|(index, c)| (c, index))
        .collect();
    println!("Waypoint indexes: {waypoint_index:?}");

    let size = waypoints.len();
    let mut distances = vec![vec![0_u64; size]; size];

    // distance between waypoints
    for (start_index, _) in waypoints.chars().enumerate() {
        for (dest_index, _) in waypoints.chars().enumerate() {
            let distance = ((dest_index + size - start_index) % size) as u64;
            let distance = if distance == 0 { size as u64 } else { distance };
            distances[start_index][dest_index] = distance;

            // println!("[{start_index}, {start_char}] -> [{dest_index}, {dest_char}] = {distance}");
        }
    }

    println!("Distance matrix:");
    for row in &distances {
        println!("{row:?}");
    }

    let mut remaining = waypoint_counts;
    let mut rearranged = String::new();
    let mut steps = 0_u64;
    let mut current_waypoint = waypoints.chars().next().expect("waypoints must not be empty");

    for _ in 0..program.trim().chars().count(){
        let &start_index = waypoint_index.get(&current_waypoint).expect("current waypoint was not found");

        let (&next_waypoint, &count) = remaining
        .iter()
        .filter(|(_, count)| **count > 0)
        .max_by_key(|(color, _)| {
            let &dest_index = waypoint_index
                .get(color)
                .expect("waypoint was not found");
            distances[start_index][dest_index]
        })
        .expect("program has no instructions left");

        let distance = {
            let &dest_index = waypoint_index
                .get(&next_waypoint)
                .expect("waypoint was not found");
            distances[start_index][dest_index]
        };
        
        rearranged.push(next_waypoint);
        steps += distance;

        *remaining.get_mut(&next_waypoint).unwrap() -= 1;

        println!("{current_waypoint} -> {next_waypoint}: distance {distance}, steps {steps}");

        current_waypoint = next_waypoint;
    }
    println!("Rearranged program: {rearranged}");
    println!("Steps = {steps}");
    Ok(())
}
