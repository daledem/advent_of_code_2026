use std::path::Path;
use std::fs::File;
use std::io::{self, BufRead};
use std::collections::HashMap;


fn main(){
    let path: &Path = Path::new("input.txt");

    if !path.exists() {
        println!("The file does not exist.");
        return;
    }

    let mut ids: HashMap<u16, u16> = HashMap::new();
    if let Ok(lines) = read_lines(path) {
        for line in lines {
            if let Ok(id) = line {
                let id: u16 = id.parse().unwrap();
                let count = ids.entry(id).or_insert(0);
                *count += 1;
            }
        }
    }

    let mut result: Vec<(&u16, &u16)> = ids.iter().collect();
    result.sort_by(|a, b| a.1.cmp(&b.1).reverse());
    println!("Most common IDs:");
    println!("{} : {}", result[0].0, result[0].1);
    println!("{} : {}", result[1].0, result[1].1);
    println!("{} : {}", result[2].0, result[2].1);
    let final_result: u64 = (*result[0].0 as u64) * (*result[1].0 as u64) * (*result[2].0 as u64);
    println!("result of id multiplication: {}", final_result);

    let mut result: Vec<(&u16, &u16)> = ids.iter().collect();
    result.sort_by(|a, b| a.1.cmp(&b.1));
    println!("Least common IDs:");
    println!("{} : {}", result[0].0, result[0].1);
    println!("{} : {}", result[1].0, result[1].1);
    println!("{} : {}", result[2].0, result[2].1);
    let final_result: u64 = (*result[0].0 as u64) * (*result[1].0 as u64) * (*result[2].0 as u64);
    println!("result of id multiplication: {}", final_result);

}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}