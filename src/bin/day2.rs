use std::collections::HashMap;
use std::fs;

pub fn main() -> std::io::Result<()> {
    let program = fs::read_to_string("day2_input.txt")?;
    println!("Program = {program}");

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
    for (start_index, start_char) in waypoints.chars().enumerate() {
        for (dest_index, dest_char) in waypoints.chars().enumerate() {
            let distance = ((dest_index + size - start_index) % size) as u64;
            let distance = if distance == 0 { size as u64 } else { distance };
            distances[start_index][dest_index] = distance;

            println!(
                "[{start_index}, {start_char}] -> [{dest_index}, {dest_char}] = {distance}"
            );
        }
    }

    println!("Distance matrix:");
    for row in &distances {
        println!("{row:?}");
    }

    let mut steps = 0_u64;
    let mut current_waypoint = waypoints
        .chars()
        .next()
        .expect("waypoints must not be empty");
    println!("Starting waypoint: {current_waypoint}");

    for next_waypoint in program.trim().chars() {
        let &start_index = waypoint_index
            .get(&current_waypoint)
            .expect("current waypoint was not found");
        let &dest_index = waypoint_index
            .get(&next_waypoint)
            .expect("next waypoint was not found");
        let distance = distances[start_index][dest_index];

        println!(
            "Transition: {current_waypoint} (index {start_index}) -> {next_waypoint} (index {dest_index}), distance {distance}"
        );

        steps += distance;
        println!("Steps so far: {steps}");
        current_waypoint = next_waypoint;
    }

    println!("Steps = {steps}");
    Ok(())
}
