use std::io::Read;
use std::path::Path;
use std::fs::File;
use std::collections::HashMap;


fn main() {
    let path: &Path = Path::new("input.txt");
    if !path.exists(){
        return;
    }
    
    let mut file: File= File::open(path).unwrap();
    let mut input: String = String::new();
    file.read_to_string(&mut input).unwrap();
    input.insert(0, 'r');

    let waypoint_map: HashMap<char, i32> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);

    let mut num_of_waypoints: HashMap<char, u32> = HashMap::from([
        ('r', 1),
        ('o', 0),
        ('y', 0),
        ('g', 0),
        ('b', 0),
        ('v', 0)
    ]);

    let mut last_waypoint: char;
    let mut current_waypoint: char = input.chars().nth(0).unwrap();
    let mut waypoint_distance: i32;
    let mut num_of_steps: u32 = 0;
    for i in 1..input.len() {
        last_waypoint = current_waypoint;  
        current_waypoint = input.chars().nth(i).unwrap();

        waypoint_distance = waypoint_map[&current_waypoint] - waypoint_map[&last_waypoint];
        if waypoint_distance > 0 {
            num_of_steps += waypoint_distance as u32;
        }else if waypoint_distance < 0 {
            num_of_steps += (6 - waypoint_distance.abs()) as u32;
        }else {
            num_of_steps += 6;
        }

        num_of_waypoints.insert(current_waypoint, num_of_waypoints[&current_waypoint] + 1);
    }

    println!("result of part 1: {}", num_of_steps);

    let mut max_path: u32 = 0;
    let order: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];
    last_waypoint = 'r';
    for waypoint in order.iter() {
        let count: u32 = *num_of_waypoints.get(waypoint).unwrap();

        if count == 0{
            continue;
        }

        let mut distance: i32 = (waypoint_map[waypoint] - waypoint_map[&last_waypoint]) as i32;
        if distance < 0 {
            distance = 6 - distance.abs();
        }

        max_path += ((count - 1) * 6) + distance as u32;
        last_waypoint = *waypoint;

        println!("{}:{} | max_path: {}", waypoint, count, max_path);
    }

    println!("result of part 2: {}", max_path);
}
