use std::io::Read;
use std::path::Path;
use std::fs::File;
use std::vec::Vec;

fn main() {
    let path: &Path = Path::new("input.txt");
    let mut file: File = File::open(&path).unwrap();

    let mut forest: Vec<Vec<char>> = Vec::new();
    let mut buffer: Vec<u8> = Vec::new();

    if let Ok(_) = file.read_to_end(&mut buffer) {
        forest = buffer.split(|&byte| byte == b'\n')
            .map(|line| line.iter().map(|&byte| byte as char).collect())
            .collect();
    };

    let mut square_counts: i32 = 0;
    let mut rotated_square_counts: i32 = 0;
    for i in 0..forest.len() {
        for j in 0..forest[i].len() {
            if forest[i][j] == '#' {
                let mut count: usize = 1;
                while i+count < forest.len() && j+count < forest[i].len() {

                    if forest[i+count][j] == '#' && forest[i][j+count] == '#' && forest[i+count][j+count] == '#' {
                        square_counts += 1;
                    }

                    let mut rotation_count: usize = 1;
                    while rotation_count+count+i < forest.len() && (j as i32)-(rotation_count as i32) >= 0 {
                        if forest[i+count][j-rotation_count] == '#' && forest[i+rotation_count][j+count] == '#' && forest[i+count+rotation_count][j+count-rotation_count] == '#' {
                            rotated_square_counts += 1;
                        }
                        rotation_count += 1;
                    }

                    count += 1;
                }
            }
        }
    }
    println!("Square counts: {}", square_counts);
    println!("Rotated square counts: {}", rotated_square_counts + square_counts);
}
